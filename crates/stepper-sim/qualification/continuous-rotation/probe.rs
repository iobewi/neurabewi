use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;
use stepper_sim::bench::Bench;
use stepper_sim::bridge::PoweredMotor;
use stepper_sim::{Drive, Load, Motor, Parameters};

fn main() {
    if std::env::args().nth(1).as_deref() == Some("perf") {
        println!(
            "size_bytes {},{},{}",
            size_of::<Motor>(),
            size_of::<PoweredMotor>(),
            size_of::<Bench<'static>>()
        );
        let p = Parameters::experimental();
        let start = Instant::now();
        for _ in 0..10 {
            let mut motor = Motor::new(p, 0.0).unwrap();
            let drive = Drive {
                a: 16384,
                b: -16384,
            };
            let load = Load {
                parent_torque_nm: 0.04,
                gravity_nm: 0.001,
            };
            for _ in 0..10_000 {
                motor.step(drive, load, 0.0001).unwrap();
            }
            black_box(motor.observe());
        }
        println!(
            "ns_per_10_substep_call {:.2}",
            start.elapsed().as_nanos() as f64 / 100_000.0
        );
        return;
    }
    let p = Parameters::experimental();
    for sign in [1.0, -1.0] {
        let drive = Drive { a: 4096, b: -2048 };
        let load = Load {
            parent_torque_nm: sign * 0.04,
            gravity_nm: 0.003,
        };
        let mut m = Motor::new(p, sign * 3.1).unwrap();
        for _ in 0..1500 {
            m.step(drive, load, 0.001).unwrap();
            let s = m.observe();
            println!(
                "{sign},{},{},{},{},{},{},{},{},{},{}",
                s.time_s,
                s.angle_rad,
                s.velocity_rad_s,
                s.current_a,
                s.current_b,
                s.temperature_c,
                s.torque_nm,
                s.back_emf_a_v,
                s.back_emf_b_v,
                s.voltage_a
            );
        }
    }
}
