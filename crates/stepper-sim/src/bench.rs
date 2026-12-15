//! SIM-06: deterministic bench orchestration, not a controller.
//! Only the independent bench owns ground truth. Child and parent receive
//! separate integer observation snapshots.

use crate::bridge::{BrakeRail, PoweredMotor, PoweredState};
use crate::sensors::physical::{
    BusChannel, BusSample, CurrentChannel, CurrentSample, PhaseSample, RawSarSample, RcNode,
    TemperatureChannel, TemperatureSample, parent_raw_angle,
};
use crate::sensors::timing::{
    AdsTiming, Clock, Latest, Observation, PointTiming, PwmCycle, Time, TimingError,
};
use crate::{Error, Load};
use hw_ads1115::{Channel, Config, Conversion, Ticket};
use hw_as5600::{AngleTracker, Sample};
use hw_hr8833::Excitation;
use std::ops::RangeInclusive;

/// Bench-level errors; sensor faults are published as observations instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchError {
    /// Invalid schedule or overlapping point acquisitions.
    Configuration,
    /// Plant integration error.
    Plant(Error),
    /// Virtual time or acquisition protocol error.
    Timing(TimingError),
}

impl From<Error> for BenchError {
    fn from(value: Error) -> Self {
        Self::Plant(value)
    }
}

impl From<TimingError> for BenchError {
    fn from(value: TimingError) -> Self {
        Self::Timing(value)
    }
}

/// One point channel's periodic aperture and age limit.
#[derive(Clone, Copy, Debug)]
pub struct Schedule {
    /// Aperture offset within the PWM cycle.
    pub offset_ns: Time,
    /// Acquire every N cycles, starting with cycle zero.
    pub every_cycles: u32,
    /// Conversion and publication delays.
    pub timing: PointTiming,
    /// Maximum age after ready, inclusive.
    pub max_age_ns: Time,
}

impl Schedule {
    fn valid(self, period: Time) -> bool {
        self.every_cycles != 0
            && self.offset_ns < period
            && self
                .timing
                .conversion_ns
                .checked_add(self.timing.publication_ns)
                .is_some_and(|delay| delay <= period - self.offset_ns)
    }

    fn due(self, cycle: u64) -> bool {
        cycle % u64::from(self.every_cycles) == 0
    }

    fn end_conversion(self) -> Time {
        self.offset_ns + self.timing.conversion_ns
    }
}

/// Explicit sensor configuration and acquisition schedule.
#[derive(Clone, Copy, Debug)]
pub struct BenchConfig<'a> {
    /// PWM cycle duration.
    pub period_ns: Time,
    /// Largest held-input interval for analog terminal approximation.
    pub max_hold_ns: Time,
    /// Current aperture distance from any PWM edge.
    pub current_guard_ns: Time,
    /// Current channels A and B.
    pub current: [CurrentChannel; 2],
    /// Current acquisition schedules A and B.
    pub current_schedule: [Schedule; 2],
    /// Dynamic bus sensor.
    pub bus: BusChannel,
    /// Bus acquisition schedule.
    pub bus_schedule: Schedule,
    /// Surface thermistor channel.
    pub temperature: TemperatureChannel<'a>,
    /// Surface temperature acquisition schedule.
    pub temperature_schedule: Schedule,
    /// Parent encoder acquisition schedule.
    pub parent_schedule: Schedule,
    /// Maximum plausible encoder delta per acquired sample.
    pub parent_max_delta: u16,
    /// ADS conversion configuration shared by the two phases.
    pub ads: Config,
    /// Delay from physical ALERT/RDY to completed I2C read.
    pub ads_read_ns: Time,
    /// Maximum age of the ADS phase readings.
    pub ads_max_age_ns: Time,
    /// Explicit brake common-mode assumption.
    pub brake_rail: BrakeRail,
}

/// Experimental physical inputs which are not determined by the lumped plant.
/// No defaults fabricate a temperature or a floating potential.
#[derive(Clone, Copy, Debug, Default)]
pub struct Environment {
    /// Floating common-mode voltages for A/B, if established by the experiment.
    pub floating_common_v: [Option<f64>; 2],
    /// Explicit surface temperature override. Otherwise use the optional
    /// coupled carcass model; without either, the observation is unavailable.
    pub surface_c: Option<f64>,
}

