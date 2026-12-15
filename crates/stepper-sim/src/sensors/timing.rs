//! SIM-05 acquisition primitives. Integer time is authoritative.
//! External orchestration supplies held terminal voltages and scalar samples.
//! No privileged motor state, wall-clock time, or controller is used here.

use super::physical::{PhaseSample, PhaseVoltage, RcNode, SensorError};
use crate::monitoring::{PinLimits, PinStats};
use hw_ads1115::{Channel, Config, Conversion, Ticket};
use hw_hr8833::{Drive, Excitation};

/// Virtual nanoseconds on one monotonic time axis.
pub type Time = u64;

/// Acquisition or virtual-time contract error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingError {
    /// Time went backwards, an interval was empty, or arithmetic overflowed.
    Time,
    /// Invalid acquisition configuration.
    Configuration,
    /// A single-shot conversion or unread result is already outstanding.
    Busy,
    /// No outstanding conversion/result.
    Idle,
    /// Result is not ready or the requested publication time is premature.
    Early,
    /// The ticket does not identify the outstanding conversion.
    Ticket,
    /// The conversion must be abandoned and resynchronized.
    ResyncRequired,
    /// A physical input or filter state is unavailable.
    Unavailable,
    /// Explicit analog conversion error.
    Sensor(SensorError),
}

impl From<SensorError> for TimingError {
    fn from(value: SensorError) -> Self {
        Self::Sensor(value)
    }
}

/// Monotonic virtual clock. Callers advance physical components to the same tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    now: Time,
}

impl Clock {
    /// Current virtual time.
    #[must_use]
    pub const fn now(self) -> Time {
        self.now
    }

    /// Advance to a nondecreasing absolute time.
    ///
    /// # Errors
    /// Requested time precedes the current time.
    pub fn advance_to(&mut self, time: Time) -> Result<(), TimingError> {
        if time < self.now {
            return Err(TimingError::Time);
        }
        self.now = time;
        Ok(())
    }
}

/// Immutable metadata for one published observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation<T> {
    /// Per-channel sequence, or hardware conversion ticket sequence.
    pub sequence: u32,
    /// Start of the acquisition aperture/window.
    pub t_start: Time,
    /// End of conversion.
    pub t_ready: Time,
    /// Actual publication time.
    pub t_available: Time,
    /// Quantized measurement or explicit acquisition failure.
    pub value: Result<T, TimingError>,
}

impl<T> Observation<T> {
    pub(crate) fn map_value<U>(
        self,
        f: impl FnOnce(T) -> Result<U, TimingError>,
    ) -> Observation<U> {
        Observation {
            sequence: self.sequence,
            t_start: self.t_start,
            t_ready: self.t_ready,
            t_available: self.t_available,
            value: self.value.and_then(f),
        }
    }

    /// Age since conversion completion, only after publication.
    #[must_use]
    pub fn age(&self, now: Time) -> Option<Time> {
        if now < self.t_available {
            None
        } else {
            now.checked_sub(self.t_ready)
        }
    }

    /// Publication latency, distinct from age and the measurement window.
    #[must_use]
    pub fn publication_latency(&self) -> Time {
        self.t_available.saturating_sub(self.t_ready)
    }
}

/// One held latest observation. Re-reading does not change timestamps or sequence.
#[derive(Clone, Copy, Debug)]
pub struct Latest<T> {
    sample: Option<Observation<T>>,
}

impl<T: Copy> Default for Latest<T> {
    fn default() -> Self {
        Self { sample: None }
    }
}

impl<T: Copy> Latest<T> {
    /// Replace the previous observation, including invalid observations.
    pub fn publish(&mut self, sample: Observation<T>) {
        self.sample = Some(sample);
    }

    /// Return the unchanged observation only after its publication time.
    #[must_use]
    pub fn at(&self, now: Time) -> Option<Observation<T>> {
        self.sample.filter(|sample| sample.age(now).is_some())
    }
}

