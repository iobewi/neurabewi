//! Contract tests between the plant and the shared hardware crates.

use hw_hr8833::{Decay, Direction, Duty, Excitation};
use hw_stepper::{PhaseWinding, StepperMotor, Winding};
use stepper_sim::hardware::{self, Environment};
use stepper_sim::{Error, Load, Motor};

fn spec() -> StepperMotor {
    StepperMotor {
        winding: Winding::Bipolar,
        phases: 2,
        steps_per_rev: 200,
        phase: PhaseWinding {
            resistance_mohm: 2733,
            inductance_uh: 3000,
            rated_current_ma: 1500,
        },
        rated_voltage_mv: Some(4100),
        holding_torque_mnm: None,
        detent_torque_mnm: Some(10),
        rotor_inertia_g_cm2: Some(50),
        frame: None,
    }
}
fn env() -> Environment {
    Environment {
        supply_v: 4.1,
        extra_inertia_kg_m2: 0.0,
        torque_constant: 0.18,
        viscous_nm_s: 0.0001,
        ambient_c: 25.0,
        thermal_capacity_j_k: 25.0,
        thermal_resistance_k_w: 8.0,
        copper_temp_coefficient: 0.00393,
        max_substep_s: 0.00001,
    }
}
#[test]
fn shared_motor_spec() {
    let p = hardware::parameters(&spec(), &env()).unwrap();
    assert_eq!(p.electrical_cycles_per_rev, 50);
    assert!((p.inertia_kg_m2 - 5e-6).abs() < 1e-12);
    assert!((p.resistance_ohm - 2.733).abs() < 1e-12);
    let mut invalid = spec();
    invalid.rotor_inertia_g_cm2 = None;
    assert!(matches!(
        hardware::parameters(&invalid, &env()),
        Err(Error::InvalidParameters)
    ));
}
#[test]
fn bridge_modes_are_not_conflated() {
    let forward = Excitation::Pwm {
        direction: Direction::Forward,
        decay: Decay::Slow,
        duty: Duty::FULL,
    };
    let reverse = Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Slow,
        duty: Duty::FULL,
    };
    assert_eq!(hardware::averaged_slow_decay(forward), Some(32767));
    assert_eq!(hardware::averaged_slow_decay(reverse), Some(-32768));
    assert_eq!(hardware::averaged_slow_decay(Excitation::Brake), Some(0));
    assert_eq!(hardware::averaged_slow_decay(Excitation::Coast), None);
    let mut m = Motor::new(hardware::parameters(&spec(), &env()).unwrap(), 0.0).unwrap();
    assert_eq!(
        hardware::step_slow_decay(&mut m, Excitation::Coast, forward, Load::default(), 0.001),
        Err(Error::UnsupportedBridgeMode)
    );
    assert_eq!(m.observe().time_s, 0.0);
}
#[test]
fn parent_encoder_resolution() {
    let m = Motor::new(
        hardware::parameters(&spec(), &env()).unwrap(),
        std::f64::consts::PI,
    )
    .unwrap();
    assert_eq!(hardware::parent_raw_angle(&m), 2048);
}