/// Electrical excitation from the child, with no position target.
#[derive(Clone, Copy, Debug)]
pub struct ChildCommand {
    /// Logical excitation of phase A.
    pub a: Excitation,
    /// Logical excitation of phase B.
    pub b: Excitation,
}

/// Availability and validity of a published sample at the snapshot time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// No observation has been published.
    Missing,
    /// Acquisition failed, clipped or was out of its calibrated table.
    Invalid,
    /// Valid acquisition, but older than the configured maximum age.
    Stale,
    /// Valid and within the age bound.
    Fresh,
}

/// Integer observation and its quality; stale/invalid values remain inspectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading<T> {
    /// Latest published observation, not a future pending sample.
    pub observation: Option<Observation<T>>,
    /// Quality evaluated at the snapshot time.
    pub quality: Quality,
}

/// Child-facing snapshot containing only raw SAR observations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildFrame {
    /// Snapshot virtual time.
    pub now: Time,
    /// Shared resolution of the four SAR channels.
    pub adc_bits: u8,
    /// INA240 current observations A/B.
    pub current: [Reading<RawSarSample>; 2],
    /// Actual bus observation.
    pub bus: Reading<RawSarSample>,
    /// Surface thermistor observation.
    pub temperature: Reading<RawSarSample>,
}

/// Physical sensor reconstructions for laboratory diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiagnosticFrame {
    /// Snapshot virtual time.
    pub now: Time,
    /// Current observations A/B.
    pub current: [Reading<CurrentSample>; 2],
    /// Phase voltage observations A/B from the ADS1115.
    pub voltage: [Reading<PhaseSample>; 2],
    /// Actual bus observation.
    pub bus: Reading<BusSample>,
    /// Surface temperature observation.
    pub temperature: Reading<TemperatureSample>,
}

impl<T> Reading<T> {
    fn map_value<U>(self, f: impl FnOnce(T) -> Result<U, TimingError>) -> Reading<U> {
        Reading {
            observation: self.observation.map(|observation| observation.map_value(f)),
            quality: self.quality,
        }
    }
}

/// Parent-facing encoder data only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentFrame {
    /// Snapshot virtual time.
    pub now: Time,
    /// Tracked angular observation in encoder codes.
    pub angle: Reading<Sample>,
}

fn reading<T: Copy>(
    latest: &Latest<T>,
    now: Time,
    max_age: Time,
    valid: impl FnOnce(T) -> bool,
) -> Reading<T> {
    let observation = latest.at(now);
    let quality = match observation {
        None => Quality::Missing,
        Some(s) => match s.value {
            Ok(value) if valid(value) => {
                if s.age(now).is_some_and(|age| age <= max_age) {
                    Quality::Fresh
                } else {
                    Quality::Stale
                }
            }
            _ => Quality::Invalid,
        },
    };
    Reading {
        observation,
        quality,
    }
}

#[derive(Clone, Copy)]
struct Point<T> {
    sequence: u32,
    latest: Latest<T>,
    pending: Option<Observation<T>>,
}

impl<T: Copy> Default for Point<T> {
    fn default() -> Self {
        Self {
            sequence: 0,
            latest: Latest::default(),
            pending: None,
        }
    }
}

impl<T: Copy> Point<T> {
    fn capture(
        &mut self,
        schedule: Schedule,
        now: Time,
        value: Result<T, TimingError>,
    ) -> Result<(), TimingError> {
        if self.pending.is_some() {
            return Err(TimingError::Busy);
        }
        let seq = self.sequence.checked_add(1).ok_or(TimingError::Time)?;
        self.pending = Some(schedule.timing.capture(seq, now, value)?);
        self.sequence = seq;
        Ok(())
    }

    fn publish(&mut self, now: Time) {
        if let Some(sample) = self.pending.filter(|s| s.t_available == now) {
            self.latest.publish(sample);
            self.pending = None;
        }
    }