/// Explicit latency of a point-sampled SAR or other instantaneous channel.
/// Each call represents a distinct acquisition, not an inference tick.
#[derive(Clone, Copy, Debug)]
pub struct PointTiming {
    /// Time from sampling aperture to conversion completion.
    pub conversion_ns: Time,
    /// Minimum additional publication delay.
    pub publication_ns: Time,
}

impl PointTiming {
    /// Schedule an already sampled integer observation without exposing it early.
    ///
    /// # Errors
    /// Timestamp arithmetic overflow.
    pub fn capture<T>(
        self,
        sequence: u32,
        at: Time,
        value: Result<T, TimingError>,
    ) -> Result<Observation<T>, TimingError> {
        let t_ready = at
            .checked_add(self.conversion_ns)
            .ok_or(TimingError::Time)?;
        let t_available = t_ready
            .checked_add(self.publication_ns)
            .ok_or(TimingError::Time)?;
        Ok(Observation {
            sequence,
            t_start: at,
            t_ready,
            t_available,
            value,
        })
    }
}

/// One edge-aligned PWM cycle with integer-nanosecond edge rounding.
/// This scheduler is for acquisition orchestration; legacy plant PWM APIs
/// retain their continuous-time duty fractions.
#[derive(Clone, Copy, Debug)]
pub struct PwmCycle {
    origin: Time,
    period: Time,
    edges: [Time; 4],
}

impl PwmCycle {
    /// Derive four pin edges from the shared hardware duty contract.
    ///
    /// # Errors
    /// Zero period or time overflow.
    pub fn new(
        origin: Time,
        period: Time,
        a: Excitation,
        b: Excitation,
    ) -> Result<Self, TimingError> {
        if period == 0 || origin.checked_add(period).is_none() {
            return Err(TimingError::Time);
        }
        let (a1, a2) = a.duties();
        let (b1, b2) = b.duties();
        let edge = |duty: u16| {
            let ns = (u128::from(period) * u128::from(duty) + 32_767) / 65_535;
            u64::try_from(ns)
                .map(|ns| origin + ns)
                .map_err(|_| TimingError::Time)
        };
        Ok(Self {
            origin,
            period,
            edges: [edge(a1.0)?, edge(a2.0)?, edge(b1.0)?, edge(b2.0)?],
        })
    }

    /// Time of cycle completion.
    #[must_use]
    pub fn end(self) -> Time {
        self.origin + self.period
    }

    /// Logical drive at a tick within this cycle, using right-limit pin states.
    ///
    /// # Errors
    /// Time outside the half-open cycle.
    pub fn drives(self, at: Time) -> Result<[Drive; 2], TimingError> {
        if at < self.origin || at >= self.end() {
            return Err(TimingError::Time);
        }
        Ok([
            crate::bridge::decode(at < self.edges[0], at < self.edges[1]),
            crate::bridge::decode(at < self.edges[2], at < self.edges[3]),
        ])
    }

    /// Next distinct edge or cycle end after the given tick.
    #[must_use]
    pub fn next_edge(self, at: Time) -> Option<Time> {
        if at < self.origin || at >= self.end() {
            return None;
        }
        self.edges
            .into_iter()
            .chain(std::iter::once(self.end()))
            .filter(|edge| *edge > at)
            .min()
    }

    /// Acquire at an explicit offset; reject apertures too close to a switching edge.
    /// The origin/end are conservatively considered edges even if pins do not change.
    ///
    /// # Errors
    /// Invalid offset or insufficient distance from any edge.
    pub fn aperture(self, offset: Time, guard: Time) -> Result<Time, TimingError> {
        if offset >= self.period {
            return Err(TimingError::Configuration);
        }
        let at = self.origin + offset;
        if self
            .edges
            .into_iter()
            .chain([self.origin, self.end()])
            .any(|edge| edge.abs_diff(at) < guard)
        {
            return Err(TimingError::Configuration);
        }
        Ok(at)
    }
}

