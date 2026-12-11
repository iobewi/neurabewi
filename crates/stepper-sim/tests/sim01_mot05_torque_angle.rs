//! SIM-01 / MOT-05 — Couple électromagnétique en fonction de l'angle.
//!
//! Loi attendue : T = Kt (−iA sin φ + iB cos φ), φ = p θ, avec p le nombre de
//! cycles électriques par tour issu de `hw_stepper`. Courants établis
//! I = V/R. Le couple est mesuré par la dynamique (T = J Δω/Δt), rotor
//! quasi bloqué, détente et frottement nuls.

mod sim01;

use sim01::{
    ABS_TOL_A, ABS_TOL_NM, CASES, Report, STEPS_S, expected_torque, phi_grid, q15_volts, torque_at,
    write_trace,
};
use stepper_sim::Drive;

/// (commande A, commande B) : phase A seule, phase B seule, les deux, opposées.
const DRIVES: [(i16, i16); 5] = [
    (32767, 0),
    (8192, 0),
    (0, 32767),
    (16384, 16384),
    (20000, -12000),
];

#[test]
fn mot05_torque_versus_angle() {
    let mut report = Report::default();
    for case in &CASES {
        let (r, kt) = (case.r(), case.torque_constant);
        for &h in &STEPS_S {
            let mut trace = Vec::new();
            for &(a, b) in &DRIVES {
                let (ia, ib) = (
                    q15_volts(a, case.supply_v()) / r,
                    q15_volts(b, case.supply_v()) / r,
                );
                for phi in phi_grid() {
                    let s = torque_at(case, h, Drive { a, b }, phi);
                    let label = format!("@a={a};b={b};phi={phi:.4}");
                    report.check(
                        "MOT-05",
                        case.name,
                        h,
                        format!("iA{label}"),
                        ia,
                        s.i_a,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-05",
                        case.name,
                        h,
                        format!("iB{label}"),
                        ib,
                        s.i_b,
                        ABS_TOL_A,
                    );
                    let expected = expected_torque(kt, ia, ib, s.phi);
                    report.check(
                        "MOT-05",
                        case.name,
                        h,
                        format!("T{label}"),
                        expected,
                        s.torque,
                        ABS_TOL_NM,
                    );
                    if case.name == "nema17-annonce" && (a, b) == (32767, 0) {
                        trace.push(vec![s.phi, expected, s.torque, s.torque - expected]);
                    }
                }
            }
            if !trace.is_empty() {
                write_trace(
                    &format!("mot05-trace-nema17-phaseA-full-h{:.1}us", h * 1e6),
                    "phi_rad,t_expected_nm,t_obtained_nm,error_nm",
                    &trace,
                );
            }
        }
    }
    report.finish("mot05");
}
