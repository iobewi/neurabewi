//! SIM-02a: ideal switched HR8833 driven/shorted modes.
//! Coast needs a hybrid diode/open-circuit model and is explicitly rejected.
//! Uses the shared driver duty contract, not the legacy signed Q15 adapter.

use crate::{Error, Load, Motor};
use hw_hr8833::{Drive, Excitation};

/// Decode the actual two input levels using the HR8833 truth table.
#[must_use]
pub const fn decode(in1: bool, in2: bool) -> Drive {
    match (in1, in2) {
        (false, false) => Drive::Coast,
        (true, false) => Drive::Forward,
        (false, true) => Drive::Reverse,
        (true, true) => Drive::Brake,
    }
}

fn voltage(mode: Drive, supply: f64) -> Result<f64, Error> {
    match mode {
        Drive::Forward => Ok(supply),
        Drive::Reverse => Ok(-supply),
        Drive::Brake => Ok(0.0),
        Drive::Coast => Err(Error::UnsupportedBridgeMode),
    }
}

/// Advance two ideal logical bridges in constant driven or brake states.
///
/// # Errors
/// Coast is unsupported in SIM-02a. Other errors follow the motor step
/// contract. On failure neither phase nor time is advanced.
pub fn step_static(
    motor: &mut Motor,
    a: Drive,
    b: Drive,
    load: Load,
    dt_s: f64,
) -> Result<(), Error> {
    let supply = motor.params.supply_v;
    motor.step_voltages(voltage(a, supply)?, voltage(b, supply)?, load, dt_s)
}

/// Simulate one synchronized, edge-aligned PWM period, starting at its origin.
/// Each input is high for its own duty fraction from the period origin.
/// Slow decay therefore brakes first, then drives. Duty endpoints are exact.
/// The final observation is the left limit at the end of the period.
///
/// # Errors
/// Rejects invalid period, any nonzero coast interval, or any motor step error.
/// All intervals are committed together; a failure leaves the motor unchanged.
/// At most five intervals are integrated per period.
pub fn step_period(
    motor: &mut Motor,
    a: Excitation,
    b: Excitation,
    load: Load,
    period_s: f64,
) -> Result<(), Error> {
    if !period_s.is_finite() || period_s <= 0.0 {
        return Err(Error::InvalidStep);
    }
    let (a1, a2) = a.duties();
    let (b1, b2) = b.duties();
    let mut edges = [0, a1.0, a2.0, b1.0, b2.0, u16::MAX];
    edges.sort_unstable();
    let mut pending = Motor {
        params: motor.params,
        state: motor.state,
    };
    for edge in edges.windows(2) {
        let start = edge[0];
        let end = edge[1];
        if start == end {
            continue;
        }
        let ma = decode(start < a1.0, start < a2.0);
        let mb = decode(start < b1.0, start < b2.0);
        let dt = period_s * (f64::from(end - start) / f64::from(u16::MAX));
        step_static(&mut pending, ma, mb, load, dt)?;
    }
    let end_time = motor.state.time_s + period_s;
    if !end_time.is_finite() || end_time <= motor.state.time_s {
        return Err(Error::NumericalFailure);
    }
    pending.state.time_s = end_time;
    motor.state = pending.state;
    Ok(())
}
