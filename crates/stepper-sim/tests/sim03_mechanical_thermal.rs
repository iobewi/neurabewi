//! SIM-03: independent mechanical and winding thermal references.
use hw_hr8833::Drive;
use stepper_sim::bridge::{self, Diodes};
use stepper_sim::{Load, Motor, Parameters};

const DIODES: Diodes = Diodes {
    forward_drop_v: 0.5,
};

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

fn mechanical_parameters() -> Parameters {
    let mut p = Parameters::experimental();
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 0.0;
    p
}

fn coast(m: &mut Motor, load: Load, dt: f64) {
    bridge::step_static_with_diodes(m, Drive::Coast, Drive::Coast, load, dt, DIODES).unwrap();
    let s = m.observe();
    assert_eq!(s.current_a.to_bits(), 0.0_f64.to_bits());
    assert_eq!(s.current_b.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn parent_torque_and_added_inertia_match_constant_acceleration() {
    // Point mass on a massless arm, with gravity disabled for this test.
    let mass = 0.02;
    let radius: f64 = 0.05;
    let added = mass * radius.powi(2);
    for extra in [0.0, added, 2.0 * added] {
        for torque in [-0.001, 0.001] {
            let mut p = mechanical_parameters();
            p.inertia_kg_m2 += extra;
            let mut m = Motor::new(p, 0.02).unwrap();
            let load = Load {
                parent_torque_nm: torque,
                gravity_nm: 0.0,
            };
            for sample in 1..=10 {
                coast(&mut m, load, 0.001);
                let t = f64::from(sample) * 0.001;
                let acceleration = torque / p.inertia_kg_m2;
                near(m.observe().velocity_rad_s, acceleration * t, 1e-10);
                near(
                    m.observe().angle_rad,
                    0.02 + 0.5 * acceleration * t * t,
                    1e-12,
                );
            }
            let before = m.observe();
            coast(&mut m, Load::default(), 0.01);
            near(m.observe().velocity_rad_s, before.velocity_rad_s, 1e-12);
            near(
                m.observe().angle_rad,
                before.angle_rad + before.velocity_rad_s * 0.01,
                1e-12,
            );
        }
    }
}

// Complete elliptic integral K(k), evaluated independently by the
// arithmetic-geometric mean identity. No plant force evaluation is reused.
fn quarter_period(amplitude: f64, frequency: f64) -> f64 {
    let mut a = 1.0;
    let mut b = (amplitude * 0.5).cos();
    for _ in 0..12 {
        let next_a = f64::midpoint(a, b);
        b = (a * b).sqrt();
        a = next_a;
    }
    std::f64::consts::FRAC_PI_2 / (a * frequency)
}

#[test]
fn gravity_pendulum_matches_nonlinear_period_and_energy() {
    let mass = 0.02;
    let radius: f64 = 0.05;
    let gravity = mass * 9.81 * radius;
    let mut p = mechanical_parameters();
    p.inertia_kg_m2 += mass * radius.powi(2);
    let load = Load {
        parent_torque_nm: 0.0,
        gravity_nm: gravity,
    };
    for amplitude in [-0.2, 0.2, 0.8] {
        let quarter = quarter_period(amplitude, (gravity / p.inertia_kg_m2).sqrt());
        let initial_energy = gravity * (1.0 - amplitude.cos());
        let bottom_speed = (2.0 * initial_energy / p.inertia_kg_m2).sqrt();
        let mut m = Motor::new(p, amplitude).unwrap();
        for quarter_index in 1..=4 {
            for _ in 0..50 {
                coast(&mut m, load, quarter / 50.0);
                let s = m.observe();
                let energy = 0.5 * p.inertia_kg_m2 * s.velocity_rad_s.powi(2)
                    + gravity * (1.0 - s.angle_rad.cos());
                near(energy, initial_energy, 1e-10);
            }
            let s = m.observe();
            let (angle, velocity) = match quarter_index {
                1 => (0.0, -amplitude.signum() * bottom_speed),
                2 => (-amplitude, 0.0),
                3 => (0.0, amplitude.signum() * bottom_speed),
                _ => (amplitude, 0.0),
            };
            near(s.angle_rad, angle, 1e-8);
            near(s.velocity_rad_s, velocity, 1e-7);
        }
    }
}

#[test]
fn detent_harmonic_has_correct_period_and_potential() {
    let mut p = mechanical_parameters();
    p.detent_torque_nm = 0.01;
    let harmonic = 4.0 * f64::from(p.electrical_cycles_per_rev);
    let amplitude: f64 = 0.8;
    let quarter = quarter_period(
        amplitude,
        (harmonic * p.detent_torque_nm / p.inertia_kg_m2).sqrt(),
    );
    let initial_energy = p.detent_torque_nm / harmonic * (1.0 - amplitude.cos());
    let bottom_speed = (2.0 * initial_energy / p.inertia_kg_m2).sqrt();
    // Two adjacent stable wells; the second is one full mechanical step away.
    for center in [0.0, std::f64::consts::TAU / harmonic] {
        let mut m = Motor::new(p, center + amplitude / harmonic).unwrap();
        for index in 1..=4 {
            for _ in 0..50 {
                coast(&mut m, Load::default(), quarter / 50.0);
                let s = m.observe();
                let energy = 0.5 * p.inertia_kg_m2 * s.velocity_rad_s.powi(2)
                    + p.detent_torque_nm / harmonic * (1.0 - (harmonic * s.angle_rad).cos());
                near(energy, initial_energy, 1e-12);
            }
            let s = m.observe();
            let (offset, velocity) = match index {
                1 => (0.0, -bottom_speed),
                2 => (-amplitude / harmonic, 0.0),
                3 => (0.0, bottom_speed),
                _ => (amplitude / harmonic, 0.0),
            };
            near(s.angle_rad, center + offset, 1e-9);
            near(s.velocity_rad_s, velocity, 1e-7);
        }
    }
}

#[test]
fn passive_and_active_equilibria_are_distinct() {
    let mut p = mechanical_parameters();
    p.electrical_cycles_per_rev = 1;
    let gravity = 0.01;
    let load = Load {
        parent_torque_nm: 0.0,
        gravity_nm: gravity,
    };
    let mut passive = Motor::new(p, 0.0).unwrap();
    coast(&mut passive, load, 0.01);
    near(passive.observe().angle_rad, 0.0, 1e-15);
    // At zero angle phase A produces zero torque even with current.
    let mut active = Motor::new(p, 0.0).unwrap();
    bridge::step_static_with_diodes(
        &mut active,
        Drive::Forward,
        Drive::Coast,
        load,
        0.01,
        DIODES,
    )
    .unwrap();
    near(active.observe().angle_rad, 0.0, 1e-12);
    assert!(active.observe().current_a > 1.0);
    assert!(active.observe().temperature_c > passive.observe().temperature_c);
    // A transverse parent perturbation produces motion in both cases.
    let perturbation = Load {
        parent_torque_nm: 0.001,
        ..load
    };
    // Sample at 10 ms: a substantial fraction of the energized system's
    // natural period, rather than the almost purely inertial first millisecond.
    coast(&mut passive, perturbation, 0.01);
    bridge::step_static_with_diodes(
        &mut active,
        Drive::Forward,
        Drive::Coast,
        perturbation,
        0.01,
        DIODES,
    )
    .unwrap();
    let passive_angle = passive.observe().angle_rad;
    let active_angle = active.observe().angle_rad;
    // Small-angle independent references: J*theta'' + k*theta = torque.
    // The passive case has gravity stiffness only. The energized case adds
    // Kt*p*I, with I approximately constant at this small displacement.
    let response = |stiffness: f64| {
        perturbation.parent_torque_nm / stiffness
            * (1.0 - (0.01 * (stiffness / p.inertia_kg_m2).sqrt()).cos())
    };
    let active_stiffness = gravity
        + p.torque_constant
            * f64::from(p.electrical_cycles_per_rev)
            * (p.supply_v / p.resistance_ohm);
    near(passive_angle, response(gravity), 1e-6);
    near(active_angle, response(active_stiffness), 1e-5);
    assert!(active_angle > 0.0);
    assert!(active_angle < 0.7 * passive_angle);
}

#[test]
fn open_circuit_cooling_matches_exponential() {
    let mut p = mechanical_parameters();
    p.thermal_capacity_j_k = 0.1;
    p.thermal_resistance_k_w = 2.0;
    let mut m = Motor::new(p, 0.0).unwrap();
    bridge::step_static_with_diodes(
        &mut m,
        Drive::Forward,
        Drive::Coast,
        Load::default(),
        0.05,
        DIODES,
    )
    .unwrap();
    // Allow the inductive current to extinguish before measuring cooling.
    bridge::step_static_with_diodes(
        &mut m,
        Drive::Coast,
        Drive::Coast,
        Load::default(),
        0.005,
        DIODES,
    )
    .unwrap();
    let initial = m.observe().temperature_c - p.ambient_c;
    assert!(initial > 0.1);
    let tau = p.thermal_capacity_j_k * p.thermal_resistance_k_w;
    for sample in 1..=10 {
        coast(&mut m, Load::default(), tau / 10.0);
        let expected = p.ambient_c + initial * (-f64::from(sample) / 10.0).exp();
        near(m.observe().temperature_c, expected, 1e-9);
    }
}

#[test]
fn copper_temperature_feedback_matches_dc_equilibrium() {
    // Accelerated thermal fixture, not a measured motor thermal constant.
    let mut p = mechanical_parameters();
    p.thermal_capacity_j_k = 0.02;
    p.thermal_resistance_k_w = 1.0;
    let mut m = Motor::new(p, 0.0).unwrap();
    let cold_current = p.supply_v / p.resistance_ohm;
    for _ in 0..40 {
        bridge::step_static_with_diodes(
            &mut m,
            Drive::Forward,
            Drive::Coast,
            Load::default(),
            0.01,
            DIODES,
        )
        .unwrap();
    }
    // DC: deltaT * (1 + alpha*deltaT) = Rth * V^2 / R0.
    let alpha = p.copper_temp_coefficient;
    let q = p.thermal_resistance_k_w * p.supply_v.powi(2) / p.resistance_ohm;
    let rise = 2.0 * q / (1.0 + (1.0 + 4.0 * alpha * q).sqrt());
    let current = cold_current / (1.0 + alpha * rise);
    let s = m.observe();
    near(s.temperature_c, p.ambient_c + rise, 1e-6);
    near(s.current_a, current, 1e-7);
    assert!(s.current_a < cold_current);
    assert!(s.temperature_c > p.ambient_c + 1.0);
}