    fn available(&self) -> Option<Time> {
        self.pending.map(|s| s.t_available)
    }
}

#[derive(Clone, Copy)]
struct AdsJob {
    ticket: Ticket,
    start: Time,
    ready: Time,
    read_at: Time,
}

/// Independent bench diagnostics, never included in the child or parent frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Diagnostics {
    /// Total physical late alerts discarded after abandonment.
    pub discarded_alerts: u64,
    /// Last discarded physical completion ticket and timestamp.
    pub last_discarded: Option<(Ticket, Time)>,
}

/// Observer-only endpoint values for one accepted, fixed-path physical segment.
/// No trial integration states or sensor data are synthesized.
#[derive(Clone, Copy, Debug)]
pub struct ElectricalSegment {
    /// Integer origin of the enclosing held interval.
    pub origin_ns: Time,
    /// Integer end of the enclosing held interval.
    pub interval_end_ns: Time,
    /// Offset in seconds from origin, including fractional-nanosecond events.
    pub offset_s: f64,
    /// Duration in seconds, on the same normalized clock as acquisition.
    pub duration_s: f64,
    /// Logical bridge commands A/B, not the diode conduction path.
    pub drives: [hw_hr8833::Drive; 2],
    /// Phase currents, [start/end][A/B], amperes.
    pub current_a: [[f64; 2]; 2],
    /// Differential winding voltages, [phase][start/end], volts.
    pub voltage_v: [[f64; 2]; 2],
    /// Common bus voltage at start/end, volts.
    pub bus_v: [f64; 2],
    /// Conditioned ADS pin voltages, [start/end][A+, A-, B+, B-].
    /// Unknown histories remain None; not a fabricated zero.
    pub ads_pins_v: [[Option<f64>; 4]; 2],
}

/// Owns the coupled plant, acquisition channels, and one virtual timeline.
/// Each PWM cycle is transactional. Only complete cycles are committed.
#[derive(Clone)]
pub struct Bench<'a> {
    motor: PoweredMotor,
    ads: AdsTiming,
    config: BenchConfig<'a>,
    clock: Clock,
    cycles: u64,
    current: [Point<RawSarSample>; 2],
    bus: Point<RawSarSample>,
    temperature: Point<RawSarSample>,
    temperature_valid_codes: Option<RangeInclusive<u16>>,
    parent_enabled: bool,
    parent: Point<Sample>,
    tracker: AngleTracker,
    voltage: [Latest<Conversion>; 2],
    pending_reset: [Option<[RcNode; 2]>; 2],
    ads_job: Option<AdsJob>,
    next_channel: Channel,
    abandoned: Option<(Ticket, Time)>,
    blocked: bool,
    diagnostics: Diagnostics,
}

impl<'a> Bench<'a> {
    /// Construct a bench from a fresh plant and initialized idle converter.
    /// All four SAR apertures share one converter and must not overlap,
    /// even if configured at different cycle cadences. Publication must fit
    /// inside the cycle; ADS conversions can span arbitrarily many cycles.
    ///
    /// # Errors
    /// Invalid schedule or nonzero initial component times.
    pub fn new(
        motor: PoweredMotor,
        ads: AdsTiming,
        config: BenchConfig<'a>,
    ) -> Result<Self, BenchError> {
        if config.period_ns == 0
            || config.max_hold_ns == 0
            || config.period_ns.div_ceil(config.max_hold_ns) > 100_000
            || motor.observe().motor.time_s.to_bits() != 0.0_f64.to_bits()
            || ads.now() != 0
            || !ads.is_idle()
        {
            return Err(BenchError::Configuration);
        }
        let mut sar = [
            config.current_schedule[0],
            config.current_schedule[1],
            config.bus_schedule,
            config.temperature_schedule,
        ];
        if !sar
            .iter()
            .chain([&config.parent_schedule])
            .all(|s| s.valid(config.period_ns))
        {
            return Err(BenchError::Configuration);
        }
        sar.sort_unstable_by_key(|s| s.offset_ns);
        if sar
            .windows(2)
            .any(|s| s[0].offset_ns == s[1].offset_ns || s[0].end_conversion() > s[1].offset_ns)
        {
            return Err(BenchError::Configuration);
        }
        let sar_adcs = [
            config.current[0].adc,
            config.current[1].adc,
            config.bus.adc,
            config.temperature.adc,
        ];
        if sar_adcs
            .iter()
            .any(|adc| adc.bits != sar_adcs[0].bits || adc.max_code().is_err())
        {
            return Err(BenchError::Configuration);
        }
        Ok(Self {
            motor,
            ads,
            config,
            clock: Clock::default(),
            cycles: 0,
            current: [Point::default(); 2],
            bus: Point::default(),
            temperature: Point::default(),
            temperature_valid_codes: config.temperature.valid_codes(),
            parent_enabled: true,
            parent: Point::default(),
            tracker: AngleTracker::new(config.parent_max_delta),
            voltage: [Latest::default(); 2],
            pending_reset: [None; 2],
            ads_job: None,
            next_channel: Channel::Diff01,
            abandoned: None,
            blocked: false,
            diagnostics: Diagnostics::default(),
        })
    }

