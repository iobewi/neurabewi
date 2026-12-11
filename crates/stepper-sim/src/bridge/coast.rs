//! Hybrid ideal diode bridge: fixed conduction paths and floating windings.
//! Event search samples half and full substeps, then bisects the first bracket.
//! Very brief unbracketed grazing excursions are not guaranteed detectable.

use crate::integration::{self, Boundary};
use crate::{Error, IntegratedState, Load, Motor, Parameters, State, electrical};
use hw_hr8833::Drive;

/// Constant forward drop of one body diode; two diodes conduct in coast.
/// The ideal API assumes an absorbing bus; `PoweredMotor` models voltage rise.
#[derive(Clone, Copy, Debug)]
pub struct Diodes {
    /// Forward drop per diode, in volts (non-negative, not calibrated).
    pub forward_drop_v: f64,
}

impl Diodes {
    pub(super) fn clamp(self, supply: f64) -> Result<f64, Error> {
        let clamp = supply + 2.0 * self.forward_drop_v;
        if !self.forward_drop_v.is_finite() || self.forward_drop_v < 0.0 || !clamp.is_finite() {
            return Err(Error::InvalidParameters);
        }
        Ok(clamp)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Path {
    Forward,
    Reverse,
    Brake,
    Positive,
    Negative,
    Open,
}

impl Path {
    pub(super) fn select(mode: Drive, current: f64, emf: f64, clamp: f64) -> Self {
        match mode {
            Drive::Forward => Self::Forward,
            Drive::Reverse => Self::Reverse,
            Drive::Brake => Self::Brake,
            Drive::Coast => Self::at_coast(current, emf, clamp),
        }
    }

    fn at_coast(current: f64, emf: f64, clamp: f64) -> Self {
        if current > 0.0 || (current == 0.0 && emf < -clamp) {
            Self::Positive
        } else if current < 0.0 || (current == 0.0 && emf > clamp) {
            Self::Negative
        } else {
            Self::Open
        }
    }

    fn boundary(self, supply: f64, clamp: f64) -> Boundary {
        match self {
            Self::Forward => Boundary::Fixed(supply),
            Self::Reverse => Boundary::Fixed(-supply),
            Self::Brake => Boundary::Fixed(0.0),
            Self::Positive => Boundary::Fixed(-clamp),
            Self::Negative => Boundary::Fixed(clamp),
            Self::Open => Boundary::Open,
        }
    }

    pub(super) fn crossed(self, current: f64, emf: f64, clamp: f64) -> bool {
        match self {
            Self::Forward | Self::Reverse | Self::Brake => false,
            Self::Positive => current < 0.0,
            Self::Negative => current > 0.0,
            Self::Open => emf.abs() > clamp,
        }
    }

    pub(super) fn after_event(self, emf: f64, clamp: f64) -> Self {
        match self {
            Self::Positive | Self::Negative | Self::Open => Self::at_coast(0.0, emf, clamp),
            Self::Forward | Self::Reverse | Self::Brake => self,
        }
    }
}

fn phase(s: State, index: usize) -> (f64, f64) {
    if index == 0 {
        (s.current_a, s.back_emf_a_v)
    } else {
        (s.current_b, s.back_emf_b_v)
    }
}

struct Segment<'a> {
    p: &'a Parameters,
    load: Load,
    paths: [Path; 2],
    clamp: f64,
}

impl Segment<'_> {
    fn advance(&self, s: IntegratedState, h: f64) -> Result<IntegratedState, Error> {
        integration::advance_boundaries(
            self.p,
            s,
            self.load,
            h,
            self.paths
                .map(|path| path.boundary(self.p.supply_v, self.clamp)),
        )
    }

    fn crossed(&self, s: State, index: usize) -> bool {
        let (current, emf) = phase(s, index);
        self.paths[index].crossed(current, emf, self.clamp)
    }
}

