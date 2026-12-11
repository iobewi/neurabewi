//! Continuous rotation through the averaged and switched plant interfaces.

use hw_hr8833::Drive as BridgeDrive;
use std::f64::consts::TAU;
use stepper_sim::bridge::{BridgeModel, BusModel, Diodes, PoweredMotor, Source};
use stepper_sim::{Drive, Load, Motor, Parameters};

fn powered(params: Parameters, angle: f64) -> PoweredMotor {
    PoweredMotor::new(
        params,
        angle,
        BridgeModel {
            drive_resistance_ohm: 0.2,
            brake_resistance_ohm: 0.15,
            diodes: Diodes {
                forward_drop_v: 0.5,
            },
        },
        BusModel {
            capacitance_f: 0.002,
            initial_voltage_v: 5.0,
            source: Source::Thevenin {
                voltage_v: 5.0,
                resistance_ohm: 0.5,
                allow_reverse: true,
            },
        },
    )
    .unwrap()
}

#[test]
fn averaged_motor_crosses_the_previous_limit_in_both_directions() {
    for sign in [-1.0, 1.0] {
        let mut motor = Motor::new(Parameters::experimental(), sign * 999.999).unwrap();
        let load = Load {
            parent_torque_nm: sign * 0.04,
            gravity_nm: 0.001,
        };
        for _ in 0..100 {
            motor.step(Drive::default(), load, 0.001).unwrap();
        }
        assert!(sign * motor.observe().angle_rad > 1_000.1);
        assert!(sign * motor.observe().velocity_rad_s > 0.0);
    }
}

#[test]
fn switched_plant_dynamics_are_independent_of_large_turn_offsets() {
    let params = Parameters::experimental();
    let offset = TAU * 2.0_f64.powi(45);
    let mut origin = powered(params, 0.0);
    let mut positive = powered(params, offset);
    let mut negative = powered(params, -offset);
    let mut travelled = false;
    for step in 0..900 {
        let (mode, torque) = match step {
            0..100 => (BridgeDrive::Forward, 0.05),
            100..500 => (BridgeDrive::Coast, 0.05),
            500..800 => (BridgeDrive::Reverse, -0.05),
            _ => (BridgeDrive::Brake, -0.05),
        };
        let load = Load {
            parent_torque_nm: torque,
            gravity_nm: 0.004,
        };
        for motor in [&mut origin, &mut positive, &mut negative] {
            motor
                .step_static(mode, BridgeDrive::Coast, load, 0.0005)
                .unwrap();
        }
        let a = origin.observe();
        let fingerprint = |s: stepper_sim::bridge::PoweredState| {
            [
                s.motor.velocity_rad_s,
                s.motor.current_a,
                s.motor.current_b,
                s.motor.voltage_a,
                s.motor.voltage_b,
                s.motor.torque_nm,
                s.motor.back_emf_a_v,
                s.motor.back_emf_b_v,
                s.motor.temperature_c,
                s.bus_voltage_v,
                s.energy.source_work_j,
                s.energy.source_loss_j,
                s.energy.switch_loss_j,
                s.energy.diode_loss_j,
                s.energy.bus_drawn_j,
                s.energy.bus_returned_j,
            ]
            .map(f64::to_bits)
        };
        for (motor, translation) in [(&positive, offset), (&negative, -offset)] {
            let b = motor.observe();
            assert_eq!(
                origin.rotor_angle_rad().to_bits(),
                motor.rotor_angle_rad().to_bits()
            );
            assert_eq!(fingerprint(a), fingerprint(b));
            assert!((b.motor.angle_rad - translation - a.motor.angle_rad).abs() <= 0.04);
        }
        travelled |= a.motor.angle_rad.abs() > TAU;
    }
    assert!(travelled);
}

/// Isolated open phases below diode conduction. The independent solution
/// of J*dω/dt = torque - friction*ω supplies the angle and velocity oracles.
#[test]
#[ignore = "long virtual rotation qualification; run in Release"]
fn powered_rotation_endurance_with_stops_and_reversals() {
    let mut params = Parameters::experimental();
    params.torque_constant = 0.05;
    params.detent_torque_nm = 0.0;
    params.max_substep_s = 40e-6;
    let tau = params.inertia_kg_m2 / params.viscous_nm_s;
    let mut motor = powered(params, 0.0);
    let mut angle = 0.0;
    let mut speed = 0.0;
    let dt = 0.05;
    let decay = (-dt / tau).exp();
    let mut smallest = 0.0_f64;
    let mut largest = 0.0_f64;

    for (intervals, final_speed) in [
        (1600, 40.0),
        (20, 0.0),
        (3200, -40.0),
        (20, 0.0),
        (1600, 40.0),
    ] {
        let load = Load {
            parent_torque_nm: params.viscous_nm_s * final_speed,
            gravity_nm: 0.0,
        };
        for _ in 0..intervals {
            motor
                .step_static(BridgeDrive::Coast, BridgeDrive::Coast, load, dt)
                .unwrap();
            angle += final_speed * dt + (speed - final_speed) * tau * (1.0 - decay);
            speed = final_speed + (speed - final_speed) * decay;
            let s = motor.observe();
            assert!((s.motor.angle_rad - angle).abs() < 1e-7);
            assert!((s.motor.velocity_rad_s - speed).abs() < 1e-8);
            assert!((s.motor.current_a.abs() + s.motor.current_b.abs()) < 1e-12);
            smallest = smallest.min(s.motor.angle_rad);
            largest = largest.max(s.motor.angle_rad);
        }
        if final_speed == 0.0 {
            assert!(motor.observe().motor.velocity_rad_s.abs() < 1e-7);
        }
    }
    assert!(smallest < -3_000.0 && largest > 3_000.0);
    println!(
        "angle range {smallest:.6} to {largest:.6} rad in {:.2} simulated seconds",
        motor.observe().motor.time_s
    );
}