    /// Disable parent acquisition, including its aperture and publication events.
    /// Existing parent data are discarded. The default bench remains unchanged.
    #[must_use]
    pub fn without_parent(mut self) -> Self {
        self.parent_enabled = false;
        self.parent = Point::default();
        self
    }

    /// Change the two current apertures at a committed PWM boundary.
    /// All four SAR schedules must remain valid and non-overlapping.
    /// Existing observations retain their original timestamps.
    ///
    /// # Errors
    /// Invalid or overlapping acquisition schedules; nothing is changed.
    pub fn set_current_offsets(&mut self, offsets: [Time; 2]) -> Result<(), BenchError> {
        let mut current = self.config.current_schedule;
        for (schedule, offset) in current.iter_mut().zip(offsets) {
            schedule.offset_ns = offset;
        }
        let mut sar = [
            current[0],
            current[1],
            self.config.bus_schedule,
            self.config.temperature_schedule,
        ];
        if !sar.iter().all(|s| s.valid(self.config.period_ns)) {
            return Err(BenchError::Configuration);
        }
        sar.sort_unstable_by_key(|s| s.offset_ns);
        if sar
            .windows(2)
            .any(|s| s[0].offset_ns == s[1].offset_ns || s[0].end_conversion() > s[1].offset_ns)
        {
            return Err(BenchError::Configuration);
        }
        self.config.current_schedule = current;
        Ok(())
    }

    /// Privileged observer only. Do not pass the bench itself to a controller.
    #[must_use]
    pub fn observe(&self) -> PoweredState {
        self.motor.observe()
    }

    /// Privileged mechanical angle in radians, in [-π, π).
    #[must_use]
    pub fn rotor_angle_rad(&self) -> f64 {
        self.motor.rotor_angle_rad()
    }

    /// Observer-only analog pin statistics, if enabled at construction.
    #[must_use]
    pub fn pin_stats(&self) -> Option<[crate::monitoring::PinStats; 4]> {
        self.ads.pin_stats()
    }

    /// Independent acquisition diagnostics.
    #[must_use]
    pub fn diagnostics(&self) -> Diagnostics {
        self.diagnostics
    }

    /// Current committed virtual time.
    #[must_use]
    pub fn now(&self) -> Time {
        self.clock.now()
    }

    /// Child-facing snapshot without privileged physical quantities.
    #[must_use]
    pub fn child_frame(&self) -> ChildFrame {
        let now = self.clock.now();
        ChildFrame {
            now,
            adc_bits: self.config.current[0].adc.bits,
            current: std::array::from_fn(|i| {
                reading(
                    &self.current[i].latest,
                    now,
                    self.config.current_schedule[i].max_age_ns,
                    |s| !s.saturated,
                )
            }),
            bus: reading(
                &self.bus.latest,
                now,
                self.config.bus_schedule.max_age_ns,
                |s| !s.saturated,
            ),
            temperature: reading(
                &self.temperature.latest,
                now,
                self.config.temperature_schedule.max_age_ns,
                |s| {
                    !s.saturated
                        && self
                            .temperature_valid_codes
                            .as_ref()
                            .is_some_and(|codes| codes.contains(&s.raw))
                },
            ),
        }
    }

