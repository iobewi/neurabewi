//! Regression tests for the independent SIM-01 audit (R3).
use stepper_sim::{Drive, Error, Load, Motor, Parameters};

#[test]
fn rejects_audit_viscous_instability() {
    let mut p = Parameters::experimental();
    p.torque_constant = 1e-12;
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 3.0;
    assert!(matches!(Motor::new(p, 0.0), Err(Error::InvalidParameters)));
}

#[test]
fn viscous_response_matches_closed_form_and_converges() {
    let mut errors = Vec::new();
    for h in [10e-6, 5e-6, 2.5e-6] {
        let mut p = Parameters::experimental();
        p.max_substep_s = h;
        p.torque_constant = 1e-12;
        p.detent_torque_nm = 0.0;
        p.viscous_nm_s = 0.002;
        let mut m = Motor::new(p, 0.0).unwrap();
        let torque = 0.01;
        let t = 0.005;
        m.step(
            Drive::default(),
            Load {
                parent_torque_nm: torque,
                gravity_nm: 0.0,
            },
            t,
        )
        .unwrap();
        let expected =
            torque / p.viscous_nm_s * (1.0 - (-p.viscous_nm_s * t / p.inertia_kg_m2).exp());
        let error = (m.observe().velocity_rad_s - expected).abs();
        assert!(error < 1e-6);
        errors.push(error);
        let mut previous = m.observe().velocity_rad_s;
        for _ in 0..100 {
            m.step(Drive::default(), Load::default(), 10e-6).unwrap();
            let velocity = m.observe().velocity_rad_s;
            assert!(velocity > 0.0 && velocity < previous);
            previous = velocity;
        }
    }
    assert!(
        errors[1] < errors[0] / 8.0 && errors[2] < errors[1] / 8.0,
        "{errors:?}"
    );
}

#[test]
fn excessive_gravity_rejects_transactionally() {
    let mut m = Motor::new(Parameters::experimental(), 0.1).unwrap();
    let before = m.observe();
    assert_eq!(
        m.step(
            Drive::default(),
            Load {
                gravity_nm: 1e6,
                parent_torque_nm: 0.0
            },
            10e-6
        ),
        Err(Error::UnstableStep)
    );
    assert_eq!(m.observe().time_s.to_bits(), before.time_s.to_bits());
    assert_eq!(m.observe().angle_rad.to_bits(), before.angle_rad.to_bits());
    assert_eq!(m.observe().current_a.to_bits(), before.current_a.to_bits());
}

fn thermal_reference(p: Parameters, t: f64) -> f64 {
    // Exact convolution of the squared RL step response with the cooling kernel.
    // These fixture rates are distinct, so the denominators are nonzero.
    let rate = p.resistance_ohm / p.inductance_h;
    let cool = 1.0 / (p.thermal_capacity_j_k * p.thermal_resistance_k_w);
    let convolution = |a: f64| ((-a * t).exp() - (-cool * t).exp()) / (cool - a);
    let power = (0.5 * p.supply_v).powi(2) / p.resistance_ohm;
    p.ambient_c
        + power / p.thermal_capacity_j_k
            * (convolution(0.0) - 2.0 * convolution(rate) + convolution(2.0 * rate))
}

#[test]
fn thermal_transient_matches_analytic_convolution() {
    let mut errors = Vec::new();
    for h in [10e-6, 5e-6, 2.5e-6] {
        let mut p = Parameters::experimental();
        p.max_substep_s = h;
        p.copper_temp_coefficient = 0.0;
        p.thermal_capacity_j_k = 0.1;
        p.thermal_resistance_k_w = 2.0;
        let mut m = Motor::new(p, 0.0).unwrap();
        m.step(Drive { a: 16384, b: 0 }, Load::default(), 0.005)
            .unwrap();
        let error = (m.observe().temperature_c - thermal_reference(p, 0.005)).abs();
        assert!(error < 1e-8);
        errors.push(error);
    }
    assert!(errors[1] < errors[0] || errors[0] < 1e-11, "{errors:?}");
}

#[test]
fn reject_unresolvable_initial_angle() {
    assert!(matches!(
        Motor::new(Parameters::experimental(), 1e16),
        Err(Error::InvalidInitialAngle)
    ));
}

