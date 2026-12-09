//! Averaged bipolar RL phases; ideal stiff DC bus, reciprocal back EMF.

use std::f64::consts::TAU;

pub(crate) fn voltage(command: i16, supply: f64) -> f64 {
    f64::from(command) / 32768.0 * supply
}

/// Phase current derivative from the terminal voltage equation.
pub(crate) fn derivative(
    current: f64,
    voltage: f64,
    emf: f64,
    resistance: f64,
    inductance: f64,
) -> f64 {
    (voltage - resistance * current - emf) / inductance
}

/// Both phase currents, in ampere.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Currents {
    pub(crate) a: f64,
    pub(crate) b: f64,
}

/// Electrical angle `p * theta`, wrapped to `[0, 2π)`.
pub(crate) fn angle(theta: f64, cycles_per_rev: u32) -> f64 {
    (theta.rem_euclid(TAU) * f64::from(cycles_per_rev)).rem_euclid(TAU)
}

/// Electromagnetic torque `Kt (-iA sin phi + iB cos phi)`, N·m.
pub(crate) fn torque(torque_constant: f64, i: Currents, phi: f64) -> f64 {
    let (sin, cos) = phi.sin_cos();
    torque_constant * (-i.a * sin + i.b * cos)
}

/// Back EMF `(eA, eB) = Kt omega (-sin phi, cos phi)`, V. With [`torque`] it
/// satisfies `eA iA + eB iB = torque * omega` by construction.
pub(crate) fn back_emf(torque_constant: f64, omega: f64, phi: f64) -> (f64, f64) {
    let (sin, cos) = phi.sin_cos();
    (
        -torque_constant * omega * sin,
        torque_constant * omega * cos,
    )
}
