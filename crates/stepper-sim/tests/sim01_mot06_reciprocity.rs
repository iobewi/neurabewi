//! SIM-01 / MOT-06 (complément R1) — Réciprocité électromécanique.
//!
//! Deux propriétés distinctes :
//!
//! 1. **Identité physique instantanée** : à chaque instant observé,
//!    `eA iA + eB iB = T ω`. La FCEM et le couple exposés par l'état sont
//!    comparés à leurs expressions analytiques `e = Kt ω (−sin pθ, cos pθ)` et
//!    `T = Kt (−iA sin pθ + iB cos pθ)`, calculées ici depuis le même état
//!    observé. L'identité doit tenir à l'arrondi près, quel que soit h.
//! 2. **Bilan énergétique numérique intégré** sur un scénario :
//!    `∫ v·i dt + ∫ Tp ω dt = ∫ R i² dt + Δ(L i²/2) + Δ(J ω²/2)`. Il dépend du
//!    schéma d'intégration et de la quadrature (trapèzes au pas h) : son résidu
//!    doit converger vers zéro quand h diminue, sans être nul.

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{ABS_TOL_NM, CASES, Case, Report, STEPS_S, motor, q15_volts};
use stepper_sim::{Drive, Load, State};

/// Tolérance absolue sur une puissance instantanée : 1 µW.
const ABS_TOL_W: f64 = 1e-6;
/// Tolérance absolue sur une FCEM : 1 µV.
const ABS_TOL_V: f64 = 1e-6;

/// Scénario rotor libre : (commande, couple extérieur, durée en s).
fn scenario() -> [(Drive, f64, f64); 4] {
    [
        (Drive { a: 0, b: 16384 }, 0.0, 5e-3),
        (Drive { a: -16384, b: 0 }, 0.0, 5e-3),
        (Drive { a: 12000, b: -9000 }, 0.002, 5e-3),
        (Drive::default(), 0.0, 5e-3),
    ]
}

fn instantaneous(report: &mut Report, case: &Case, h: f64, s: &State, k: usize) {
    let (kt, p) = (case.torque_constant, case.pole_pairs());
    let (sin, cos) = (p * s.angle_rad).sin_cos();
    let w = s.velocity_rad_s;
    let (ea, eb) = (-kt * w * sin, kt * w * cos);
    let t = kt * (-s.current_a * sin + s.current_b * cos);
    let q = format!("@k={k}");
    report.check(
        "MOT-06-reciprocity",
        case.name,
        h,
        format!("eA{q}"),
        ea,
        s.back_emf_a_v,
        ABS_TOL_V,
    );
    report.check(
        "MOT-06-reciprocity",
        case.name,
        h,
        format!("eB{q}"),
        eb,
        s.back_emf_b_v,
        ABS_TOL_V,
    );
    report.check(
        "MOT-06-reciprocity",
        case.name,
        h,
        format!("T{q}"),
        t,
        s.torque_nm,
        ABS_TOL_NM,
    );
    let p_elec = s.back_emf_a_v * s.current_a + s.back_emf_b_v * s.current_b;
    report.check(
        "MOT-06-reciprocity",
        case.name,
        h,
        format!("eI_minus_Tw{q}"),
        0.0,
        p_elec - s.torque_nm * w,
        ABS_TOL_W,
    );
}

#[test]
fn mot06_instantaneous_reciprocity_and_energy_balance() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, l) = (case.r(), case.l());
        let j = case.rotor_inertia();
        for &h in &STEPS_S {
            let mut m = motor(case, h, 0.0, 0.0);
            let s0 = m.observe();
            let (mut w_in, mut w_parent, mut w_cu) = (0.0, 0.0, 0.0);
            let mut prev = s0;
            let mut k = 0;
            for (drive, tp, duration) in scenario() {
                let (va, vb) = (
                    q15_volts(drive.a, case.supply_v()),
                    q15_volts(drive.b, case.supply_v()),
                );
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let n = (duration / h).round() as usize;
                for _ in 0..n {
                    m.step(
                        drive,
                        Load {
                            parent_torque_nm: tp,
                            gravity_nm: 0.0,
                        },
                        h,
                    )
                    .expect("pas valide");
                    let s = m.observe();
                    // Trapèzes sur le pas h ; la tension est constante par segment.
                    w_in += 0.5
                        * h
                        * (va * (prev.current_a + s.current_a)
                            + vb * (prev.current_b + s.current_b));
                    w_parent += 0.5 * h * tp * (prev.velocity_rad_s + s.velocity_rad_s);
                    let i2 = |x: &State| x.current_a * x.current_a + x.current_b * x.current_b;
                    w_cu += 0.5 * h * r * (i2(&prev) + i2(&s));
                    if k % 10 == 0 {
                        instantaneous(&mut report, case, h, &s, k);
                    }
                    prev = s;
                    k += 1;
                }
            }
            let i2 = |x: &State| x.current_a * x.current_a + x.current_b * x.current_b;
            let d_mag = 0.5 * l * (i2(&prev) - i2(&s0));
            let d_kin = 0.5 * j * (prev.velocity_rad_s.powi(2) - s0.velocity_rad_s.powi(2));
            let supplied = w_in + w_parent;
            let stored_and_lost = w_cu + d_mag + d_kin;
            // Critère : 0,1 % de l'énergie fournie, plus 1 µJ.
            report.check(
                "MOT-06-energy",
                case.name,
                h,
                "W_in_plus_W_parent",
                supplied,
                stored_and_lost,
                1e-6,
            );
            report.check(
                "MOT-06-energy",
                case.name,
                h,
                "residual_over_supplied",
                0.0,
                (supplied - stored_and_lost) / supplied,
                1e-3,
            );
        }
    }
    report.finish("mot06-reciprocity");
}
