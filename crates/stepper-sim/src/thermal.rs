use crate::Parameters;

pub(crate) fn resistance(p: &Parameters, t: f64) -> f64 {
    p.resistance_ohm * (1.0 + p.copper_temp_coefficient * (t - p.ambient_c))
}

pub(crate) fn advance(p: &Parameters, t: f64, heat_w: f64, h: f64) -> f64 {
    let fraction = -(-h / (p.thermal_capacity_j_k * p.thermal_resistance_k_w)).exp_m1();
    t + fraction * (p.ambient_c + heat_w * p.thermal_resistance_k_w - t)
}
