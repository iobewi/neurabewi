//! Local virtual laboratory. No browser-side plant model.
#![forbid(unsafe_code)]
mod profile;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};
use stepper_sim::{
    Load,
    bench::{Bench, ChildCommand, Environment},
};

#[cfg(test)]
const PERIOD_NS: u64 = 50_000;
const HISTORY: usize = 2000;
const BATCH: usize = 20;
const PUBLISH_INTERVAL: Duration = Duration::from_millis(100);
const QUEUE_CAPACITY: usize = 32;
use tokio::sync::{mpsc, oneshot, watch};
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Slow,
    Fast,
    Coast,
    Brake,
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Phase {
    duty: i16,
    mode: Mode,
}
impl Phase {
    fn excitation(self) -> Excitation {
        match self.mode {
            Mode::Coast => Excitation::Coast,
            Mode::Brake => Excitation::Brake,
            Mode::Slow | Mode::Fast => Excitation::Pwm {
                direction: if self.duty < 0 {
                    Direction::Reverse
                } else {
                    Direction::Forward
                },
                decay: if matches!(self.mode, Mode::Slow) {
                    Decay::Slow
                } else {
                    Decay::Fast
                },
                duty: Duty(
                    u16::try_from((u32::from(self.duty.unsigned_abs()) * 65535 + 50) / 100)
                        .unwrap(),
                ),
            },
        }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Command {
    a: Phase,
    b: Phase,
    torque_mnm: f64,
}
impl Default for Command {
    fn default() -> Self {
        let p = Phase {
            duty: 0,
            mode: Mode::Coast,
        };
        Self {
            a: p,
            b: p,
            torque_mnm: 0.0,
        }
    }
}
impl Command {
    fn valid(self) -> bool {
        (-100..=100).contains(&self.a.duty)
            && (-100..=100).contains(&self.b.duty)
            && self.torque_mnm.is_finite()
            && self.torque_mnm.abs() <= 50.0
    }
}
#[derive(Clone, Copy, Serialize)]
struct Sample {
    time_ns: u64,
    current_a: f64,
    current_b: f64,
    bus_v: f64,
    angle_rad: f64,
    velocity_rad_s: f64,
    copper_c: f64,
    case_c: Option<f64>,
    source_j: f64,
    returned_j: f64,
}
struct Session {
    bench: Bench<'static>,
    command: Command,
    running: bool,
    cycles: u64,
    error: Option<String>,
    history: VecDeque<Sample>,
    factor: f64,
}
impl Session {
    fn new() -> Self {
        let mut s = Self {
            bench: profile::build(),
            command: Command::default(),
            running: false,
            cycles: 0,
            error: None,
            history: VecDeque::with_capacity(HISTORY),
            factor: 0.0,
        };
        s.record();
        s
    }
    fn record(&mut self) {
        let p = self.bench.observe();
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(Sample {
            time_ns: self.bench.child_frame().now,
            current_a: p.motor.current_a,
            current_b: p.motor.current_b,
            bus_v: p.bus_voltage_v,
            angle_rad: p.motor.angle_rad,
            velocity_rad_s: p.motor.velocity_rad_s,
            copper_c: p.motor.temperature_c,
            case_c: p.case_temperature_c,
            source_j: p.energy.source_work_j,
            returned_j: p.energy.bus_returned_j,
        });
    }
    fn tick(&mut self) {
        if !self.running {
            return;
        }
        let start = Instant::now();
        let mut completed = 0_u32;
        for _ in 0..BATCH {
            let cmd = ChildCommand {
                a: self.command.a.excitation(),
                b: self.command.b.excitation(),
            };
            let load = Load {
                parent_torque_nm: self.command.torque_mnm * 0.001,
                gravity_nm: 0.001,
            };
            if let Err(e) = self.bench.run_cycle(cmd, load, Environment::default()) {
                self.error = Some(format!("{e:?}"));
                self.running = false;
                break;
            }
            self.cycles += 1;
            completed += 1;
            self.record();
        }
        self.factor = f64::from(completed) * 50e-6 / start.elapsed().as_secs_f64().max(1e-9);
    }
}
// The simulation thread is the exclusive owner of Session.
// HTTP readers receive immutable, pre-serialized snapshots. No request
// can acquire a lock held by physical integration.
#[derive(Clone)]
struct Shared {
    requests: mpsc::Sender<Request>,
    snapshots: watch::Receiver<Arc<String>>,
}
#[derive(Serialize)]
struct Snapshot {
    generation: u64,
    running: bool,
    cycles: u64,
    factor: f64,
    error: Option<String>,
    command: Command,
    samples: Vec<Sample>,
    child: String,
    parent: String,
    pins: String,
}
fn encode(s: &Session, generation: u64) -> Arc<String> {
    Arc::new(
        serde_json::to_string(&Snapshot {
            generation,
            running: s.running,
            cycles: s.cycles,
            factor: s.factor,
            error: s.error.clone(),
            command: s.command,
            samples: s.history.iter().copied().collect(),
            child: format!("{:#?}", s.bench.child_frame()),
            parent: format!("{:#?}", s.bench.parent_frame()),
            pins: format!("{:#?}", s.bench.pin_stats()),
        })
        .expect("serializable snapshot"),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Start,
    Pause,
    Reset,
}

enum Mutation {
    Command(Command),
    Control(Action),
}
struct Request {
    mutation: Mutation,
    reply: oneshot::Sender<StatusCode>,
}

fn mutate(s: &mut Session, generation: &mut u64, mutation: &Mutation) -> StatusCode {
    match mutation {
        Mutation::Command(c) => {
            if !c.valid() {
                return StatusCode::UNPROCESSABLE_ENTITY;
            }
            s.command = *c;
            // A disabled phase has no meaningful duty.
            for phase in [&mut s.command.a, &mut s.command.b] {
                if matches!(phase.mode, Mode::Coast | Mode::Brake) {
                    phase.duty = 0;
                }
            }
        }
        Mutation::Control(Action::Start) if s.error.is_some() => return StatusCode::CONFLICT,
        Mutation::Control(Action::Start) => s.running = true,
        Mutation::Control(Action::Pause) => {
            s.running = false;
            s.factor = 0.0;
        }
        Mutation::Control(Action::Reset) => {
            let Some(next) = generation.checked_add(1) else {
                return StatusCode::CONFLICT;
            };
            *s = Session::new();
            *generation = next;
        }
    }
    StatusCode::NO_CONTENT
}

fn worker(mut s: Session, mut rx: mpsc::Receiver<Request>, tx: &watch::Sender<Arc<String>>) {
    let mut generation = 0;
    let mut published = Instant::now();
    loop {
        // Drain at most one bounded queue per iteration: neither requests
        // nor physics can monopolize the worker indefinitely.
        for _ in 0..QUEUE_CAPACITY {
            let req = match rx.try_recv() {
                Ok(req) => req,
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            };
            let status = mutate(&mut s, &mut generation, &req.mutation);
            if status.is_success() {
                tx.send_replace(encode(&s, generation));
                published = Instant::now();
            }
            // An acknowledged reset/pause always has a corresponding snapshot.
            let _ = req.reply.send(status);
        }
        if s.running {
            s.tick();
            if !s.running || published.elapsed() >= PUBLISH_INTERVAL {
                tx.send_replace(encode(&s, generation));
                published = Instant::now();
            }
        } else {
            // No busy polling when paused. Wake immediately for a command.
            let Some(req) = rx.blocking_recv() else {
                return;
            };
            let status = mutate(&mut s, &mut generation, &req.mutation);
            if status.is_success() {
                tx.send_replace(encode(&s, generation));
                published = Instant::now();
            }
            let _ = req.reply.send(status);
        }
    }
}

async fn snapshot(State(s): State<Shared>) -> impl axum::response::IntoResponse {
    let data = s.snapshots.borrow().clone();
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/json"),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        data.as_str().to_owned(),
    )
}
async fn submit(s: Shared, mutation: Mutation) -> StatusCode {
    let (reply, result) = oneshot::channel();
    match s.requests.try_send(Request { mutation, reply }) {
        Ok(()) => result.await.unwrap_or(StatusCode::SERVICE_UNAVAILABLE),
        Err(mpsc::error::TrySendError::Full(_)) => StatusCode::TOO_MANY_REQUESTS,
        Err(mpsc::error::TrySendError::Closed(_)) => StatusCode::SERVICE_UNAVAILABLE,
    }
}
async fn command(State(s): State<Shared>, Json(c): Json<Command>) -> StatusCode {
    if !c.valid() {
        return StatusCode::UNPROCESSABLE_ENTITY;
    }
    submit(s, Mutation::Command(c)).await
}
async fn control(State(s): State<Shared>, Json(a): Json<Action>) -> StatusCode {
    submit(s, Mutation::Control(a)).await
}
#[tokio::main]
async fn main() {
    let session = Session::new();
    let (tx, snapshots) = watch::channel(encode(&session, 0));
    let (requests, rx) = mpsc::channel(QUEUE_CAPACITY);
    std::thread::spawn(move || worker(session, rx, &tx));
    let s = Shared {
        requests,
        snapshots,
    };
    let app = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route("/api/state", get(snapshot))
        .route("/api/command", post(command))
        .route("/api/control", post(control))
        .with_state(s);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    println!("NeuraBeWI Lab: http://127.0.0.1:8080");
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_history() {
        let mut s = Session::new();
        s.tick();
        assert_eq!(s.cycles, 0);
        s.running = true;
        s.tick();
        assert_eq!(s.cycles, BATCH as u64);
        assert!(s.error.is_none());
        assert_eq!(s.history.back().unwrap().time_ns, s.cycles * PERIOD_NS);
        s.running = false;
        s.tick();
        assert_eq!(s.cycles, BATCH as u64);
    }
    #[test]
    fn reset_generation_and_fault_lifecycle() {
        let mut s = Session::new();
        let mut generation = 0;
        s.error = Some("injected test fault".into());
        assert_eq!(
            mutate(&mut s, &mut generation, &Mutation::Control(Action::Start)),
            StatusCode::CONFLICT
        );
        assert_eq!(
            mutate(&mut s, &mut generation, &Mutation::Control(Action::Reset)),
            StatusCode::NO_CONTENT
        );
        assert_eq!(generation, 1);
        assert_eq!(s.cycles, 0);
        assert!(!s.running && s.error.is_none());
        let snapshot: serde_json::Value = serde_json::from_str(&encode(&s, generation)).unwrap();
        assert_eq!(snapshot["generation"], 1);
        assert_eq!(snapshot["command"]["torque_mnm"], 0.0);
    }

    #[tokio::test]
    async fn acknowledged_mutations_publish_before_reply() {
        let s = Session::new();
        let (tx, snapshots) = watch::channel(encode(&s, 0));
        let (requests, rx) = mpsc::channel(QUEUE_CAPACITY);
        let thread = std::thread::spawn(move || worker(s, rx, &tx));
        let shared = Shared {
            requests,
            snapshots,
        };
        assert_eq!(
            submit(shared.clone(), Mutation::Control(Action::Start)).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            submit(shared.clone(), Mutation::Control(Action::Pause)).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            submit(shared.clone(), Mutation::Control(Action::Reset)).await,
            StatusCode::NO_CONTENT
        );
        let v: serde_json::Value =
            serde_json::from_str(shared.snapshots.borrow().as_str()).unwrap();
        assert_eq!(v["generation"], 1);
        assert_eq!(v["cycles"], 0);
        assert_eq!(v["running"], false);
        drop(shared);
        thread.join().unwrap();
    }

    #[test]
    fn commands_validate_all_fields() {
        let mut c = Command::default();
        assert!(c.valid());
        c.torque_mnm = f64::NAN;
        assert!(!c.valid());
        c.torque_mnm = 0.0;
        c.a.duty = 101;
        assert!(!c.valid());
    }
}
