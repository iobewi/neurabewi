//! Local virtual laboratory. No browser-side plant model.
#![forbid(unsafe_code)]
mod profile;

use axum::{Router, Json, extract::State, http::StatusCode, response::Html, routing::{get, post}};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, sync::{Arc, Mutex}, time::{Duration, Instant}};
use stepper_sim::{Load, bench::{Bench, ChildCommand, Environment}};

const PERIOD_NS: u64 = 50_000;
const HISTORY: usize = 2000;
const BATCH: usize = 100;
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode { Slow, Fast, Coast, Brake }
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Phase { duty: i16, mode: Mode }
impl Phase {
    fn excitation(self) -> Excitation {
        match self.mode {
            Mode::Coast => Excitation::Coast,
            Mode::Brake => Excitation::Brake,
            Mode::Slow | Mode::Fast => Excitation::Pwm {
                direction: if self.duty < 0 { Direction::Reverse } else { Direction::Forward },
                decay: if matches!(self.mode, Mode::Slow) { Decay::Slow } else { Decay::Fast },
                duty: Duty(u16::try_from((u32::from(self.duty.unsigned_abs()) * 65535 + 50) / 100).unwrap()),
            },
        }
    }
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Command { a: Phase, b: Phase, torque_mnm: f64 }
impl Default for Command {
    fn default() -> Self {
        let p = Phase { duty: 0, mode: Mode::Coast };
        Self { a: p, b: p, torque_mnm: 0.0 }
    }
}
impl Command {
    fn valid(self) -> bool {
        (-100..=100).contains(&self.a.duty) && (-100..=100).contains(&self.b.duty)
            && self.torque_mnm.is_finite() && self.torque_mnm.abs() <= 50.0
    }
}
#[derive(Clone, Copy, Serialize)]
struct Sample {
    time_ns: u64,
    current_a: f64, current_b: f64, bus_v: f64,
    angle_rad: f64, velocity_rad_s: f64,
    copper_c: f64, case_c: Option<f64>,
    source_j: f64, returned_j: f64,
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
        let mut s = Self { bench: profile::build(), command: Command::default(), running: false,
            cycles: 0, error: None, history: VecDeque::with_capacity(HISTORY), factor: 0.0 };
        s.record();
        s
    }
    fn record(&mut self) {
        let p = self.bench.observe();
        if self.history.len() == HISTORY { self.history.pop_front(); }
        self.history.push_back(Sample {
            time_ns: self.bench.child_frame().now,
            current_a: p.motor.current_a, current_b: p.motor.current_b,
            bus_v: p.bus_voltage_v, angle_rad: p.motor.angle_rad,
            velocity_rad_s: p.motor.velocity_rad_s, copper_c: p.motor.temperature_c,
            case_c: p.case_temperature_c, source_j: p.energy.source_work_j,
            returned_j: p.energy.bus_returned_j,
        });
    }
    fn tick(&mut self) {
        if !self.running { return; }
        let start = Instant::now();
        let before = self.cycles;
        for _ in 0..BATCH {
            let cmd = ChildCommand { a: self.command.a.excitation(), b: self.command.b.excitation() };
            let load = Load { parent_torque_nm: self.command.torque_mnm * 0.001, gravity_nm: 0.001 };
            if let Err(e) = self.bench.run_cycle(cmd, load, Environment::default()) {
                self.error = Some(format!("{e:?}"));
                self.running = false;
                break;
            }
            self.cycles += 1;
            self.record();
        }
        self.factor = (self.cycles - before) as f64 * PERIOD_NS as f64 * 1e-9 / start.elapsed().as_secs_f64().max(1e-9);
    }
}
type Shared = Arc<Mutex<Session>>;
#[derive(Serialize)]
struct Snapshot {
    running: bool, cycles: u64, factor: f64, error: Option<String>,
    command: Command, samples: Vec<Sample>, child: String, parent: String,
    pins: String,
}
async fn snapshot(State(s): State<Shared>) -> Json<Snapshot> {
    let s = s.lock().unwrap();
    Json(Snapshot { running: s.running, cycles: s.cycles, factor: s.factor, error: s.error.clone(),
        command: s.command, samples: s.history.iter().copied().collect(),
        child: format!("{:#?}", s.bench.child_frame()), parent: format!("{:#?}", s.bench.parent_frame()),
        pins: format!("{:#?}", s.bench.pin_stats()) })
}
async fn command(State(s): State<Shared>, Json(c): Json<Command>) -> StatusCode {
    if !c.valid() { return StatusCode::UNPROCESSABLE_ENTITY; }
    s.lock().unwrap().command = c;
    StatusCode::NO_CONTENT
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action { Start, Pause, Reset }
async fn control(State(s): State<Shared>, Json(a): Json<Action>) -> StatusCode {
    let mut s = s.lock().unwrap();
    match a {
        Action::Start if s.error.is_some() => return StatusCode::CONFLICT,
        Action::Start => s.running = true,
        Action::Pause => s.running = false,
        Action::Reset => *s = Session::new(),
    }
    StatusCode::NO_CONTENT
}
#[tokio::main]
async fn main() {
    let s = Arc::new(Mutex::new(Session::new()));
    let worker = s.clone();
    std::thread::spawn(move || loop {
        let running = {
            let mut s = worker.lock().unwrap();
            s.tick();
            s.running
        };
        if running { std::thread::yield_now(); } else { std::thread::sleep(Duration::from_millis(10)); }
    });
    let app = Router::new().route("/", get(|| async { Html(include_str!("../web/index.html")) }))
        .route("/api/state", get(snapshot)).route("/api/command", post(command))
        .route("/api/control", post(control)).with_state(s);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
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