#[derive(Clone, Copy)]
struct Window {
    ticket: Ticket,
    start: Time,
    ready: Time,
    mean_pins: [f64; 2],
    invalid: Option<TimingError>,
}

#[derive(Clone, Copy)]
enum Slot {
    Idle,
    Converting(Window),
    Ready(Observation<Conversion>, Ticket),
    Desynchronized { until: Time },
}

/// Single-shot ADS1115 acquisition model with four independent RC nodes.
/// The conversion aperture is a rectangular average of the conditioned pins,
/// NOT a calibrated delta-sigma digital-filter transfer function.
#[derive(Clone)]
pub struct AdsTiming {
    now: Time,
    nodes: [RcNode; 4],
    channels: [PhaseVoltage; 2],
    known: [bool; 2],
    autonomous_floating: bool,
    pin_limits: Option<PinLimits>,
    pin_stats: [PinStats; 4],
    next_seq: u32,
    slot: Slot,
}

impl AdsTiming {
    /// Create an idle converter at an explicit virtual time.
    #[must_use]
    pub fn new(now: Time, nodes: [RcNode; 4], channels: [PhaseVoltage; 2]) -> Self {
        Self {
            now,
            nodes,
            channels,
            known: [true; 2],
            autonomous_floating: false,
            pin_limits: None,
            pin_stats: [PinStats::default(); 4],
            next_seq: 0,
            slot: Slot::Idle,
        }
    }

    /// Enable autonomous floating winding measurement using the actual
    /// divider resistances and capacitor states. Both capacitors in each
    /// phase must be nonzero. Existing external-input API is unchanged.
    ///
    /// # Errors
    /// Unknown capacitor history, zero capacitance or non-idle converter.
    pub fn with_floating_dividers(mut self) -> Result<Self, TimingError> {
        if !self.is_idle()
            || !self.known.iter().all(|v| *v)
            || self.nodes.iter().any(|n| n.divider().c_pf == 0)
        {
            return Err(TimingError::Configuration);
        }
        self.autonomous_floating = true;
        Ok(self)
    }

    /// Enable observer-only pin monitoring before advancing the converter.
    /// No conversion validity or analog state is changed by monitoring.
    ///
    /// # Errors
    /// Invalid bounds, nonzero time or non-idle converter.
    pub fn with_pin_monitor(mut self, limits: PinLimits) -> Result<Self, TimingError> {
        if self.now != 0
            || !self.is_idle()
            || !limits.min_v.is_finite()
            || !limits.max_v.is_finite()
            || limits.min_v >= limits.max_v
        {
            return Err(TimingError::Configuration);
        }
        self.pin_limits = Some(limits);
        Ok(self)
    }

    /// Privileged pin statistics, in A+, A-, B+, B- order.
    #[must_use]
    pub fn pin_stats(&self) -> Option<[PinStats; 4]> {
        self.pin_limits.map(|_| self.pin_stats)
    }

    /// Current acquisition time.
    #[must_use]
    pub fn now(&self) -> Time {
        self.now
    }

    /// Start one conversion on a motor phase. No automatic channel alternation.
    ///
    /// # Errors
    /// Unsupported channel, outstanding conversion, resynchronization
    /// required or timestamp/sequence overflow.
    pub fn start(&mut self, channel: Channel, config: Config) -> Result<Ticket, TimingError> {
        phase_index(channel)?;
        match self.slot {
            Slot::Idle => {}
            Slot::Desynchronized { .. } => return Err(TimingError::ResyncRequired),
            _ => return Err(TimingError::Busy),
        }
        let duration = u64::from(config.rate.nominal_conversion_us()) * 1_000;
        let ready = self.now.checked_add(duration).ok_or(TimingError::Time)?;
        let seq = self.next_seq.checked_add(1).ok_or(TimingError::Time)?;
        let ticket = Ticket {
            channel,
            seq,
            pga: config.pga,
        };
        self.next_seq = seq;
        self.slot = Slot::Converting(Window {
            ticket,
            start: self.now,
            ready,
            mean_pins: [0.0; 2],
            invalid: None,
        });
        Ok(ticket)
    }