    /// Raw ADS1115 observations reserved for laboratory instrumentation.
    #[must_use]
    pub fn phase_voltage_frame(&self) -> [Reading<Conversion>; 2] {
        std::array::from_fn(|i| {
            reading(
                &self.voltage[i],
                self.now(),
                self.config.ads_max_age_ns,
                |s| !s.saturated(),
            )
        })
    }

    /// Reconstruct physical values on demand for the Lab and diagnostics.
    #[must_use]
    pub fn diagnostic_frame(&self) -> DiagnosticFrame {
        let child = self.child_frame();
        DiagnosticFrame {
            now: child.now,
            current: std::array::from_fn(|i| {
                child.current[i]
                    .map_value(|s| self.config.current[i].reconstruct(s).map_err(Into::into))
            }),
            voltage: self
                .phase_voltage_frame()
                .map(|r| r.map_value(|s| Ok(self.ads.reconstruct(s)))),
            bus: child
                .bus
                .map_value(|s| self.config.bus.reconstruct(s).map_err(Into::into)),
            temperature: child
                .temperature
                .map_value(|s| Ok(self.config.temperature.reconstruct(s))),
        }
    }

    /// Parent-facing angle snapshot, with no electrical observations.
    #[must_use]
    pub fn parent_frame(&self) -> ParentFrame {
        let now = self.clock.now();
        ParentFrame {
            now,
            angle: reading(
                &self.parent.latest,
                now,
                self.config.parent_schedule.max_age_ns,
                |s| s.plausible && s.position.is_some(),
            ),
        }
    }

    /// Abandon an outstanding ADS conversion/read at the current cycle boundary.
    /// Its old observation becomes invalid now. A physical completion still
    /// occurs if the converter was busy, and cannot be assigned to a new ticket.
    /// For this invalid fault record, `t_ready` denotes fault detection, not a
    /// successful physical conversion completion.
    ///
    /// # Errors
    /// No outstanding conversion or protocol inconsistency.
    pub fn abandon_ads(&mut self) -> Result<Ticket, BenchError> {
        let job = self.ads_job.ok_or(TimingError::Idle)?;
        let ticket = self.ads.abandon()?;
        let now = self.clock.now();
        self.ads_job = None;
        self.blocked = true;
        self.abandoned = (now < job.ready).then_some((ticket, job.ready));
        self.voltage[channel_index(ticket.channel)].publish(Observation {
            sequence: ticket.seq,
            t_start: job.start,
            t_ready: now,
            t_available: now,
            value: Err(TimingError::ResyncRequired),
        });
        Ok(ticket)
    }

    /// Explicit recovery at a cycle boundary, after physical completion.
    ///
    /// # Errors
    /// Converter still busy or no resynchronization pending.
    pub fn resync_ads(&mut self) -> Result<(), BenchError> {
        self.ads.resync()?;
        self.blocked = false;
        Ok(())
    }

    /// Request explicit filter reinitialization at the next idle instant.
    /// The caller supplies capacitor conditions applicable at that instant;
    /// no silent reset. An outstanding request for the same phase is rejected.
    ///
    /// # Errors
    /// Unsupported channel or an already queued reset for that phase.
    pub fn reset_voltage_filters(
        &mut self,
        channel: Channel,
        nodes: [RcNode; 2],
    ) -> Result<(), BenchError> {
        if !matches!(channel, Channel::Diff01 | Channel::Diff23) {
            return Err(TimingError::Configuration.into());
        }
        let i = channel_index(channel);
        if self.pending_reset[i].is_some() {
            return Err(TimingError::Busy.into());
        }
        if self.ads.is_idle() {
            self.ads.reset_phase(channel, nodes)?;
        } else {
            self.pending_reset[i] = Some(nodes);
        }
        Ok(())
    }