/// Shared event search for rigid and dynamic buses. The first crossed side
/// is found by 40 bisections. Mid/end sampling retains the documented
/// limitation for unbracketed grazing excursions.
pub(super) fn scan_events<S: Copy>(
    remaining: f64,
    advance: impl Fn(f64) -> Result<S, Error>,
    crossed: impl Fn(S, usize) -> bool,
) -> Result<(S, [f64; 2]), Error> {
    let half = remaining * 0.5;
    let middle = advance(half)?;
    let end = advance(remaining)?;
    let mut events = [f64::INFINITY; 2];
    for (i, event) in events.iter_mut().enumerate() {
        let (mut lo, mut hi) = if crossed(middle, i) {
            (0.0, half)
        } else if crossed(end, i) {
            (half, remaining)
        } else {
            continue;
        };
        for _ in 0..40 {
            let mid = lo + (hi - lo) * 0.5;
            if crossed(advance(mid)?, i) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        *event = hi;
    }
    Ok((end, events))
}

fn refresh(p: &Parameters, s: &mut State, paths: [Path; 2], clamp: f64) {
    let phi = electrical::angle(s.angle_rad, p.electrical_cycles_per_rev);
    s.torque_nm = electrical::torque(
        p.torque_constant,
        electrical::Currents {
            a: s.current_a,
            b: s.current_b,
        },
        phi,
    );
    s.voltage_a = paths[0]
        .boundary(p.supply_v, clamp)
        .voltage(s.current_a, s.back_emf_a_v);
    s.voltage_b = paths[1]
        .boundary(p.supply_v, clamp)
        .voltage(s.current_b, s.back_emf_b_v);
}

fn substep(
    p: &Parameters,
    mut s: IntegratedState,
    load: Load,
    modes: [Drive; 2],
    clamp: f64,
    h: f64,
) -> Result<IntegratedState, Error> {
    let mut paths = std::array::from_fn(|i| {
        let (current, emf) = phase(s.local, i);
        Path::select(modes[i], current, emf, clamp)
    });
    let mut remaining = h;
    // Bounded work and fail-closed if repeated switching prevents progress.
    for _ in 0..16 {
        let segment = Segment {
            p,
            load,
            paths,
            clamp,
        };
        let (end, events) = scan_events(
            remaining,
            |dt| segment.advance(s, dt),
            |state, i| segment.crossed(state.local, i),
        )?;
        let first = events[0].min(events[1]);
        if !first.is_finite() {
            return Ok(end);
        }
        let mut at = segment.advance(s, first)?;
        // Project only at a bracketed diode event, never at a command edge.
        // For simultaneous events use the same time bracket resolution.
        for (i, event) in events.iter().enumerate() {
            if *event - first <= remaining * 1e-12 {
                if i == 0 {
                    at.local.current_a = 0.0;
                } else {
                    at.local.current_b = 0.0;
                }
                paths[i] = paths[i].after_event(phase(at.local, i).1, clamp);
            }
        }
        refresh(p, &mut at.local, paths, clamp);
        s = at;
        remaining -= first;
        if remaining <= 0.0 {
            return Ok(s);
        }
    }
    Err(Error::NumericalFailure)
}

pub(super) fn step(
    motor: &mut Motor,
    modes: [Drive; 2],
    load: Load,
    dt_s: f64,
    clamp: f64,
) -> Result<(), Error> {
    if !dt_s.is_finite()
        || dt_s <= 0.0
        || !load.parent_torque_nm.is_finite()
        || !load.gravity_nm.is_finite()
        || load.gravity_nm < 0.0
    {
        return Err(Error::InvalidStep);
    }
    let count = (dt_s / motor.params.max_substep_s).ceil();
    if !count.is_finite() || count > 100_000.0 {
        return Err(Error::InvalidStep);
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = (count as u32).max(1);
    let h = dt_s / f64::from(count);
    let mut pending = motor.state;
    for _ in 0..count {
        pending = substep(&motor.params, pending, load, modes, clamp, h)?;
    }
    let end_time = motor.state.local.time_s + dt_s;
    if !end_time.is_finite() || end_time <= motor.state.local.time_s {
        return Err(Error::NumericalFailure);
    }
    pending.local.time_s = end_time;
    motor.state = pending;
    Ok(())
}
