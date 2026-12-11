//! SIM-01 / MOT-01 — Réponse RL d'une phase à un échelon de tension.
//!
//! Rotor à l'équilibre exact de la phase A (θ = 0, sin φ = 0) : couple nul,
//! vitesse nulle, donc force contre-électromotrice nulle. L'équation
//! L di/dt = V − R i a pour solution i(t) = (V/R)(1 − e^(−t/τ)), τ = L/R.

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{ABS_TOL_A, CASES, Report, SAMPLE_S, STEPS_S, motor, q15_volts, run, write_trace};
use stepper_sim::{Drive, Load};

/// Commandes Q15 testées : pleine échelle, moitié, quart, dixième, et négatives.
const COMMANDS: [i16; 5] = [32767, 16384, 8192, 3277, -16384];

#[test]
fn mot01_rl_step_response() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, tau) = (case.r(), case.tau());
        // 6 τ, arrondi au nombre entier de périodes.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = (6.0 * tau / SAMPLE_S).ceil() as usize;
        for &h in &STEPS_S {
            for &cmd in &COMMANDS {
                let v = q15_volts(cmd, case.supply_v());
                let mut m = motor(case, h, 0.0, 0.0);
                let mut trace = Vec::new();
                let mut max_speed: f64 = 0.0;
                for k in 1..=n {
                    run(&mut m, Drive { a: cmd, b: 0 }, Load::default(), 1);
                    #[allow(clippy::cast_precision_loss)]
                    let t = k as f64 * SAMPLE_S;
                    let expected = v / r * (1.0 - (-t / tau).exp());
                    let s = m.observe();
                    max_speed = max_speed.max(s.velocity_rad_s.abs());
                    report.check(
                        "MOT-01",
                        case.name,
                        h,
                        format!("iA@cmd={cmd};t={t:.6}"),
                        expected,
                        s.current_a,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-01",
                        case.name,
                        h,
                        format!("iB@cmd={cmd};t={t:.6}"),
                        0.0,
                        s.current_b,
                        ABS_TOL_A,
                    );
                    if case.name == "nema17-annonce" && cmd == 16384 {
                        trace.push(vec![t, expected, s.current_a, s.current_a - expected]);
                    }
                }
                // Hypothèse de l'expérience : rotor immobile (pas de FCEM).
                report.check(
                    "MOT-01",
                    case.name,
                    h,
                    format!("omega_max@cmd={cmd}"),
                    0.0,
                    max_speed,
                    1e-12,
                );
                if !trace.is_empty() {
                    write_trace(
                        &format!("mot01-trace-nema17-cmd16384-h{:.1}us", h * 1e6),
                        "t_s,i_expected_a,i_obtained_a,error_a",
                        &trace,
                    );
                }
            }
        }
    }
    report.finish("mot01");
}
