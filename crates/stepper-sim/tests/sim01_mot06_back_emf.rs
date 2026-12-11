//! SIM-01 / MOT-06 — Force contre-électromotrice et réciprocité électromécanique.
//!
//! Enroulements court-circuités (commande nulle, freinage idéal), rotor entraîné
//! à vitesse quasi constante ω (forte inertie). FCEM : eA = −Kt ω sin φ,
//! eB = Kt ω cos φ, pulsation électrique ωe = p ω. En régime établi, avec
//! Z = R + j ωe L, α = arg Z :
//!
//! - iA = (Kt ω/|Z|) sin(φ − α), iB = −(Kt ω/|Z|) cos(φ − α) ;
//! - couple de freinage constant T = −Kt² ω R / |Z|² ;
//! - réciprocité : T ω = −R (iA² + iB²) (puissance mécanique = pertes cuivre).
//!
//! Ces relations ne dépendent que de R, L, Kt, p et ω ; le couple est mesuré par
//! la dynamique (T = J Δω/Δt).

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{
    ABS_TOL_A, ABS_TOL_NM, CASES, Case, Report, SAMPLE_S, STEPS_S, motor, run, write_trace,
};
use stepper_sim::{Drive, Load, Motor};

/// Inertie additionnelle (kg·m²) : la vitesse varie de moins de 10⁻⁴ en
/// relatif pendant la fenêtre de mesure.
const INERTIA: f64 = 10.0;
/// Vitesses mécaniques visées (rad/s) : |ωe| = 100, 400 et 1000 rad/s pour
/// p = 50, dans les deux sens, plus une vitesse très faible (|ωe| = 0,05 rad/s).
const SPEEDS: [f64; 7] = [2.0, 8.0, 20.0, -2.0, -20.0, 1e-3, -1e-3];
/// Fenêtre de mesure : 200 périodes = 20 ms.
const WINDOW: usize = 200;

/// Lance le rotor à `omega` par un couple extérieur pendant 20 ms, puis laisse
/// les transitoires électriques s'éteindre (40 τ) sans couple extérieur.
fn spin(case: &Case, h: f64, omega: f64) -> (Motor, f64) {
    let inertia = case.rotor_inertia() + INERTIA;
    let mut m = motor(case, h, INERTIA, 0.0);
    let spin_up = 200;
    #[allow(clippy::cast_precision_loss)]
    let torque = inertia * omega / (spin_up as f64 * SAMPLE_S);
    run(
        &mut m,
        Drive::default(),
        Load {
            parent_torque_nm: torque,
            gravity_nm: 0.0,
        },
        spin_up,
    );
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let settle = (40.0 * case.tau() / SAMPLE_S).ceil() as usize;
    run(&mut m, Drive::default(), Load::default(), settle);
    (m, inertia)
}

fn save_trace(trace: &[Vec<f64>], target: f64, h: f64) {
    if !trace.is_empty() {
        write_trace(
            &format!("mot06-trace-nema17-w{target}-h{:.1}us", h * 1e6),
            "t_s,phi_rad,omega_rad_s,iA_expected_a,iA_obtained_a,iB_expected_a,iB_obtained_a",
            trace,
        );
    }
}

#[test]
fn mot06_back_emf_and_reciprocity() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, l, kt, p) = (case.r(), case.l(), case.torque_constant, case.pole_pairs());
        for &h in &STEPS_S {
            for &target in &SPEEDS {
                let (mut m, inertia) = spin(case, h, target);
                let s0 = m.observe();
                let mut trace = Vec::new();
                let (mut sum_i2, mut sum_w) = (0.0, 0.0);
                for k in 1..=WINDOW {
                    run(&mut m, Drive::default(), Load::default(), 1);
                    let s = m.observe();
                    let (w, phi) = (s.velocity_rad_s, p * s.angle_rad);
                    let we = p * w;
                    let z = r.hypot(we * l);
                    let alpha = (we * l).atan2(r);
                    let amp = kt * w / z;
                    let (ea, eb) = (amp * (phi - alpha).sin(), -amp * (phi - alpha).cos());
                    let q = format!("@w={target};k={k}");
                    report.check(
                        "MOT-06",
                        case.name,
                        h,
                        format!("iA{q}"),
                        ea,
                        s.current_a,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-06",
                        case.name,
                        h,
                        format!("iB{q}"),
                        eb,
                        s.current_b,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-06",
                        case.name,
                        h,
                        format!("i_amplitude{q}"),
                        amp.abs(),
                        s.current_a.hypot(s.current_b),
                        ABS_TOL_A,
                    );
                    sum_i2 += s.current_a * s.current_a + s.current_b * s.current_b;
                    sum_w += w;
                    if case.name == "nema17-annonce" && k <= 100 {
                        #[allow(clippy::cast_precision_loss)]
                        let t = k as f64 * SAMPLE_S;
                        trace.push(vec![t, phi, w, ea, s.current_a, eb, s.current_b]);
                    }
                }
                let s1 = m.observe();
                #[allow(clippy::cast_precision_loss)]
                let (n, dt) = (WINDOW as f64, WINDOW as f64 * SAMPLE_S);
                let w_mean = sum_w / n;
                let we = p * w_mean;
                let z2 = r * r + we * l * we * l;
                let torque = inertia * (s1.velocity_rad_s - s0.velocity_rad_s) / dt;
                let q = format!("@w={target}");
                report.check(
                    "MOT-06",
                    case.name,
                    h,
                    format!("T_brake{q}"),
                    -kt * kt * w_mean * r / z2,
                    torque,
                    ABS_TOL_NM,
                );
                // Réciprocité : P_méca (mesurée côté mécanique) = −P_cuivre (côté électrique).
                let copper = r * sum_i2 / n;
                report.check(
                    "MOT-06",
                    case.name,
                    h,
                    format!("P_mech_plus_P_cu{q}"),
                    -copper,
                    torque * w_mean,
                    ABS_TOL_NM * w_mean.abs(),
                );
                report.check(
                    "MOT-06",
                    case.name,
                    h,
                    format!("speed_variation{q}"),
                    0.0,
                    (s1.velocity_rad_s - s0.velocity_rad_s) / w_mean,
                    1e-3,
                );
                save_trace(&trace, target, h);
            }
        }
    }
    report.finish("mot06");
}
