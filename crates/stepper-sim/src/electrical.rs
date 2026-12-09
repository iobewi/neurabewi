//! Averaged bipolar RL phases; ideal stiff DC bus, reciprocal back EMF.

use std::f64::consts::TAU;

pub(crate) fn voltage(command: i16, supply: f64) -> f64 {
    f64::from(command) / 32768.0 * supply
}

/// Exact RL update for constant resistance, terminal voltage and EMF over h.
pub(crate) fn advance(
    current: f64,
    voltage: f64,
    emf: f64,
    resistance: f64,
    inductance: f64,
    h: f64,
) -> f64 {
    let fraction = -(-h * resistance / inductance).exp_m1();
    current + fraction * ((voltage - emf) / resistance - current)
}

/// Both phase currents of the two-phase machine, in ampere.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Currents {
    pub(crate) a: f64,
    pub(crate) b: f64,
}

/// Conditions held constant over one substep.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Substep {
    pub(crate) voltage_a: f64,
    pub(crate) voltage_b: f64,
    pub(crate) resistance: f64,
    pub(crate) inductance: f64,
    pub(crate) torque_constant: f64,
    /// Mechanical speed, rad/s.
    pub(crate) omega: f64,
    /// Electrical speed `p * omega`, rad/s.
    pub(crate) omega_e: f64,
    /// Electrical angle at the start of the substep, rad.
    pub(crate) phi: f64,
    /// Substep duration, s.
    pub(crate) h: f64,
}

/// Exact phase currents after `h` with the back EMF integrated along the
/// rotor trajectory `phi(t) = phi + omega_e * t`.
///
/// With `I = iA + j iB`, `V = vA + j vB` and the back EMF
/// `E(t) = Kt * omega * j * exp(j phi(t))` (that is `eA = -Kt omega sin phi`,
/// `eB = Kt omega cos phi`), the phase equation `L dI/dt = V - R I - E(t)` is
/// linear with constant coefficients. Its solution is the RL response to `V`
/// minus the convolution of `E` with the RL kernel:
///
/// `(Kt omega / L) * j * exp(j phi) * (exp(j y) - exp(-x)) / (R/L + j omega_e)`
///
/// with `x = h R / L` (`decay`) and `y = omega_e h` (`turn`). The numerator is evaluated as
/// `-expm1(-x) - 2 sin²(y/2) + j sin y`, which stays accurate for very short
/// substeps. `R/L > 0` keeps the denominator away from zero at any speed, of
/// either sign. At `omega = 0` the EMF term is exactly zero and the result is
/// bit-for-bit the plain RL update.
pub(crate) fn advance_rotating(start: Currents, s: &Substep) -> Currents {
    let a_rl = advance(start.a, s.voltage_a, 0.0, s.resistance, s.inductance, s.h);
    let b_rl = advance(start.b, s.voltage_b, 0.0, s.resistance, s.inductance, s.h);
    let rate = s.resistance / s.inductance;
    let decay = s.h * rate;
    let turn = s.omega_e * s.h;
    let half_sin = (0.5 * turn).sin();
    let num_re = -(-decay).exp_m1() - 2.0 * half_sin * half_sin;
    let num_im = turn.sin();
    let den = rate * rate + s.omega_e * s.omega_e;
    let c_re = (num_re * rate + num_im * s.omega_e) / den;
    let c_im = (num_im * rate - num_re * s.omega_e) / den;
    let (sin, cos) = s.phi.sin_cos();
    let g_re = -sin * c_re - cos * c_im;
    let g_im = -sin * c_im + cos * c_re;
    let gain = s.torque_constant * s.omega / s.inductance;
    Currents {
        a: a_rl - gain * g_re,
        b: b_rl - gain * g_im,
    }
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