    /// Advance one complete PWM cycle. Child command and external mechanical
    /// load remain separate inputs; no controller is executed inside the bench.
    ///
    /// # Errors
    /// Invalid time, environment, schedule or plant step. No state is committed.
    pub fn run_cycle(
        &mut self,
        command: ChildCommand,
        load: Load,
        environment: Environment,
    ) -> Result<(), BenchError> {
        let mut pending = self.clone();
        pending.run(command, load, environment, None)?;
        *self = pending;
        Ok(())
    }

    /// Execute a cycle and return its accepted electrical segments.
    /// No observation escapes a failed cycle. Segment endpoints are not
    /// a guarantee of continuous-time extrema between integration points.
    ///
    /// # Errors
    /// Same transactional errors as [`Self::run_cycle`].
    pub fn run_cycle_observed(
        &mut self,
        command: ChildCommand,
        load: Load,
        environment: Environment,
    ) -> Result<Vec<ElectricalSegment>, BenchError> {
        let mut pending = self.clone();
        let mut trace = Vec::new();
        pending.run(command, load, environment, Some(&mut trace))?;
        *self = pending;
        Ok(trace)
    }

    fn start_ads(&mut self) -> Result<(), BenchError> {
        if !self.blocked && self.ads_job.is_none() {
            for (i, channel) in [Channel::Diff01, Channel::Diff23].into_iter().enumerate() {
                if let Some(nodes) = self.pending_reset[i].take() {
                    self.ads.reset_phase(channel, nodes)?;
                }
            }
            let start = self.clock.now();
            let ticket = self.ads.start(self.next_channel, self.config.ads)?;
            let ready = self.ads.ready_at().ok_or(TimingError::Idle)?;
            let read_at = ready
                .checked_add(self.config.ads_read_ns)
                .ok_or(TimingError::Time)?;
            self.ads_job = Some(AdsJob {
                ticket,
                start,
                ready,
                read_at,
            });
            self.next_channel = if ticket.channel == Channel::Diff01 {
                Channel::Diff23
            } else {
                Channel::Diff01
            };
        }
        Ok(())
    }

    fn run(
        &mut self,
        command: ChildCommand,
        load: Load,
        environment: Environment,
        mut trace: Option<&mut Vec<ElectricalSegment>>,
    ) -> Result<(), BenchError> {
        let origin = self.clock.now();
        let cycle = PwmCycle::new(origin, self.config.period_ns, command.a, command.b)?;
        let schedules = [
            self.config.current_schedule[0],
            self.config.current_schedule[1],
            self.config.bus_schedule,
            self.config.temperature_schedule,
            self.config.parent_schedule,
        ];
        let mut apertures = schedules.map(|s| s.due(self.cycles).then_some(origin + s.offset_ns));
        if !self.parent_enabled {
            apertures[4] = None;
        }
        self.start_ads()?;
        loop {
            let now = self.clock.now();
            self.publish(now)?;
            if now == cycle.end() {
                break;
            }
            self.capture(now, cycle, apertures, environment)?;
            self.publish(now)?;
            self.start_ads()?;
            let next = self.next_tick(cycle, apertures)?;
            self.advance_physics(cycle, next, load, environment, trace.as_deref_mut())?;
        }
        self.cycles = self.cycles.checked_add(1).ok_or(TimingError::Time)?;
        Ok(())
    }

    fn next_tick(&self, cycle: PwmCycle, apertures: [Option<Time>; 5]) -> Result<Time, BenchError> {
        let now = self.clock.now();
        let hold = now.saturating_add(self.config.max_hold_ns);
        let mut next = cycle.next_edge(now).ok_or(TimingError::Time)?.min(hold);
        let publications = [
            self.current[0].available(),
            self.current[1].available(),
            self.bus.available(),
            self.temperature.available(),
            self.parent.available(),
        ];
        for tick in apertures.into_iter().chain(publications).flatten() {
            if tick > now {
                next = next.min(tick);
            }
        }
        if let Some(job) = self.ads_job {
            for tick in [job.ready, job.read_at] {
                if tick > now {
                    next = next.min(tick);
                }
            }
        }
        if let Some((_, tick)) = self.abandoned {
            if tick > now {
                next = next.min(tick);
            }
        }
        Ok(next)
    }

