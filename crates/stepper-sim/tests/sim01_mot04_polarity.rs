//! SIM-01 / MOT-04 — Inversion de polarité.
//!
//! 1. Antisymétrie : i(−V, t) = −i(V, t) (commandes Q15 exactement opposées).
//! 2. Inversion en charge : depuis I0 établi, tension −V :
//!    i(t) = −V/R + (I0 + V/R) e^(−t/τ), passage par zéro à
//!    t0 = τ ln(1 + I0 R / V).
//! 3. Couple : T(−I, φ) = −T(I, φ), chaque mesure étant rapportée à la loi
//!    T = Kt (−iA sin φ + iB cos φ) à son angle observé.
//!
//! Rotor à θ = 0 (sin φ = 0 exactement) : couple et FCEM nuls pour la phase A.

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{
    ABS_TOL_A, ABS_TOL_NM, CASES, Report, SAMPLE_S, STEPS_S, expected_torque, motor, phi_grid,
    q15_volts, run, torque_at, write_trace,
};
use stepper_sim::{Drive, Load};

#[test]
fn mot04_antisymmetric_step() {
    let mut report = Report::default();
    for case in &CASES {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = (6.0 * case.tau() / SAMPLE_S).ceil() as usize;
        for &h in &STEPS_S {
            for cmd in [16384_i16, 30000, 1000] {
                let mut pos = motor(case, h, 0.0, 0.0);
                let mut neg = motor(case, h, 0.0, 0.0);
                for k in 1..=n {
                    run(&mut pos, Drive { a: cmd, b: 0 }, Load::default(), 1);
                    run(&mut neg, Drive { a: -cmd, b: 0 }, Load::default(), 1);
                    #[allow(clippy::cast_precision_loss)]
                    let t = k as f64 * SAMPLE_S;
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("i_pos_plus_i_neg@cmd={cmd};t={t:.6}"),
                        0.0,
                        pos.observe().current_a + neg.observe().current_a,
                        ABS_TOL_A,
                    );
                }
            }
        }
    }
    report.finish("mot04-antisymmetry");
}

#[test]
fn mot04_reversal_under_current() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, tau) = (case.r(), case.tau());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (charge, n) = (
            (12.0 * tau / SAMPLE_S).ceil() as usize,
            (8.0 * tau / SAMPLE_S).ceil() as usize,
        );
        for &h in &STEPS_S {
            for (cmd_on, cmd_rev) in [(32767_i16, -32767_i16), (16384, -8192), (-20000, 25000)] {
                let mut m = motor(case, h, 0.0, 0.0);
                run(&mut m, Drive { a: cmd_on, b: 0 }, Load::default(), charge);
                let i0 = m.observe().current_a;
                let v = q15_volts(cmd_rev, case.supply_v());
                let mut trace = Vec::new();
                let mut crossing: Option<f64> = None;
                let mut prev = (0.0, i0);
                for k in 1..=n {
                    run(&mut m, Drive { a: cmd_rev, b: 0 }, Load::default(), 1);
                    #[allow(clippy::cast_precision_loss)]
                    let t = k as f64 * SAMPLE_S;
                    let expected = v / r + (i0 - v / r) * (-t / tau).exp();
                    let i = m.observe().current_a;
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("i@on={cmd_on};rev={cmd_rev};t={t:.6}"),
                        expected,
                        i,
                        ABS_TOL_A,
                    );
                    if crossing.is_none() && prev.1.signum() != i.signum() {
                        // Interpolation linéaire du passage par zéro.
                        crossing = Some(prev.0 + (t - prev.0) * prev.1 / (prev.1 - i));
                    }
                    prev = (t, i);
                    if case.name == "nema17-annonce" && cmd_on == 32767 {
                        trace.push(vec![t, expected, i, i - expected]);
                    }
                }
                // t0 = τ ln(1 + I0 R / V') avec V' = −V (tension opposée à I0).
                let t0 = tau * (1.0 - i0 * r / v).ln();
                // Tolérance d'interpolation : courbure sur une période, bornée
                // par SAMPLE_S² / (8 τ), plus 0,1 %.
                report.check(
                    "MOT-04",
                    case.name,
                    h,
                    format!("t_zero@on={cmd_on};rev={cmd_rev}"),
                    t0,
                    crossing.unwrap_or(f64::NAN),
                    SAMPLE_S * SAMPLE_S / (8.0 * tau),
                );
                if !trace.is_empty() {
                    write_trace(
                        &format!("mot04-trace-nema17-reversal-h{:.1}us", h * 1e6),
                        "t_s,i_expected_a,i_obtained_a,error_a",
                        &trace,
                    );
                }
            }
        }
    }
    report.finish("mot04-reversal");
}

#[test]
fn mot04_torque_polarity() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, kt) = (case.r(), case.torque_constant);
        for &h in &STEPS_S {
            for phi in phi_grid() {
                for (a, b) in [(16384_i16, 0_i16), (0, 16384), (12000, -7000)] {
                    let (ia, ib) = (
                        q15_volts(a, case.supply_v()) / r,
                        q15_volts(b, case.supply_v()) / r,
                    );
                    let tp = torque_at(case, h, Drive { a, b }, phi);
                    let tn = torque_at(case, h, Drive { a: -a, b: -b }, phi);
                    let q = format!("@a={a};b={b};phi={phi:.4}");
                    // Chaque mesure est comparée à la loi à son propre angle
                    // observé : le rotor quasi bloqué dérive en sens opposés
                    // sous +I et −I (écart d'angle ~1e-5 rad électrique).
                    let ep = expected_torque(kt, ia, ib, tp.phi);
                    let en = expected_torque(kt, -ia, -ib, tn.phi);
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("Tpos{q}"),
                        ep,
                        tp.torque,
                        ABS_TOL_NM,
                    );
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("Tneg{q}"),
                        en,
                        tn.torque,
                        ABS_TOL_NM,
                    );
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("Tpos_plus_Tneg{q}"),
                        ep + en,
                        tp.torque + tn.torque,
                        ABS_TOL_NM,
                    );
                    report.check(
                        "MOT-04",
                        case.name,
                        h,
                        format!("phi_drift{q}"),
                        0.0,
                        tp.phi - tn.phi,
                        1e-4,
                    );
                }
            }
        }
    }
    report.finish("mot04-torque");
}
