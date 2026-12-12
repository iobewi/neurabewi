//! Local virtual laboratory. No browser-side plant model.
#![forbid(unsafe_code)]
mod collector;
mod experiment;
mod perception;
mod profile;
mod remote;

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use neurabewi_link::{DEFAULT_ADDRESS, Output, Tick, TickId, local_address};
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Instant,
};
use stepper_sim::{
    Load,
    bench::{Bench, BenchError, ChildCommand, ElectricalSegment, Environment},
};

#[cfg(test)]
const PERIOD_NS: u64 = 50_000;
const HISTORY: usize = 2000;
const SAMPLE_STRIDE: u64 = 200;
const PAGE_CYCLES: u64 = 128;
const DETAIL_PAGE_CYCLES: u64 = 16;
const BATCH: usize = 20;
const QUEUE_CAPACITY: usize = 128;
use tokio::sync::{Semaphore, mpsc, oneshot};
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Slow,
    Fast,
    Coast,
    Brake,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct Phase {
    duty: i16,
    mode: Mode,
}
impl Phase {
    const COAST: Self = Self {
        duty: 0,
        mode: Mode::Coast,
    };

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
    #[serde(default)]
    position_deg: Option<f64>,
}
impl Default for Command {
    fn default() -> Self {
        Self {
            a: Phase::COAST,
            b: Phase::COAST,
            torque_mnm: 0.0,
            position_deg: None,
        }
    }
}
impl Command {
    fn valid(self) -> bool {
        (-100..=100).contains(&self.a.duty)
            && (-100..=100).contains(&self.b.duty)
            && self.torque_mnm.is_finite()
            && self.torque_mnm.abs() <= 50.0
            && self.position_deg.is_none_or(|angle| {
                angle.is_finite() && angle.abs() <= 180.0 && self.torque_mnm >= 0.0
            })
    }

    // External virtual compliant hand, not an actuator command. Sampled once
    // per PWM cycle, with shortest angular error and bounded torque.
    fn supervisor_torque(self, angle: f64, velocity: f64) -> f64 {
        let Some(target) = self.position_deg else {
            return self.torque_mnm * 0.001;
        };
        let limit = self.torque_mnm * 0.001;
        let error = (target.to_radians() - angle + std::f64::consts::PI)
            .rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        (0.10 * error - 0.002 * velocity).clamp(-limit, limit)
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
    controller: Option<remote::Link>,
    controller_notice: Option<String>,
    configuration: profile::BenchProfile,
    command: Command,
    running: bool,
    cycles: u64,
    error: Option<String>,
    history: VecDeque<Sample>,
    pending: Vec<(u64, Vec<stepper_sim::bench::ElectricalSegment>)>,
    perception_observer: perception::Observer,
    perception_pending: Vec<perception::Record>,
    latest: Option<Sample>,
    factor: f64,
}
impl Session {
    #[cfg(test)]
    fn new() -> Self {
        Self::configured(profile::BenchProfile::default()).expect("valid nominal profile")
    }

    fn configured(configuration: profile::BenchProfile) -> Result<Self, String> {
        let bench = profile::build_profile(&configuration)?;
        let mut s = Self {
            bench,
            controller: None,
            controller_notice: None,
            configuration,
            command: Command::default(),
            running: false,
            cycles: 0,
            error: None,
            history: VecDeque::with_capacity(HISTORY),
            pending: Vec::with_capacity(BATCH),
            perception_observer: perception::Observer::default(),
            perception_pending: Vec::with_capacity(BATCH),
            latest: None,
            factor: 0.0,
        };
        s.record();
        Ok(s)
    }
    fn record(&mut self) {
        let p = self.bench.observe();
        let sample = Sample {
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
        };
        self.latest = Some(sample);
        if self.cycles % SAMPLE_STRIDE == 0 {
            if self.history.len() == HISTORY {
                self.history.pop_front();
            }
            self.history.push_back(sample);
        }
    }
    fn restore_controller(&mut self, previous: &mut Self) {
        self.controller = previous.controller.take();
        if let Some(controller) = &mut self.controller {
            controller.reset();
        }
    }

