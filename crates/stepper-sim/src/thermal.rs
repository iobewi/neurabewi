use crate::Parameters;

pub(crate) fn resistance(p: &Parameters, t: f64) -> f64 {
    p.resistance_ohm * (1.0 + p.copper_temp_coefficient * (t - p.ambient_c))
}

pub(crate) fn derivative(p: &Parameters, t: f64, heat_w: f64) -> f64 {
    (heat_w - (t - p.ambient_c) / p.thermal_resistance_k_w) / p.thermal_capacity_j_k
}