    /// Whether a new conversion may start without resynchronization.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        matches!(self.slot, Slot::Idle)
    }

    /// Scheduled completion tick while converting; also retained for unread results.
    #[must_use]
    pub fn ready_at(&self) -> Option<Time> {
        match self.slot {
            Slot::Converting(w) => Some(w.ready),
            Slot::Ready(s, _) => Some(s.t_ready),
            _ => None,
        }
    }

    /// Advance all four filters over a held terminal interval, splitting at
    /// conversion completion. Returns the ALERT/RDY ticket once, at its
    /// recorded completion tick (which may precede the requested end).
    ///
    /// # Errors
    /// Non-increasing time, an invalid held voltage or numerical filter failure.
    /// The entire update is transactional.
    pub fn advance_to(
        &mut self,
        end: Time,
        terminal_v: [f64; 4],
    ) -> Result<Option<(Ticket, Time)>, TimingError> {
        self.advance_optional(
            end,
            [
                Some([terminal_v[0], terminal_v[1]]),
                Some([terminal_v[2], terminal_v[3]]),
            ],
        )
    }

    /// Advance with explicitly optional terminal voltages. An unknown phase
    /// makes its filter history unknown until explicitly reinitialized.
    /// The other phase and the conversion clock continue normally.
    ///
    /// # Errors
    /// Same numerical and time errors as [`Self::advance_to`].
    pub fn advance_optional(
        &mut self,
        end: Time,
        terminal_v: [Option<[f64; 2]>; 2],
    ) -> Result<Option<(Ticket, Time)>, TimingError> {
        if end <= self.now {
            return Err(TimingError::Time);
        }
        let mut pending = self.clone();
        let mut alert = None;
        while pending.now < end {
            let stop = match pending.slot {
                Slot::Converting(w) => end.min(w.ready),
                _ => end,
            };
            pending.integrate_pins(terminal_v, [None; 2], seconds(stop - pending.now))?;
            if let Some(event) = pending.finish_interval(stop) {
                alert = Some(event);
            }
        }
        *self = pending;
        Ok(alert)
    }

    // The bench splits integer intervals at ADC completion before passing
    // fixed-path physical segments. Integrate their fractional-nanosecond
    // durations without rounding individual diode events to clock ticks.
    pub(crate) fn advance_segments(
        &mut self,
        end: Time,
        segments: &[crate::bridge::TerminalSegment],
    ) -> Result<Option<(Ticket, Time)>, TimingError> {
        self.advance_segments_observed(end, segments, &mut |_, _, _| {})
    }

    pub(crate) fn advance_segments_observed(
        &mut self,
        end: Time,
        segments: &[crate::bridge::TerminalSegment],
        visit: &mut impl FnMut(&crate::bridge::TerminalSegment, f64, [[Option<f64>; 4]; 2]),
    ) -> Result<Option<(Ticket, Time)>, TimingError> {
        if end <= self.now
            || segments.is_empty()
            || matches!(self.slot, Slot::Converting(w) if w.ready < end)
        {
            return Err(TimingError::Time);
        }
        let mut pending = self.clone();
        let total = seconds(end - self.now);
        let sum: f64 = segments.iter().map(|s| s.duration).sum();
        if !sum.is_finite() || (sum - total).abs() > total * 1e-10 {
            return Err(TimingError::Time);
        }
        for segment in segments {
            // Midpoint hold on each continuous path, never across a jump.
            let pins = std::array::from_fn(|i| {
                segment.start[i]
                    .zip(segment.end[i])
                    .map(|(a, b)| [f64::midpoint(a[0], b[0]), f64::midpoint(a[1], b[1])])
            });
            let floating = if pending.autonomous_floating {
                segment.floating_emf
            } else {
                [None; 2]
            };
            let duration = segment.duration * (total / sum);
            let initial = pending.observed_pins();
            pending.integrate_pins(pins, floating, duration)?;
            visit(segment, duration, [initial, pending.observed_pins()]);
        }
        let alert = pending.finish_interval(end);
        *self = pending;
        Ok(alert)
    }

    fn observed_pins(&self) -> [Option<f64>; 4] {
        std::array::from_fn(|i| self.known[i / 2].then(|| self.nodes[i].output_v()))
    }

    fn integrate_pins(
        &mut self,
        terminal_v: [Option<[f64; 2]>; 2],
        floating_emf: [Option<f64>; 2],
        dt_s: f64,
    ) -> Result<(), TimingError> {
        let nodes = &mut self.nodes;
        let known = &mut self.known;
        let slot = self.slot;
        let initial = nodes.map(RcNode::output_v);
        let mut means = [0.0; 4];
        for (phase, pins) in terminal_v.into_iter().enumerate() {
            if let Some(pins) = pins {
                if !pins.iter().all(|v| v.is_finite()) {
                    return Err(TimingError::Sensor(SensorError::Input));
                }
                if known[phase] {
                    for (i, pin) in pins.into_iter().enumerate() {
                        let index = 2 * phase + i;
                        means[index] = nodes[index].advance_mean(pin, dt_s)?;
                    }
                }
            } else if let Some(emf) = floating_emf[phase] {
                if known[phase] {
                    let first = 2 * phase;
                    let mut pair = [nodes[first], nodes[first + 1]];
                    let mean = super::physical::advance_floating(&mut pair, emf, dt_s)?;
                    nodes[first..first + 2].copy_from_slice(&pair);
                    means[first..first + 2].copy_from_slice(&mean);
                }
            } else {
                known[phase] = false;
            }
        }
        if let Some(limits) = self.pin_limits {
            for i in 0..4 {
                self.pin_stats[i].record(
                    limits,
                    initial[i],
                    nodes[i].output_v(),
                    dt_s,
                    known[i / 2],
                );
            }
        }
        if let Slot::Converting(mut w) = slot {
            let phase = phase_index(w.ticket.channel)?;
            let first = phase * 2;
            let channel = self.channels[phase];
            // Independent RC nodes are monotone on a held interval.
            // Coupled floating nodes use endpoint checks as an approximation.
            if !known[phase] {
                w.invalid = Some(TimingError::Unavailable);
            } else if let Err(e) =
                channel.validate_pins(initial[first], initial[first + 1], w.ticket)
            {
                w.invalid = Some(e.into());
            }
            let weight = dt_s / seconds(w.ready - w.start);
            for i in 0..2 {
                w.mean_pins[i] += means[first + i] * weight;
            }
            // Validate endpoint pin range, but ignore PGA saturation
            // of intermediate values: only the conversion mean is coded.
            if known[phase] {
                if let Err(e) = channel.validate_pins(
                    nodes[first].output_v(),
                    nodes[first + 1].output_v(),
                    w.ticket,
                ) {
                    w.invalid = Some(e.into());
                }
            }
            self.slot = Slot::Converting(w);
        }
        Ok(())
    }

    fn finish_interval(&mut self, stop: Time) -> Option<(Ticket, Time)> {
        self.now = stop;
        match self.slot {
            Slot::Converting(w) if stop == w.ready => {
                let channel = self.channels[usize::from(w.ticket.channel == Channel::Diff23)];
                let value = match w.invalid {
                    Some(e) => Err(e),
                    None => channel
                        .sample_pins_raw(w.mean_pins[0], w.mean_pins[1], w.ticket)
                        .map_err(Into::into),
                };
                self.slot = Slot::Ready(
                    Observation {
                        sequence: w.ticket.seq,
                        t_start: w.start,
                        t_ready: w.ready,
                        t_available: w.ready,
                        value,
                    },
                    w.ticket,
                );
                Some((w.ticket, w.ready))
            }
            _ => None,
        }
    }

    /// Reinitialize one phase's filter history using externally established
    /// capacitor voltages. Only allowed with no outstanding conversion.
    ///
    /// # Errors
    /// Unsupported channel or converter not idle.
    pub fn reset_phase(&mut self, channel: Channel, nodes: [RcNode; 2]) -> Result<(), TimingError> {
        let phase = phase_index(channel)?;
        if !matches!(self.slot, Slot::Idle) {
            return Err(TimingError::Busy);
        }
        if self.autonomous_floating && nodes.iter().any(|node| node.divider().c_pf == 0) {
            return Err(TimingError::Configuration);
        }
        self.nodes[2 * phase..2 * phase + 2].copy_from_slice(&nodes);
        self.known[phase] = true;
        Ok(())
    }

    /// Read and publish the completed conversion at the current virtual time.
    ///
    /// # Errors
    /// Wrong ticket, conversion not ready, no conversion, or resync required.
    pub fn read(&mut self, ticket: Ticket) -> Result<Observation<PhaseSample>, TimingError> {
        let observation = self.read_raw(ticket)?;
        Ok(observation.map_value(|code| Ok(self.reconstruct(code))))
    }

    pub(crate) fn reconstruct(&self, code: Conversion) -> PhaseSample {
        self.channels[usize::from(code.ticket.channel == Channel::Diff23)].reconstruct(code)
    }

    pub(crate) fn read_raw(
        &mut self,
        ticket: Ticket,
    ) -> Result<Observation<Conversion>, TimingError> {
        match self.slot {
            Slot::Ready(mut sample, expected) => {
                if ticket != expected {
                    return Err(TimingError::Ticket);
                }
                sample.t_available = self.now;
                self.slot = Slot::Idle;
                Ok(sample)
            }
            Slot::Converting(w) => {
                if ticket == w.ticket {
                    Err(TimingError::Early)
                } else {
                    Err(TimingError::Ticket)
                }
            }
            Slot::Idle => Err(TimingError::Idle),
            Slot::Desynchronized { .. } => Err(TimingError::ResyncRequired),
        }
    }

    /// Abandon a conversion or unread result after a missed alert/read failure.
    /// Returns the invalidated ticket; the caller must invalidate its channel.
    /// Resynchronization is explicit even after the physical converter is idle.
    ///
    /// # Errors
    /// No outstanding conversion or resync already required.
    pub fn abandon(&mut self) -> Result<Ticket, TimingError> {
        let (ticket, until) = match self.slot {
            Slot::Converting(w) => (w.ticket, w.ready),
            Slot::Ready(s, t) => (t, s.t_ready),
            Slot::Idle => return Err(TimingError::Idle),
            Slot::Desynchronized { .. } => return Err(TimingError::ResyncRequired),
        };
        self.slot = Slot::Desynchronized { until };
        Ok(ticket)
    }

    /// Confirm the physical converter is no longer busy after abandonment.
    ///
    /// # Errors
    /// Converter still busy or no resynchronization pending.
    pub fn resync(&mut self) -> Result<(), TimingError> {
        match self.slot {
            Slot::Desynchronized { until } if self.now >= until => {
                self.slot = Slot::Idle;
                Ok(())
            }
            Slot::Desynchronized { .. } => Err(TimingError::Early),
            _ => Err(TimingError::Configuration),
        }
    }
}

fn phase_index(channel: Channel) -> Result<usize, TimingError> {
    match channel {
        Channel::Diff01 => Ok(0),
        Channel::Diff23 => Ok(1),
        _ => Err(TimingError::Configuration),
    }
}

// Time-to-f64 conversion is local to the physical integration interval;
// absolute timestamps never enter floating-point arithmetic.
#[allow(clippy::cast_precision_loss)]
fn seconds(ns: Time) -> f64 {
    ns as f64 * 1e-9
}
