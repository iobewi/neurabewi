//! SIM-01 / MOT-03 — Symétrie électrique et magnétique des phases.
//!
//! Électrique : la phase B à son équilibre (φ = π/2) répond à un échelon
//! exactement comme la phase A à son équilibre (φ = 0), et comme la solution
//! RL analytique. Magnétique : la phase B produit, décalé de π/2 électrique,
//! le même couple que la phase A : `T_B(φ + π/2) = T_A(φ) = −Kt I sin φ`.

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{
    ABS_TOL_A, ABS_TOL_NM, CASES, Report, SAMPLE_S, STEPS_S, motor, phi_grid, q15_volts, run,
    torque_at,
};
use std::f64::consts::FRAC_PI_2;
use stepper_sim::{Drive, Load};

const COMMANDS: [i16; 2] = [32767, -9000];

#[test]
fn mot03_electrical_symmetry() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, tau, p) = (case.r(), case.tau(), case.pole_pairs());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = (6.0 * tau / SAMPLE_S).ceil() as usize;
        for &h in &STEPS_S {
            for &cmd in &COMMANDS {
                let v = q15_volts(cmd, case.supply_v());
                let mut a = motor(case, h, 0.0, 0.0);
                let mut b = motor(case, h, 0.0, FRAC_PI_2 / p);
                for k in 1..=n {
                    run(&mut a, Drive { a: cmd, b: 0 }, Load::default(), 1);
                    run(&mut b, Drive { a: 0, b: cmd }, Load::default(), 1);
                    #[allow(clippy::cast_precision_loss)]
                    let t = k as f64 * SAMPLE_S;
                    let expected = v / r * (1.0 - (-t / tau).exp());
                    let (sa, sb) = (a.observe(), b.observe());
                    let q = format!("@cmd={cmd};t={t:.6}");
                    report.check(
                        "MOT-03",
                        case.name,
                        h,
                        format!("iB_vs_analytic{q}"),
                        expected,
                        sb.current_b,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-03",
                        case.name,
                        h,
                        format!("iB_minus_iA{q}"),
                        0.0,
                        sb.current_b - sa.current_a,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-03",
                        case.name,
                        h,
                        format!("iA_in_B_test{q}"),
                        0.0,
                        sb.current_a,
                        ABS_TOL_A,
                    );
                }
            }
        }
    }
    report.finish("mot03-electrical");
}

#[test]
fn mot03_magnetic_symmetry() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, kt) = (case.r(), case.torque_constant);
        let i = q15_volts(32767, case.supply_v()) / r;
        for &h in &STEPS_S {
            for phi in phi_grid() {
                let ta = torque_at(case, h, Drive { a: 32767, b: 0 }, phi);
                let tb = torque_at(case, h, Drive { a: 0, b: 32767 }, phi + FRAC_PI_2);
                let q = format!("@phi={phi:.4}");
                // Référence analytique commune aux deux phases.
                report.check(
                    "MOT-03",
                    case.name,
                    h,
                    format!("TA{q}"),
                    -kt * i * ta.phi.sin(),
                    ta.torque,
                    ABS_TOL_NM,
                );
                report.check(
                    "MOT-03",
                    case.name,
                    h,
                    format!("TB_shifted{q}"),
                    -kt * i * (tb.phi - FRAC_PI_2).sin(),
                    tb.torque,
                    ABS_TOL_NM,
                );
                report.check(
                    "MOT-03",
                    case.name,
                    h,
                    format!("TB_minus_TA{q}"),
                    0.0,
                    tb.torque - ta.torque,
                    ABS_TOL_NM,
                );
            }
        }
    }
    report.finish("mot03-magnetic");
}
