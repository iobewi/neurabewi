//! Averaged bipolar RL phases; ideal stiff DC bus, reciprocal back EMF.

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
