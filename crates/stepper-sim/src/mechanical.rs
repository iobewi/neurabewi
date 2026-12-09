use crate::{Load, Parameters, State};

pub(crate) fn advance(p: &Parameters, s: &State, load: Load, torque: f64, phi: f64, h: f64) -> f64 {
    // Four detent equilibria per electrical revolution (candidate harmonic).
    let detent = -p.detent_torque_nm * (4.0 * phi).sin();
    let gravity = -load.gravity_nm * s.angle_rad.sin();
    let net = torque + detent + gravity + load.parent_torque_nm
        - p.viscous_nm_s * s.velocity_rad_s;
    s.velocity_rad_s + h * net / p.inertia_kg_m2
}