#[test]
fn passive_full_plant_energy_balance() {
    let mut p = Parameters::experimental();
    p.thermal_capacity_j_k = 0.1;
    p.thermal_resistance_k_w = 2.0;
    let gravity = 0.01;
    let load = Load {
        gravity_nm: gravity,
        parent_torque_nm: 0.0,
    };
    let mut m = Motor::new(p, 0.01).unwrap();
    m.step(Drive { a: 8192, b: 16384 }, load, 0.005).unwrap();
    let energy = |s: stepper_sim::State| {
        let phi = f64::from(p.electrical_cycles_per_rev) * s.angle_rad;
        0.5 * p.inductance_h * (s.current_a.powi(2) + s.current_b.powi(2))
            + 0.5 * p.inertia_kg_m2 * s.velocity_rad_s.powi(2)
            + gravity * (1.0 - s.angle_rad.cos())
            + p.detent_torque_nm / (4.0 * f64::from(p.electrical_cycles_per_rev))
                * (1.0 - (4.0 * phi).cos())
            + p.thermal_capacity_j_k * (s.temperature_c - p.ambient_c)
    };
    let losses = |s: stepper_sim::State| {
        p.viscous_nm_s * s.velocity_rad_s.powi(2)
            + (s.temperature_c - p.ambient_c) / p.thermal_resistance_k_w
    };
    let initial = energy(m.observe());
    let mut dissipated = 0.0;
    let h = 10e-6;
    for _ in 0..2000 {
        let before = m.observe();
        m.step(Drive::default(), load, h).unwrap();
        let after = m.observe();
        dissipated += h * 0.5 * (losses(before) + losses(after));
        assert!(energy(after) <= energy(before) + 1e-10);
    }
    let residual = (energy(m.observe()) + dissipated - initial).abs();
    assert!(residual <= initial * 0.001 + 1e-10, "{residual:e}");
}

#[test]
fn same_grid_partition_is_reproducible() {
    let p = Parameters::experimental();
    let mut a = Motor::new(p, 0.0).unwrap();
    let mut b = Motor::new(p, 0.0).unwrap();
    let drive = Drive { a: 0, b: 16384 };
    a.step(drive, Load::default(), 100e-6).unwrap();
    for _ in 0..10 {
        b.step(drive, Load::default(), 10e-6).unwrap();
    }
    assert!((a.observe().current_b - b.observe().current_b).abs() < 1e-12);
    assert!((a.observe().velocity_rad_s - b.observe().velocity_rad_s).abs() < 1e-12);
}

#[test]
fn rejects_audit_coupling_product_overflow() {
    let mut p = Parameters::experimental();
    p.inertia_kg_m2 = 1e155;
    p.inductance_h = 1e155;
    p.torque_constant = 1e160;
    p.resistance_ohm = 1.0;
    p.electrical_cycles_per_rev = 1;
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 0.0;
    p.max_substep_s = 100e-6;
    assert!(matches!(Motor::new(p, 0.0), Err(Error::InvalidParameters)));
}

#[test]
fn rejects_unrepresentable_static_products() {
    for (a, b) in [(1e155, 1e155), (1e-160, 1e-160)] {
        let mut p = Parameters::experimental();
        p.thermal_capacity_j_k = a;
        p.thermal_resistance_k_w = b;
        assert!(matches!(Motor::new(p, 0.0), Err(Error::InvalidParameters)));
        let mut p = Parameters::experimental();
        p.inertia_kg_m2 = a;
        p.inductance_h = b;
        p.resistance_ohm = b;
        assert!(matches!(Motor::new(p, 0.0), Err(Error::InvalidParameters)));
    }
}

#[test]
fn lost_angular_increment_rejects_transactionally() {
    let mut p = Parameters::experimental();
    p.max_substep_s = 1e-6;
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 0.0;
    p.torque_constant = 1e-12;
    let mut m = Motor::new(p, 99_999_999.0).unwrap();
    let before = m.observe();
    let load = Load {
        parent_torque_nm: 0.005,
        gravity_nm: 0.0,
    };
    assert_eq!(
        m.step(Drive::default(), load, 1e-6),
        Err(Error::NumericalFailure)
    );
    assert_eq!(m.observe().time_s.to_bits(), before.time_s.to_bits());
    assert_eq!(m.observe().angle_rad.to_bits(), before.angle_rad.to_bits());
    assert_eq!(
        m.observe().velocity_rad_s.to_bits(),
        before.velocity_rad_s.to_bits()
    );
}
