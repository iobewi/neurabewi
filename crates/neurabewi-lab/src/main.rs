//! Local virtual laboratory. No browser-side plant model.
#![forbid(unsafe_code)]
mod profile;
mod collector;

use axum::{
    Json, Router,
    extract::{State, Query},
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
    collector: collector::Collector,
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
            collector: collector::Collector::new(),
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
            let trace = match self.bench.run_cycle_observed(cmd, load, Environment::default()) {
                Ok(trace) => trace,
                Err(e) => {
                    self.error = Some(format!("{e:?}"));
                    self.running = false;
                    break;
                }
            };
            self.cycles += 1;
            self.collector.record(self.cycles, &trace);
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
    snapshots: watch::Receiver<Arc<Snapshot>>,
}
// Publish immutable typed values, never JSON, on the physics thread.
struct Snapshot {
    generation: u64,
    running: bool,
    cycles: u64,
    factor: f64,
    error: Option<String>,
    command: Command,
    samples: Vec<Sample>,
    child: stepper_sim::bench::ChildFrame,
    parent: stepper_sim::bench::ParentFrame,
    pins: Option<[stepper_sim::monitoring::PinStats; 4]>,
    // Publish a bounded live window; larger histories are queried separately
    // through the same immutable snapshot.
    fast: Vec<collector::Bucket>,
    long: Vec<collector::Bucket>,
    pending: Option<collector::Bucket>,
    detail: Vec<collector::Detail>,
}
fn capture(s: &Session, generation: u64) -> Arc<Snapshot> {
    Arc::new(Snapshot {
        generation, running: s.running, cycles: s.cycles, factor: s.factor,
        error: s.error.clone(), command: s.command,
        samples: s.history.iter().copied().collect(),
        child: s.bench.child_frame(), parent: s.bench.parent_frame(), pins: s.bench.pin_stats(),
        fast: s.collector.fast.iter().copied().collect(),
        long: s.collector.long.iter().copied().collect(),
        pending: s.collector.pending,
        detail: s.collector.detail.iter().cloned().collect(),
    })
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    generation: Option<u64>,
    after: Option<u64>,
}
#[derive(Serialize)]
struct StateResponse<'a> {
    generation: u64, running: bool, cycles: u64, factor: f64,
    error: &'a Option<String>, command: Command,
    samples: &'a [Sample], latest: Sample, replace: bool,
    child: String, parent: String, pins: String,
}
fn state_json(s: &Snapshot, cursor: &Cursor) -> String {
    let oldest = s.samples[0].time_ns / 50_000;
    let replace = cursor.generation != Some(s.generation)
        || cursor.after.is_none_or(|n| n > s.cycles || n.saturating_add(1) < oldest);
    let start = if replace { 0 } else {
        s.samples.partition_point(|p| p.time_ns / 50_000 <= cursor.after.unwrap())
    };
    serde_json::to_string(&StateResponse {
        generation: s.generation, running: s.running, cycles: s.cycles, factor: s.factor,
        error: &s.error, command: s.command, samples: &s.samples[start..],
        latest: *s.samples.last().unwrap(), replace,
        child: format!("{:#?}", s.child), parent: format!("{:#?}", s.parent), pins: format!("{:#?}", s.pins),
    }).expect("serializable state")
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

fn worker(mut s: Session, mut rx: mpsc::Receiver<Request>, tx: &watch::Sender<Arc<Snapshot>>) {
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
                tx.send_replace(capture(&s, generation));
                published = Instant::now();
            }
            // An acknowledged reset/pause always has a corresponding snapshot.
            let _ = req.reply.send(status);
        }
        if s.running {
            s.tick();
            if !s.running || published.elapsed() >= PUBLISH_INTERVAL {
                tx.send_replace(capture(&s, generation));
                published = Instant::now();
            }
        } else {
            // No busy polling when paused. Wake immediately for a command.
            let Some(req) = rx.blocking_recv() else {
                return;
            };
            let status = mutate(&mut s, &mut generation, &req.mutation);
            if status.is_success() {
                tx.send_replace(capture(&s, generation));
                published = Instant::now();
            }
            let _ = req.reply.send(status);
        }
    }
}

