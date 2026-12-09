//! Averaged bipolar RL phases; ideal stiff DC bus, reciprocal back EMF.

pub(crate) fn voltage(command: i16, supply: f64) -> f64 {
    f64::from(command) / 32768.0 * supply
}

/// Exact RL update for constant resistance, terminal voltage and EMF over h.
pub(crate) fn advance(i: f64, v: f64, emf: f64, r: f64, l: f64, h: f64) -> f64 {
    let fraction = -(-h * r / l).exp_m1();
    i + fraction * ((v - emf) / r - i)
}
