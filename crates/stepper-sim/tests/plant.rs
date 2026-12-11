//! Behavioural tests of the plant: equilibria, step contract and perception.

use std::f64::consts::PI;
use stepper_sim::sensors::SensorScale;
use stepper_sim::{Drive, Error, Load, Motor, Parameters};

fn motor(angle: f64) -> Motor {
    Motor::new(Parameters::experimental(), angle).unwrap()
}

#[test]
fn stationary_unpowered_equilibrium() {
    let mut m = motor(0.0);
    m.step(Drive::default(), Load::default(), 0.1).unwrap();
    let s = m.observe();
    assert_eq!(s.current_a, 0.0);
    assert_eq!(s.current_b, 0.0);
    assert_eq!(s.angle_rad, 0.0);
    assert_eq!(s.temperature_c, 25.0);
}

#[test]
fn phase_a_rl_response_at_equilibrium() {
    let mut p = Parameters::experimental();
    p.copper_temp_coefficient = 0.0;
    let mut m = Motor::new(p, 0.0).unwrap();
    let dt = p.inductance_h / p.resistance_ohm;
    m.step(Drive { a: 16384, b: 0 }, Load::default(), dt)
        .unwrap();
    let expected = 0.5 * p.supply_v / p.resistance_ohm * (1.0 - (-1.0_f64).exp());
    assert!((m.observe().current_a - expected).abs() < 1e-10);
    assert_eq!(m.observe().current_b, 0.0);
}

#[test]
fn phase_b_produces_rotation() {
    let mut m = motor(0.0);
    m.step(Drive { a: 0, b: 16384 }, Load::default(), 0.002)
        .unwrap();
    assert!(m.observe().angle_rad > 0.0);
}

#[test]
fn gravity_and_parent_torque_are_external() {
    let mut p = Parameters::experimental();
    p.detent_torque_nm = 0.0;
    let mut m = Motor::new(p, PI / 2.0).unwrap();
    m.step(
        Drive::default(),
        Load {
            gravity_nm: 0.01,
            parent_torque_nm: 0.0,
        },
        0.001,
    )
    .unwrap();
    assert!(m.observe().velocity_rad_s < 0.0);
    let mut m = Motor::new(p, 0.0).unwrap();
    m.step(
        Drive::default(),
        Load {
            gravity_nm: 0.0,
            parent_torque_nm: 0.01,
        },
        0.001,
    )
    .unwrap();
    assert!(m.observe().velocity_rad_s > 0.0);
    assert_ne!(m.observe().current_b, 0.0);
}

#[test]
fn copper_heating_and_cooling() {
    let mut m = motor(0.0);
    for _ in 0..20 {
        m.step(Drive { a: 32767, b: 0 }, Load::default(), 0.05)
            .unwrap();
    }
    let warm = m.observe().temperature_c;
    assert!(warm > 25.0);
    for _ in 0..20 {
        m.step(Drive::default(), Load::default(), 0.05).unwrap();
    }
    assert!(m.observe().temperature_c < warm);
}

#[test]
fn quantized_child_perception() {
    let mut m = motor(0.0);
    let scale = SensorScale::new(2.0, 5.0, 100.0).unwrap();
    m.step(Drive { a: -16384, b: 0 }, Load::default(), 0.001)
        .unwrap();
    let sample = m.perceive(&scale);
    assert!(sample.current_a < 0);
    assert_eq!(sample.voltage_b, 0);
    assert_eq!(sample.temperature, 8192);
    assert!(sample.supply > 0);
}

#[test]
fn invalid_inputs_leave_state_intact() {
    let mut p = Parameters::experimental();
    p.inductance_h = 0.0;
    assert!(matches!(Motor::new(p, 0.0), Err(Error::InvalidParameters)));
    let mut m = motor(0.0);
    assert_eq!(
        m.step(Drive::default(), Load::default(), f64::NAN),
        Err(Error::InvalidStep)
    );
    assert_eq!(m.observe().time_s, 0.0);
}

#[test]
fn deterministic_replay() {
    let mut a = motor(0.001);
    let mut b = motor(0.001);
    for i in 0..200 {
        let drive = Drive {
            a: 10000,
            b: if i % 2 == 0 { 9000 } else { -9000 },
        };
        a.step(drive, Load::default(), 0.001).unwrap();
        b.step(drive, Load::default(), 0.001).unwrap();
    }
    assert_eq!(
        a.observe().angle_rad.to_bits(),
        b.observe().angle_rad.to_bits()
    );
    assert_eq!(
        a.observe().current_b.to_bits(),
        b.observe().current_b.to_bits()
    );
}