fn json_response(body: String) -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "application/json"),
      (axum::http::header::CACHE_CONTROL, "no-store")], body)
}
async fn snapshot(State(s): State<Shared>, Query(cursor): Query<Cursor>) -> impl axum::response::IntoResponse {
    let data = s.snapshots.borrow().clone();
    json_response(state_json(&data, &cursor))
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Level { Fast, Long, Detail }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceQuery {
    level: Level,
    generation: Option<u64>,
    after: Option<u64>,
}
#[derive(Serialize)]
struct TraceResponse<'a, T> {
    generation: u64, cycles: u64, replace: bool,
    oldest_cycle: Option<u64>, next_after: u64,
    records: &'a [T], partial: Option<collector::Bucket>,
}
fn trace_json<T: Serialize>(s: &Snapshot, query: &TraceQuery, records: &[T],
    cycle: impl Fn(&T) -> u64, last_cycle: impl Fn(&T) -> u64,
    partial: Option<collector::Bucket>, stride: u64) -> String {
    let oldest = records.first().map(&cycle);
    let newest = records.last().map_or(0, last_cycle);
    let replace = query.generation != Some(s.generation)
        || query.after.is_none_or(|n| n > newest || oldest.is_some_and(|first| n.saturating_add(stride) < first));
    let start = if replace { 0 } else { records.partition_point(|r| cycle(r) <= query.after.unwrap()) };
    serde_json::to_string(&TraceResponse {
        generation: s.generation, cycles: s.cycles, replace, oldest_cycle: oldest,
        next_after: newest, records: &records[start..], partial,
    }).expect("serializable trace")
}
async fn trace(State(s): State<Shared>, Query(q): Query<TraceQuery>) -> impl axum::response::IntoResponse {
    let data = s.snapshots.borrow().clone();
    let body = match q.level {
        Level::Fast => trace_json(&data, &q, &data.fast, |b| b.first_cycle, |b| b.last_cycle, None, 1),
        Level::Long => trace_json(&data, &q, &data.long, |b| b.first_cycle, |b| b.last_cycle, data.pending, 1),
        Level::Detail => trace_json(&data, &q, &data.detail, |b| b.cycle, |b| b.cycle, None, 1),
    };
    json_response(body)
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
    let (tx, snapshots) = watch::channel(capture(&session, 0));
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
        .route("/api/trace", get(trace))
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
        let snapshot: serde_json::Value = serde_json::from_str(&state_json(&capture(&s, generation), &Cursor::default())).unwrap();
        assert_eq!(snapshot["generation"], 1);
        assert_eq!(snapshot["command"]["torque_mnm"], 0.0);
    }

    #[tokio::test]
    async fn acknowledged_mutations_publish_before_reply() {
        let s = Session::new();
        let (tx, snapshots) = watch::channel(capture(&s, 0));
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
            serde_json::from_str(&state_json(&shared.snapshots.borrow(), &Cursor::default())).unwrap();
        assert_eq!(v["generation"], 1);
        assert_eq!(v["cycles"], 0);
        assert_eq!(v["running"], false);
        drop(shared);
        thread.join().unwrap();
    }

    #[test]
    fn delta_and_generation_recovery() {
        let mut s = Session::new();
        s.running = true;
        s.tick();
        let data = capture(&s, 3);
        let cursor = Cursor { generation: Some(3), after: Some(s.cycles - 1) };
        let v: serde_json::Value = serde_json::from_str(&state_json(&data, &cursor)).unwrap();
        assert_eq!(v["replace"], false);
        assert_eq!(v["samples"].as_array().unwrap().len(), 1);
        let cursor = Cursor { generation: Some(2), after: Some(s.cycles) };
        let v: serde_json::Value = serde_json::from_str(&state_json(&data, &cursor)).unwrap();
        assert_eq!(v["replace"], true);
        assert_eq!(data.fast.len(), BATCH);
        let q = TraceQuery { level: Level::Detail, generation: Some(3), after: Some(s.cycles - 1) };
        let v: serde_json::Value = serde_json::from_str(&trace_json(&data, &q, &data.detail, |b| b.cycle, |b| b.cycle, None, 1)).unwrap();
        assert!(v["records"].as_array().unwrap().iter().all(|r| r["cycle"] == s.cycles));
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