    fn advance_physics(
        &mut self,
        cycle: PwmCycle,
        next: Time,
        load: Load,
        environment: Environment,
        trace: Option<&mut Vec<ElectricalSegment>>,
    ) -> Result<(), BenchError> {
        let now = self.clock.now();
        let modes = cycle.drives(now)?;
        #[allow(clippy::cast_precision_loss)]
        let dt = (next - now) as f64 * 1e-9;
        let segments = self.motor.step_observed(
            modes,
            load,
            dt,
            self.config.brake_rail,
            environment.floating_common_v,
        )?;
        let alert = if let Some(trace) = trace {
            let mut offset_s = 0.0;
            self.ads.advance_segments_observed(
                next,
                &segments,
                &mut |segment, duration_s, pins| {
                    trace.push(ElectricalSegment {
                        origin_ns: now,
                        interval_end_ns: next,
                        offset_s,
                        duration_s,
                        drives: modes,
                        current_a: segment.current,
                        voltage_v: segment.voltage,
                        bus_v: segment.bus,
                        ads_pins_v: pins,
                    });
                    offset_s += duration_s;
                },
            )?
        } else {
            self.ads.advance_segments(next, &segments)?
        };
        if let Some((ticket, time)) = alert {
            if !self
                .ads_job
                .is_some_and(|job| job.ticket == ticket && job.ready == time)
            {
                return Err(TimingError::Ticket.into());
            }
        }
        self.clock.advance_to(next)?;
        if let Some((ticket, time)) = self.abandoned.filter(|(_, time)| *time == next) {
            self.diagnostics.discarded_alerts = self
                .diagnostics
                .discarded_alerts
                .checked_add(1)
                .ok_or(TimingError::Time)?;
            self.diagnostics.last_discarded = Some((ticket, time));
            self.abandoned = None;
        }
        Ok(())
    }

    fn publish(&mut self, now: Time) -> Result<(), BenchError> {
        for channel in &mut self.current {
            channel.publish(now);
        }
        self.bus.publish(now);
        self.temperature.publish(now);
        if self.parent_enabled {
            self.parent.publish(now);
        }
        if let Some(job) = self.ads_job.filter(|job| job.read_at == now) {
            let sample = self.ads.read_raw(job.ticket)?;
            self.voltage[channel_index(job.ticket.channel)].publish(sample);
            self.ads_job = None;
        }
        Ok(())
    }

    fn capture(
        &mut self,
        now: Time,
        cycle: PwmCycle,
        apertures: [Option<Time>; 5],
        environment: Environment,
    ) -> Result<(), BenchError> {
        let truth = self.motor.observe();
        let currents = [truth.motor.current_a, truth.motor.current_b];
        for i in 0..2 {
            if apertures[i] == Some(now) {
                let schedule = self.config.current_schedule[i];
                let value = cycle
                    .aperture(schedule.offset_ns, self.config.current_guard_ns)
                    .and_then(|_| {
                        self.config.current[i]
                            .sample_raw(currents[i])
                            .map_err(Into::into)
                    });
                self.current[i].capture(schedule, now, value)?;
            }
        }
        if apertures[2] == Some(now) {
            self.bus.capture(
                self.config.bus_schedule,
                now,
                self.config
                    .bus
                    .sample_raw(truth.bus_voltage_v)
                    .map_err(Into::into),
            )?;
        }
        if apertures[3] == Some(now) {
            let value = environment
                .surface_c
                .or(truth.case_temperature_c)
                .ok_or(TimingError::Unavailable)
                .and_then(|t| self.config.temperature.sample_raw(t).map_err(Into::into));
            self.temperature
                .capture(self.config.temperature_schedule, now, value)?;
        }
        if apertures[4] == Some(now) {
            let value = parent_raw_angle(self.motor.rotor_angle_rad())
                .map(|raw| self.tracker.update(raw))
                .map_err(Into::into);
            self.parent
                .capture(self.config.parent_schedule, now, value)?;
        }
        Ok(())
    }
}

fn channel_index(channel: Channel) -> usize {
    usize::from(channel == Channel::Diff23)
}