    fn disconnect_controller(&mut self, reason: Option<&str>) {
        self.controller = None;
        self.running = false;
        self.factor = 0.0;
        self.command.a = Phase::COAST;
        self.command.b = Phase::COAST;
        self.controller_notice = Some(reason.map_or_else(
            || "Contrôleur déconnecté. Reprise manuelle disponible.".into(),
            |reason| format!("Contrôleur déconnecté ({reason}). Reprise manuelle disponible."),
        ));
    }

    fn advance_cycle(&mut self) -> Result<Vec<ElectricalSegment>, BenchError> {
        let [a, b] = self
            .controller
            .as_ref()
            .map_or([self.command.a, self.command.b], |controller| {
                controller.activity.phases
            });
        let cmd = ChildCommand {
            a: a.excitation(),
            b: b.excitation(),
        };
        let torque = if self.command.position_deg.is_some() {
            self.command.supervisor_torque(
                self.bench.rotor_angle_rad(),
                self.bench.observe().motor.velocity_rad_s,
            )
        } else {
            self.command.torque_mnm * 0.001
        };
        let load = Load {
            parent_torque_nm: torque,
            gravity_nm: self.configuration.gravity_nm,
        };
        let trace = self
            .bench
            .run_cycle_observed(cmd, load, Environment::default())?;
        self.cycles += 1;
        Ok(trace)
    }

