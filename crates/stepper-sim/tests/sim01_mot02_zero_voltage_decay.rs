//! SIM-01 / MOT-02 — Décroissance du courant sous tension nulle.
//!
//! Commande nulle = enroulement court-circuité idéal (freinage), PAS la roue
//! libre (SIM-02). Rotor à l'équilibre exact (θ = 0) : FCEM nulle.
//! L di/dt = −R i, d'où i(t) = I0 e^(−t/τ), I0 courant observé à la coupure.

mod sim01;

use sim01::{ABS_TOL_A, CASES, Report, SAMPLE_S, STEPS_S, motor, run, write_trace};
use stepper_sim::{Drive, Load};

const COMMANDS: [i16; 3] = [32767, 9830, -20000];

#[test]
fn mot02_zero_voltage_decay() {
    let mut report = Report::default();
    for case in &CASES {
        let tau = case.tau();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let charge = (12.0 * tau / SAMPLE_S).ceil() as usize;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let n = (8.0 * tau / SAMPLE_S).ceil() as usize;
        for &h in &STEPS_S {
            for &cmd in &COMMANDS {
                let mut m = motor(case, h, 0.0, 0.0);
                run(&mut m, Drive { a: cmd, b: 0 }, Load::default(), charge);
                let i0 = m.observe().current_a;
                let mut trace = vec![vec![0.0, i0, i0, 0.0]];
                for k in 1..=n {
                    run(&mut m, Drive::default(), Load::default(), 1);
                    #[allow(clippy::cast_precision_loss)]
                    let t = k as f64 * SAMPLE_S;
                    let expected = i0 * (-t / tau).exp();
                    let s = m.observe();
                    report.check(
                        "MOT-02",
                        case.name,
                        h,
                        format!("iA@cmd={cmd};t={t:.6}"),
                        expected,
                        s.current_a,
                        ABS_TOL_A,
                    );
                    report.check(
                        "MOT-02",
                        case.name,
                        h,
                        format!("iB@cmd={cmd};t={t:.6}"),
                        0.0,
                        s.current_b,
                        ABS_TOL_A,
                    );
                    if case.name == "nema17-annonce" && cmd == 32767 {
                        trace.push(vec![t, expected, s.current_a, s.current_a - expected]);
                    }
                }
                // Après 8 τ, le courant résiduel est I0·e^(−8) (≈ 0,03 % de I0).
                if trace.len() > 1 {
                    write_trace(
                        &format!("mot02-trace-nema17-cmdfull-h{:.1}us", h * 1e6),
                        "t_s,i_expected_a,i_obtained_a,error_a",
                        &trace,
                    );
                }
            }
        }
    }
    report.finish("mot02");
}
