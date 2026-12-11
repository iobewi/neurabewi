use crate::{Load, Parameters};

/// Rotor angular acceleration, rad/s², for the given electromagnetic torque.
pub(crate) fn acceleration(
    p: &Parameters,
    angle: f64,
    velocity: f64,
    load: Load,
    torque: f64,
    phi: f64,
) -> f64 {
    // Four detent equilibria per electrical revolution (candidate harmonic).
    let detent = -p.detent_torque_nm * (4.0 * phi).sin();
    let gravity = -load.gravity_nm * angle.sin();
    let net = torque + detent + gravity + load.parent_torque_nm - p.viscous_nm_s * velocity;
    net / p.inertia_kg_m2
}
