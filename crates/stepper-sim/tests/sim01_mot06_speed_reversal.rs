//! SIM-01 / MOT-06 (complément R1) — FCEM à vitesse variable, inversion du
//! sens de rotation et vitesses très faibles, comparées à un oracle RK4
//! indépendant intégré à 0,1 µs (auto-vérifié contre 0,05 µs).
//!
//! - Scénario « inversion » : rotor fortement chargé (J additionnel 10 kg·m²),
//!   phase A alimentée, couple extérieur +Tp puis −Tp : ω passe de 0 à +ω0,
//!   puis par zéro jusqu'à −ω0.
//! - Scénario « rotor libre » : inertie du rotor seule, phases alimentées puis
//!   court-circuitées : le couple électromagnétique domine la dynamique, ce qui
//!   éprouve la cohérence temporelle courant / couple / position.

// Notation physique (R, L, τ, h, p, ω…) : des noms d'une lettre rendent les
// équations comparables à leur référence analytique.
#![allow(clippy::many_single_char_names)]

mod sim01;

use sim01::{
    ABS_TOL_A, CASES, Case, Oracle, OracleState, Report, STEPS_S, Segment, motor, write_trace,
};
use stepper_sim::{Drive, Load, Motor};

/// Tolérance absolue sur l'angle mécanique : 1 µrad, soit 1/1500 d'un code
/// AS5600 (1,53 mrad).
const ABS_TOL_RAD: f64 = 1e-6;
/// Tolérance absolue sur la vitesse : 1 µrad/s.
const ABS_TOL_RAD_S: f64 = 1e-6;
/// Pas de l'oracle et pas de contrôle de son auto-convergence.
const ORACLE_DT: f64 = 1e-7;
const ORACLE_CHECK_DT: f64 = 5e-8;

fn reversal(case: &Case) -> (f64, f64, Vec<Segment>) {
    let extra = 10.0;
    let j = case.rotor_inertia() + extra;
    let (omega0, t1) = (8.0, 0.02);
    let tp = j * omega0 / t1;
    let drive = Drive { a: 8192, b: 0 };
    let seg = |torque: f64, samples: usize| Segment {
        drive,
        parent_torque_nm: torque,
        samples,
    };
    (
        extra,
        0.3 / case.pole_pairs(),
        vec![seg(tp, 200), seg(-tp, 400)],
    )
}

fn free_rotor(_case: &Case) -> (f64, f64, Vec<Segment>) {
    let seg = |a: i16, b: i16, samples: usize| Segment {
        drive: Drive { a, b },
        parent_torque_nm: 0.0,
        samples,
    };
    (
        0.0,
        0.0,
        vec![seg(0, 16384, 50), seg(-16384, 0, 50), seg(0, 0, 100)],
    )
}

fn simulate(
    case: &Case,
    h: f64,
    extra: f64,
    theta0: f64,
    segments: &[Segment],
) -> Vec<(f64, f64, f64, f64)> {
    let mut m: Motor = motor(case, h, extra, theta0);
    let mut out = Vec::new();
    for seg in segments {
        let load = Load {
            parent_torque_nm: seg.parent_torque_nm,
            gravity_nm: 0.0,
        };
        for _ in 0..seg.samples {
            m.step(seg.drive, load, sim01::SAMPLE_S)
                .expect("pas valide");
            let s = m.observe();
            #[allow(clippy::cast_precision_loss)]
            let expected_time = (out.len() + 1) as f64 * sim01::SAMPLE_S;
            assert!((s.time_s - expected_time).abs() < 1e-12);
            out.push((s.current_a, s.current_b, s.angle_rad, s.velocity_rad_s));
        }
    }
    out
}

fn compare(
    report: &mut Report,
    name: &'static str,
    scenario: fn(&Case) -> (f64, f64, Vec<Segment>),
) {
    for case in &CASES {
        let (extra, theta0, segments) = scenario(case);
        let reference: Vec<OracleState> =
            Oracle::new(case, extra, ORACLE_DT).trajectory(theta0, &segments);
        let check: Vec<OracleState> =
            Oracle::new(case, extra, ORACLE_CHECK_DT).trajectory(theta0, &segments);
        // Auto-convergence de l'oracle : doit être très en deçà des tolérances.
        let self_err = reference
            .iter()
            .zip(&check)
            .map(|(a, b)| (a.i_a - b.i_a).abs().max((a.i_b - b.i_b).abs()))
            .fold(0.0, f64::max);
        report.check(
            name,
            case.name,
            0.0,
            "oracle_selfcheck_i",
            0.0,
            self_err,
            ABS_TOL_A / 100.0,
        );
        let crossings = reference
            .windows(2)
            .filter(|w| w[0].omega.signum() != w[1].omega.signum())
            .count();
        report.check(
            name,
            case.name,
            0.0,
            "oracle_speed_sign_changes_min1",
            1.0,
            f64::from(u32::from(crossings >= 1)),
            0.0,
        );
        for &h in &STEPS_S {
            let got = simulate(case, h, extra, theta0, &segments);
            assert_eq!(reference.len(), got.len());
            assert_eq!(reference.len(), check.len());
            let mut trace = Vec::new();
            for (k, (o, g)) in reference.iter().zip(&got).enumerate() {
                let q = format!("@k={k};omega={:.4e}", o.omega);
                report.check(name, case.name, h, format!("iA{q}"), o.i_a, g.0, ABS_TOL_A);
                report.check(name, case.name, h, format!("iB{q}"), o.i_b, g.1, ABS_TOL_A);
                report.check(
                    name,
                    case.name,
                    h,
                    format!("theta{q}"),
                    o.theta,
                    g.2,
                    ABS_TOL_RAD,
                );
                report.check(
                    name,
                    case.name,
                    h,
                    format!("omega{q}"),
                    o.omega,
                    g.3,
                    ABS_TOL_RAD_S,
                );
                #[allow(clippy::cast_precision_loss)]
                let t = (k + 1) as f64 * sim01::SAMPLE_S;
                trace.push(vec![t, o.omega, g.3, o.theta, g.2, o.i_a, g.0, o.i_b, g.1]);
            }
            if case.name == "nema17-annonce" {
                write_trace(
                    &format!("{}-trace-nema17-h{:.1}us", name.to_lowercase(), h * 1e6),
                    "t_s,omega_oracle,omega_model,theta_oracle,theta_model,iA_oracle,iA_model,iB_oracle,iB_model",
                    &trace,
                );
            }
        }
    }
}

#[test]
fn mot06_speed_reversal() {
    let mut report = Report::default();
    compare(&mut report, "MOT-06-reversal", reversal);
    report.finish("mot06-reversal");
}

#[test]
fn mot06_free_rotor() {
    let mut report = Report::default();
    compare(&mut report, "MOT-06-free", free_rotor);
    report.finish("mot06-free");
}