    fn tick(&mut self, generation: u64) -> bool {
        if !self.running {
            return true;
        }
        let start = Instant::now();
        let mut completed = 0_u32;
        let mut waiting = false;
        for _ in 0..BATCH {
            if let Some(controller) = &mut self.controller {
                match controller.gate(
                    TickId {
                        generation,
                        cycle: self.cycles,
                    },
                    || self.bench.child_frame(),
                ) {
                    Ok(true) => {}
                    Ok(false) => {
                        waiting = true;
                        break;
                    }
                    Err(()) => {
                        self.disconnect_controller(None);
                        break;
                    }
                }
            }
            let trace = match self.advance_cycle() {
                Ok(trace) => trace,
                Err(e) => {
                    self.error = Some(format!("{e:?}"));
                    self.running = false;
                    break;
                }
            };
            self.pending.push((self.cycles, trace));
            self.perception_pending
                .push(self.perception_observer.record(
                    self.cycles,
                    &self.bench.child_frame(),
                    &self.bench.parent_frame(),
                ));
            completed += 1;
            self.record();
        }
        self.factor = f64::from(completed) * (f64::from(self.configuration.period_ns) * 1e-9)
            / start.elapsed().as_secs_f64().max(1e-9);
        waiting
    }
}
// The worker owns the plant. The published store is locked only to
// append one batch or copy one bounded page, never during integration
// or serialization. There is only one copy of the electrical rings.
#[derive(Clone)]
struct Shared {
    requests: mpsc::Sender<Request>,
    published: Arc<Mutex<Published>>,
    trace_slots: Arc<Semaphore>,
}
#[derive(Clone)]
struct Snapshot {
    configuration: profile::BenchProfile,
    generation: u64,
    running: bool,
    cycles: u64,
    factor: f64,
    error: Option<String>,
    command: Command,
    embryo: Option<remote::Activity>,
    latest: Sample,
    rotor_angle_rad: f64,
    child: stepper_sim::bench::ChildFrame,
    parent: stepper_sim::bench::ParentFrame,
    pins: Option<[stepper_sim::monitoring::PinStats; 4]>,
}
struct Published {
    state: Snapshot,
    samples: VecDeque<Sample>,
    collector: collector::Collector,
    perceptions: perception::History,
}
fn capture(s: &Session, generation: u64) -> Snapshot {
    Snapshot {
        configuration: s.configuration.clone(),
        generation,
        running: s.running,
        cycles: s.cycles,
        factor: s.factor,
        error: s.error.clone().or_else(|| s.controller_notice.clone()),
        command: s.command,
        embryo: s.controller.as_ref().map(|controller| controller.activity),
        latest: s.latest.unwrap(),
        rotor_angle_rad: s.bench.rotor_angle_rad(),
        child: s.bench.child_frame(),
        parent: s.bench.parent_frame(),
        pins: s.bench.pin_stats(),
    }
}
impl Published {
    fn new(s: &Session) -> Self {
        Self {
            state: capture(s, 0),
            samples: s.history.clone(),
            collector: collector::Collector::new(),
            perceptions: perception::History::new(),
        }
    }
    fn update(&mut self, s: &mut Session, generation: u64) {
        if self.state.generation != generation {
            self.collector = collector::Collector::new();
            self.perceptions = perception::History::new();
            self.samples.clear();
        }
        for (cycle, trace) in s.pending.drain(..) {
            self.collector.record(cycle, &trace);
        }
        for record in s.perception_pending.drain(..) {
            self.perceptions.record(&record);
        }
        let after = self.samples.back().map(|p| p.time_ns);
        let start = s
            .history
            .partition_point(|p| after.is_some_and(|n| p.time_ns <= n));
        for sample in s.history.iter().skip(start) {
            if self.samples.len() == HISTORY {
                self.samples.pop_front();
            }
            self.samples.push_back(*sample);
        }
        self.state = capture(s, generation);
    }
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    generation: Option<u64>,
    after: Option<u64>,
}
#[derive(Serialize)]
struct PinSummary {
    min_v: Option<f64>,
    max_v: Option<f64>,
    excursions: u64,
    flagged_segment_s: f64,
    unknown_s: f64,
}

impl From<stepper_sim::monitoring::PinStats> for PinSummary {
    fn from(p: stepper_sim::monitoring::PinStats) -> Self {
        Self {
            min_v: p.min_v,
            max_v: p.max_v,
            excursions: p.excursions,
            flagged_segment_s: p.flagged_segment_s,
            unknown_s: p.unknown_s,
        }
    }
}

#[derive(Serialize)]
struct StateResponse {
    period_ns: u32,
    generation: u64,
    running: bool,
    cycles: u64,
    factor: f64,
    error: Option<String>,
    command: Command,
    embryo: Option<remote::Activity>,
    samples: Vec<Sample>,
    latest: Sample,
    rotor_angle_rad: f64,
    replace: bool,
    next_after: u64,
    child: String,
    parent: String,
    pins: String,
    pin_stats: Option<[PinSummary; 4]>,
}
fn state_json(p: &Published, cursor: &Cursor) -> StateResponse {
    let s = &p.state;
    let period = u64::from(s.configuration.period_ns);
    let oldest = p.samples[0].time_ns / period;
    let newest = p.samples.back().unwrap().time_ns / period;
    let replace = cursor.generation != Some(s.generation)
        || cursor.after.is_none_or(|n| {
            n > newest || n % SAMPLE_STRIDE != 0 || n.saturating_add(SAMPLE_STRIDE) < oldest
        });
    let start = if replace {
        p.samples.len().saturating_sub(200)
    } else {
        p.samples
            .partition_point(|p| p.time_ns / period <= cursor.after.unwrap())
    };
    StateResponse {
        period_ns: s.configuration.period_ns,
        generation: s.generation,
        running: s.running,
        cycles: s.cycles,
        factor: s.factor,
        error: s.error.clone(),
        command: s.command,
        embryo: s.embryo,
        samples: p.samples.iter().skip(start).copied().collect(),
        latest: s.latest,
        rotor_angle_rad: s.rotor_angle_rad,
        replace,
        next_after: newest,
        child: format!("{:#?}", s.child),
        parent: format!("{:#?}", s.parent),
        pins: format!("{:#?}", s.pins),
        pin_stats: s.pins.map(|pins| pins.map(PinSummary::from)),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Start,
    Pause,
    Reset,
    ReleaseTorque,
}

enum Mutation {
    Configure {
        generation: u64,
        profile: Box<profile::BenchProfile>,
    },
    Command(Command),
    Control(Action),
    Attach {
        id: u64,
        send: mpsc::Sender<Tick>,
        seed: u64,
    },
    ControllerReply {
        id: u64,
        output: Output,
    },
    Detach {
        id: u64,
        error: Option<String>,
    },
}
struct Request {
    mutation: Mutation,
    reply: oneshot::Sender<StatusCode>,
}

fn mutate(s: &mut Session, generation: &mut u64, mutation: &Mutation) -> StatusCode {
    match mutation {
        Mutation::Configure {
            generation: expected,
            profile,
        } => {
            if s.running || *expected != *generation {
                return StatusCode::CONFLICT;
            }
            let Some(next) = generation.checked_add(1) else {
                return StatusCode::CONFLICT;
            };
            let Ok(mut candidate) = Session::configured((**profile).clone()) else {
                return StatusCode::UNPROCESSABLE_ENTITY;
            };
            candidate.restore_controller(s);
            *s = candidate;
            *generation = next;
        }
        Mutation::Command(c) => {
            if !c.valid()
                || (s.controller.is_some() && (c.a.mode != Mode::Coast || c.b.mode != Mode::Coast))
            {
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
        Mutation::Control(Action::Start) => {
            s.controller_notice = None;
            s.running = true;
        }
        Mutation::Control(Action::Pause) => {
            s.running = false;
            s.factor = 0.0;
        }
        Mutation::Control(Action::ReleaseTorque) => {
            s.command.torque_mnm = 0.0;
            s.command.position_deg = None;
        }
        Mutation::Control(Action::Reset) => {
            let Some(next) = generation.checked_add(1) else {
                return StatusCode::CONFLICT;
            };
            let Ok(mut candidate) = Session::configured(s.configuration.clone()) else {
                return StatusCode::INTERNAL_SERVER_ERROR;
            };
            candidate.restore_controller(s);
            *s = candidate;
            *generation = next;
        }
        Mutation::Attach { id, send, seed } => {
            if s.running || s.controller.is_some() || s.error.is_some() {
                return StatusCode::CONFLICT;
            }
            s.command.a = Phase::COAST;
            s.command.b = Phase::COAST;
            s.controller_notice = None;
            s.controller = Some(remote::Link::new(*id, send.clone(), *seed, s.cycles));
        }
        Mutation::ControllerReply { id, output } => {
            let Some(link) = s.controller.as_mut().filter(|link| link.id == *id) else {
                return StatusCode::CONFLICT;
            };
            let current = TickId {
                generation: *generation,
                cycle: s.cycles,
            };
            if !link.accept(current, s.bench.child_frame().now, *output) {
                return StatusCode::CONFLICT;
            }
        }
        Mutation::Detach { id, error } => {
            if s.controller.as_ref().is_none_or(|link| link.id != *id) {
                return StatusCode::CONFLICT;
            }
            s.disconnect_controller(error.as_deref());
        }
    }
    StatusCode::NO_CONTENT
}

fn handle_request(
    req: Request,
    s: &mut Session,
    generation: &mut u64,
    published: &Mutex<Published>,
) {
    let status = mutate(s, generation, &req.mutation);
    if status.is_success() {
        published.lock().unwrap().update(s, *generation);
    }
    let _ = req.reply.send(status);
}

fn worker(mut s: Session, mut rx: mpsc::Receiver<Request>, published: &Mutex<Published>) {
    let mut generation = 0;
    loop {
        // Drain at most one bounded queue per iteration.
        for _ in 0..QUEUE_CAPACITY {
            let req = match rx.try_recv() {
                Ok(req) => req,
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            };
            handle_request(req, &mut s, &mut generation, published);
        }
        let wait = if s.running {
            let wait = s.tick(generation);
            published.lock().unwrap().update(&mut s, generation);
            wait
        } else {
            true
        };
        if wait {
            // HTTP commands still wake the worker while awaiting a controller reply.
            let Some(req) = rx.blocking_recv() else {
                return;
            };
            handle_request(req, &mut s, &mut generation, published);
        }
    }
}

fn json_response(body: String) -> impl axum::response::IntoResponse {
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/json"),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
}
async fn snapshot(
    State(s): State<Shared>,
    Query(cursor): Query<Cursor>,
) -> impl axum::response::IntoResponse {
    let response = state_json(&s.published.lock().unwrap(), &cursor);
    json_response(serde_json::to_string(&response).expect("serializable state"))
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Level {
    Fast,
    Long,
    Detail,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceQuery {
    level: Level,
    generation: Option<u64>,
    after: Option<u64>,
    // Live reads prefer the most recent bounded page; archival paging
    // returns oldest available first on reset/overflow.
    #[serde(default)]
    live: bool,
}
#[derive(Serialize)]
struct TraceResponse<T> {
    generation: u64,
    cycles: u64,
    replace: bool,
    gap: bool,
    oldest_cycle: Option<u64>,
    next_after: u64,
    more: bool,
    records: Vec<T>,
    partial: Option<collector::Bucket>,
}
fn trace_page<T: Clone>(
    s: &Snapshot,
    query: &TraceQuery,
    records: &VecDeque<T>,
    cycle: impl Fn(&T) -> u64,
    last_cycle: impl Fn(&T) -> u64,
    partial: Option<&collector::Bucket>,
    stride: u64,
) -> TraceResponse<T> {
    let oldest = records.front().map(&cycle);
    let newest = records.back().map_or(0, &last_cycle);
    let invalid = query.generation != Some(s.generation)
        || query.after.is_none_or(|n| {
            n > newest || n % stride != 0 || oldest.is_some_and(|first| n.saturating_add(1) < first)
        });
    let start = if invalid {
        0
    } else {
        records.partition_point(|r| last_cycle(r) <= query.after.unwrap())
    };
    let page_cycles = if matches!(query.level, Level::Detail) {
        DETAIL_PAGE_CYCLES
    } else {
        PAGE_CYCLES * stride
    };
    let tail = newest.saturating_sub(page_cycles).saturating_add(1);
    let live_start = if query.live {
        records.partition_point(|r| last_cycle(r) < tail)
    } else {
        0
    };
    let gap = live_start > start;
    let start = start.max(live_start);
    let end_cycle = records
        .get(start)
        .map_or(newest, |r| cycle(r).saturating_add(page_cycles - 1));
    let page: Vec<T> = records
        .iter()
        .skip(start)
        .take_while(|r| last_cycle(r) <= end_cycle)
        .cloned()
        .collect();
    let next_after = page.last().map_or(newest, &last_cycle);
    let more = next_after < newest;
    TraceResponse {
        generation: s.generation,
        cycles: s.cycles,
        replace: invalid || gap,
        gap: gap || (query.generation == Some(s.generation) && query.after.is_some() && invalid),
        oldest_cycle: oldest,
        next_after,
        more,
        records: page,
        partial: if more { None } else { partial.copied() },
    }
}
async fn trace(State(s): State<Shared>, Query(q): Query<TraceQuery>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let Ok(permit) = s.trace_slots.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    // Only bounded copies under the mutex. CPU serialization is isolated
    // from Tokio's request executor and the physics thread.
    let result = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        match q.level {
            Level::Fast => {
                let page = {
                    let p = s.published.lock().unwrap();
                    trace_page(
                        &p.state,
                        &q,
                        &p.collector.fast,
                        |b| b.first_cycle,
                        |b| b.last_cycle,
                        None,
                        1,
                    )
                };
                serde_json::to_string(&page)
            }
            Level::Long => {
                let page = {
                    let p = s.published.lock().unwrap();
                    trace_page(
                        &p.state,
                        &q,
                        &p.collector.long,
                        |b| b.first_cycle,
                        |b| b.last_cycle,
                        p.collector.pending.as_ref(),
                        200,
                    )
                };
                serde_json::to_string(&page)
            }
            Level::Detail => {
                let page = {
                    let p = s.published.lock().unwrap();
                    trace_page(
                        &p.state,
                        &q,
                        &p.collector.detail,
                        |b| b.cycle,
                        |b| b.cycle,
                        None,
                        1,
                    )
                };
                serde_json::to_string(&page)
            }
        }
    })
    .await;
    match result {
        Ok(Ok(body)) => json_response(body).into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
async fn perceptions(
    State(s): State<Shared>,
    Query(q): Query<perception::Query>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let Ok(permit) = s.trace_slots.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let result = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let page = {
            let p = s.published.lock().unwrap();
            p.perceptions.page(p.state.generation, &q)
        };
        serde_json::to_string(&page)
    })
    .await;
    match result {
        Ok(Ok(body)) => json_response(body).into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
async fn submit(s: Shared, mutation: Mutation) -> StatusCode {
    let (reply, result) = oneshot::channel();
    match s.requests.try_send(Request { mutation, reply }) {
        Ok(()) => result.await.unwrap_or(StatusCode::SERVICE_UNAVAILABLE),
        Err(mpsc::error::TrySendError::Full(_)) => StatusCode::TOO_MANY_REQUESTS,
        Err(mpsc::error::TrySendError::Closed(_)) => StatusCode::SERVICE_UNAVAILABLE,
    }
}
async fn send_request(tx: &mpsc::Sender<Request>, mutation: Mutation) -> StatusCode {
    let (reply, result) = oneshot::channel();
    if tx.send(Request { mutation, reply }).await.is_err() {
        return StatusCode::SERVICE_UNAVAILABLE;
    }
    result.await.unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigurationRequest {
    generation: u64,
    profile: profile::BenchProfile,
}

async fn configuration(State(s): State<Shared>) -> impl axum::response::IntoResponse {
    let response = {
        let p = s.published.lock().unwrap();
        ConfigurationRequest {
            generation: p.state.generation,
            profile: p.state.configuration.clone(),
        }
    };
    json_response(serde_json::to_string(&response).expect("serializable configuration"))
}

async fn configure(State(s): State<Shared>, Json(c): Json<ConfigurationRequest>) -> StatusCode {
    submit(
        s,
        Mutation::Configure {
            generation: c.generation,
            profile: Box::new(c.profile),
        },
    )
    .await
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
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut http = local_address("127.0.0.1:8080")?;
    let mut controller = local_address(DEFAULT_ADDRESS)?;
    let mut trial = None;
    let mut reflex = None;
    let mut angle_mdeg = None;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--http" => http = local_address(&args.next().ok_or("missing HTTP address")?)?,
            "--controller" => controller = local_address(&args.next().ok_or("missing controller address")?)?,
            "--embryo-trial" if reflex.is_none() && trial.is_none() => {
                trial = Some(args.next().ok_or("missing trial seed")?.parse()?);
            }
            "--reflex-trial" if trial.is_none() && reflex.is_none() => {
                let seed = args.next().ok_or("missing trial seed")?.parse()?;
                let windows = args.next().ok_or("missing number of windows")?.parse::<u32>()?;
                if windows == 0 { return Err("reflex trial needs at least one window".into()) }
                reflex = Some((seed, windows));
            }
            "--initial-angle-mdeg" if angle_mdeg.is_none() => {
                angle_mdeg = Some(args.next().ok_or("missing initial angle")?.parse::<i32>()?);
            }
            _ => return Err("Usage: neurabewi-lab [--http ADDRESS] [--controller ADDRESS] [--embryo-trial SEED | --reflex-trial SEED WINDOWS [--initial-angle-mdeg ANGLE]]. For Embryo, start neurabewi-embryo separately.".into()),
        }
    }
    if reflex.is_none() && angle_mdeg.is_some() {
        return Err("--initial-angle-mdeg requires --reflex-trial".into());
    }
    let controller_listener = tokio::net::TcpListener::bind(controller).await?;
    if let Some(seed) = trial {
        eprintln!(
            "Contrôleur attendu sur {}",
            controller_listener.local_addr()?
        );
        return experiment::run(seed, controller_listener, None).await;
    }
    if let Some((seed, windows)) = reflex {
        eprintln!(
            "Contrôleur attendu sur {}",
            controller_listener.local_addr()?
        );
        let spec = experiment::ReflexTrial {
            windows,
            angle_mdeg: angle_mdeg.unwrap_or(0),
        };
        return experiment::run(seed, controller_listener, Some(spec)).await;
    }
    let listener = tokio::net::TcpListener::bind(http).await?;
    let session = Session::configured(profile::BenchProfile::default())?;
    let published = Arc::new(Mutex::new(Published::new(&session)));
    let (requests, rx) = mpsc::channel(QUEUE_CAPACITY);
    let worker_store = published.clone();
    std::thread::spawn(move || worker(session, rx, &worker_store));
    let controller_requests = requests.clone();
    println!("Contrôleur : {}", controller_listener.local_addr()?);
    tokio::spawn(async move {
        if let Err(error) = remote::serve(controller_listener, controller_requests).await {
            eprintln!("Connexion contrôleur indisponible : {error}");
        }
    });
    let s = Shared {
        requests,
        published,
        trace_slots: Arc::new(Semaphore::new(2)),
    };
    let app = Router::new()
        .route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        )
        .route("/api/state", get(snapshot))
        .route("/api/configuration", get(configuration).post(configure))
        .route(
            "/api/configuration/nominal",
            get(|| async { Json(profile::BenchProfile::default()) }),
        )
        .route("/api/trace", get(trace))
        .route("/api/perceptions", get(perceptions))
        .route("/api/command", post(command))
        .route("/api/control", post(control))
        .with_state(s);
    println!("NeuraBeWI Lab: http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_history() {
        let mut s = Session::new();
        s.tick(0);
        assert_eq!(s.cycles, 0);
        s.running = true;
        s.tick(0);
        assert_eq!(s.cycles, BATCH as u64);
        assert!(s.error.is_none());
        assert_eq!(s.latest.unwrap().time_ns, s.cycles * PERIOD_NS);
        s.running = false;
        s.tick(0);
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
        let mut p = Published::new(&s);
        p.update(&mut s, generation);
        let snapshot = serde_json::to_value(state_json(&p, &Cursor::default())).unwrap();
        assert_eq!(snapshot["generation"], 1);
        assert_eq!(snapshot["command"]["torque_mnm"], 0.0);
    }

    #[tokio::test]
    async fn acknowledged_mutations_publish_before_reply() {
        let s = Session::new();
        let published = Arc::new(Mutex::new(Published::new(&s)));
        let store = published.clone();
        let (requests, rx) = mpsc::channel(QUEUE_CAPACITY);
        let thread = std::thread::spawn(move || worker(s, rx, &store));
        let shared = Shared {
            requests,
            published,
            trace_slots: Arc::new(Semaphore::new(2)),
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
        let v: serde_json::Value = serde_json::to_value(state_json(
            &shared.published.lock().unwrap(),
            &Cursor::default(),
        ))
        .unwrap();
        assert_eq!(v["generation"], 1);
        assert_eq!(v["cycles"], 0);
        assert_eq!(v["running"], false);
        drop(shared);
        thread.join().unwrap();
    }

    #[test]
    fn delta_and_generation_recovery() {
        let mut s = Session::new();
        let mut p = Published::new(&s);
        s.running = true;
        for _ in 0..10 {
            s.tick(0);
            p.update(&mut s, 0);
        }
        let cursor = Cursor {
            generation: Some(0),
            after: Some(0),
        };
        let v = state_json(&p, &cursor);
        assert!(!v.replace);
        assert_eq!(v.samples.len(), 1);
        assert_eq!(v.next_after, 200);
        let cursor = Cursor {
            generation: Some(2),
            after: Some(s.cycles),
        };
        assert!(state_json(&p, &cursor).replace);
        let q = TraceQuery {
            level: Level::Detail,
            generation: Some(0),
            after: Some(s.cycles - 1),
            live: false,
        };
        let v = trace_page(
            &p.state,
            &q,
            &p.collector.detail,
            |b| b.cycle,
            |b| b.cycle,
            None,
            1,
        );
        assert!(!v.records.is_empty());
        assert!(v.records.iter().all(|r| r.cycle == s.cycles));
    }

    #[test]
    fn long_cursor_alignment_and_bounded_pages() {
        let s = Session::new();
        let mut p = Published::new(&s);
        for cycle in 1..=40_001 {
            p.collector.record(cycle, &[]);
        }
        let q = TraceQuery {
            level: Level::Long,
            generation: Some(0),
            after: Some(150),
            live: false,
        };
        let v = trace_page(
            &p.state,
            &q,
            &p.collector.long,
            |b| b.first_cycle,
            |b| b.last_cycle,
            p.collector.pending.as_ref(),
            200,
        );
        assert!(v.replace && v.gap && v.more);
        assert_eq!(v.records.len(), 128);
        assert_eq!(v.next_after, 25_600);
        assert!(v.partial.is_none());
        let q = TraceQuery {
            after: Some(v.next_after),
            ..q
        };
        let v = trace_page(
            &p.state,
            &q,
            &p.collector.long,
            |b| b.first_cycle,
            |b| b.last_cycle,
            p.collector.pending.as_ref(),
            200,
        );
        assert!(!v.replace && !v.more);
        assert_eq!(v.next_after, 40_000);
        assert_eq!(v.partial.unwrap().first_cycle, 40_001);
        let q = TraceQuery {
            level: Level::Fast,
            generation: Some(0),
            after: Some(1),
            live: true,
        };
        let v = trace_page(
            &p.state,
            &q,
            &p.collector.fast,
            |b| b.first_cycle,
            |b| b.last_cycle,
            None,
            1,
        );
        assert!(v.replace && v.gap && !v.more);
        assert_eq!(v.records.len(), 128);
    }

    #[test]
    fn supervisor_position_is_compliant_and_bounded() {
        let mut c = Command {
            position_deg: Some(90.0),
            torque_mnm: 25.0,
            ..Command::default()
        };
        assert!(c.valid());
        assert!((c.supervisor_torque(0.0, 0.0) - 0.025).abs() < 1e-12);
        assert!(c.supervisor_torque(std::f64::consts::FRAC_PI_2, 0.0).abs() < 1e-12);
        assert!(c.supervisor_torque(std::f64::consts::PI, 0.0) < 0.0);
        assert!(c.supervisor_torque(std::f64::consts::FRAC_PI_2, 1.0) < 0.0);
        c.torque_mnm = 0.0;
        assert!(c.supervisor_torque(0.0, 0.0).abs() < 1e-12);
        c.torque_mnm = -25.0;
        assert!(!c.valid());
        c.position_deg = None;
        assert!(c.valid());
        assert!((c.supervisor_torque(0.0, 0.0) + 0.025).abs() < 1e-12);
    }

    #[test]
    fn release_torque_preserves_active_phases() {
        let mut s = Session::new();
        let mut generation = 0;
        s.command.a = Phase {
            duty: 42,
            mode: Mode::Fast,
        };
        s.command.b = Phase {
            duty: -23,
            mode: Mode::Slow,
        };
        s.command.torque_mnm = 17.0;
        assert_eq!(
            mutate(
                &mut s,
                &mut generation,
                &Mutation::Control(Action::ReleaseTorque)
            ),
            StatusCode::NO_CONTENT
        );
        assert_eq!(s.command.a.duty, 42);
        assert_eq!(s.command.b.duty, -23);
        assert!(matches!(s.command.a.mode, Mode::Fast));
        assert!(matches!(s.command.b.mode, Mode::Slow));
        assert_eq!(s.command.torque_mnm.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn configuration_transaction_and_reset() {
        let mut s = Session::new();
        let mut generation = 0;
        let mut profile = s.configuration.clone();
        profile.source_voltage_v = 6.0;
        profile.initial_bus_voltage_v = 6.0;
        let apply = Mutation::Configure {
            generation: 0,
            profile: Box::new(profile.clone()),
        };
        s.running = true;
        assert_eq!(
            mutate(&mut s, &mut generation, &apply),
            StatusCode::CONFLICT
        );
        s.running = false;
        assert_eq!(
            mutate(&mut s, &mut generation, &apply),
            StatusCode::NO_CONTENT
        );
        assert_eq!(generation, 1);
        assert_eq!(s.latest.unwrap().bus_v.to_bits(), 6.0_f64.to_bits());
        assert_eq!(
            mutate(&mut s, &mut generation, &apply),
            StatusCode::CONFLICT
        );
        profile.resistance_ohm = -1.0;
        let invalid = Mutation::Configure {
            generation: 1,
            profile: Box::new(profile),
        };
        assert_eq!(
            mutate(&mut s, &mut generation, &invalid),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(generation, 1);
        assert_eq!(s.latest.unwrap().bus_v.to_bits(), 6.0_f64.to_bits());
        assert_eq!(
            mutate(&mut s, &mut generation, &Mutation::Control(Action::Reset)),
            StatusCode::NO_CONTENT
        );
        assert_eq!(generation, 2);
        assert_eq!(s.latest.unwrap().bus_v.to_bits(), 6.0_f64.to_bits());
    }

    #[test]
    fn acquisition_configuration_changes_timebase() {
        let c = profile::BenchProfile {
            period_ns: 100_000,
            adc_bits: 10,
            ..profile::BenchProfile::default()
        };
        let mut s = Session::configured(c.clone()).unwrap();
        s.running = true;
        s.tick(0);
        assert!(s.error.is_none());
        assert_eq!(s.latest.unwrap().time_ns, s.cycles * 100_000);
        let mut p = Published::new(&s);
        p.update(&mut s, 0);
        assert_eq!(state_json(&p, &Cursor::default()).period_ns, 100_000);
        let invalid = profile::BenchProfile {
            shunt_uohm: 0,
            ..c.clone()
        };
        assert!(Session::configured(invalid).is_err());
        let invalid = profile::BenchProfile { period_ns: 1, ..c };
        assert!(Session::configured(invalid).is_err());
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
