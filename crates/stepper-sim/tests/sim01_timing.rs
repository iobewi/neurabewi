//! SIM-01 — Temps d'exécution de `Motor::step` par sous-pas (mesure, sans
//! critère d'acceptation). Rotor tournant, deux phases alimentées.

mod sim01;

use sim01::{CASES, STEPS_S, motor, out_dir};
use std::fmt::Write as _;
use std::time::Instant;
use stepper_sim::{Drive, Load};

#[test]
fn timing_per_substep() {
    let mut csv = String::from("profile,case,h_us,substeps,ns_per_substep\n");
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    for case in &CASES {
        for &h in &STEPS_S {
            let mut m = motor(case, h, 0.0, 0.0);
            let drive = Drive {
                a: 16384,
                b: -16384,
            };
            let load = Load {
                parent_torque_nm: 0.01,
                gravity_nm: 0.0,
            };
            // 0,2 s simulées, appels de 100 µs.
            let calls = 2000;
            let start = Instant::now();
            for _ in 0..calls {
                m.step(drive, load, 1e-4).expect("pas valide");
            }
            let elapsed = start.elapsed();
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let substeps = (f64::from(calls) * 1e-4 / h).round() as u64;
            #[allow(clippy::cast_precision_loss)]
            let ns = elapsed.as_nanos() as f64 / substeps as f64;
            let _ = writeln!(
                csv,
                "{profile},{},{},{substeps},{ns:.1}",
                case.name,
                h * 1e6
            );
            assert!(m.observe().time_s > 0.0);
        }
    }
    std::fs::write(out_dir().join(format!("timing-{profile}.csv")), csv).unwrap();
}
