//! Reproducible, short observer traces for the first Embryo trials.

use crate::{Session, embryo::TICK_CYCLES, profile::BenchProfile};
use std::io::{self, Write};

const WINDOWS: u64 = 300;
const PULSE_START: u64 = 80;
const PULSE_END: u64 = 110;
const TORQUE_MNM: f64 = 12.0;

pub(crate) fn run(seed: u64) -> Result<(), Box<dyn std::error::Error>> {
    let profile = BenchProfile::default();
    eprintln!("seed={seed}; profile={}", serde_json::to_string(&profile)?);
    let mut trace = io::BufWriter::new(io::stdout().lock());
    writeln!(
        trace,
        "trial,seed,window,start_ns,parent_mNm,mode_A,duty_A_pct,mode_B,duty_B_pct,output_A,output_B,neuron_peak,fresh_mask,current_A_end_A,current_B_end_A,current_A_abs_peak_A,current_B_abs_peak_A,angle_end_rad,angle_min_rad,angle_max_rad"
    )?;
    for (name, neural, pulse) in [
        ("coast", false, false),
        ("exploration", true, false),
        ("parent_coast", false, true),
        ("parent_exploration", true, true),
    ] {
        let mut lab = Session::configured(profile.clone(), neural.then_some(seed))?;
        for window in 0..WINDOWS {
            lab.command.torque_mnm = if pulse && (PULSE_START..PULSE_END).contains(&window) {
                TORQUE_MNM
            } else {
                0.0
            };
            let start = lab.bench.child_frame().now;
            let mut current_peak = [0.0_f64; 2];
            let angle = lab.bench.observe().motor.angle_rad;
            let mut angle_min = angle;
            let mut angle_max = angle;
            for _ in 0..TICK_CYCLES {
                let segments = lab
                    .advance_cycle()
                    .map_err(|e| format!("{name}, cycle {}: {e:?}", lab.cycles))?;
                for segment in segments {
                    for endpoint in segment.current_a {
                        for i in 0..2 {
                            current_peak[i] = current_peak[i].max(endpoint[i].abs());
                        }
                    }
                }
                let angle = lab.bench.observe().motor.angle_rad;
                angle_min = angle_min.min(angle);
                angle_max = angle_max.max(angle);
            }
            let motor = lab.bench.observe().motor;
            let (a, b, [out_a, out_b], activity, fresh) = lab.embryo.as_ref().map_or_else(
                || (lab.command.a, lab.command.b, [0; 2], 0, 0),
                |controller| {
                    let tick = controller.activity;
                    let mask = tick.inputs[6..]
                        .iter()
                        .enumerate()
                        .fold(0_u8, |mask, (i, &v)| mask | (u8::from(v != 0) << i));
                    (
                        tick.phases[0],
                        tick.phases[1],
                        tick.outputs,
                        tick.state.map(i16::unsigned_abs).into_iter().max().unwrap(),
                        mask,
                    )
                },
            );
            writeln!(
                trace,
                "{name},{seed},{window},{start},{},{:?},{},{:?},{},{out_a},{out_b},{activity},{fresh},{:.9},{:.9},{:.9},{:.9},{:.9},{angle_min:.9},{angle_max:.9}",
                lab.command.torque_mnm,
                a.mode,
                a.duty,
                b.mode,
                b.duty,
                motor.current_a,
                motor.current_b,
                current_peak[0],
                current_peak[1],
                motor.angle_rad,
            )?;
        }
    }
    trace.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Command, Mode, Mutation, Phase, mutate};
    use axum::http::StatusCode;
    use hw_hr8833::Drive;

    #[test]
    fn lab_runs_published_input_through_neural_pwm_and_restarts_from_seed() {
        let mut lab = Session::configured(BenchProfile::default(), Some(42)).unwrap();
        let mut generation = 0;
        let command = Command {
            torque_mnm: TORQUE_MNM,
            ..Command::default()
        };
        let mut restart = || {
            assert_eq!(
                mutate(&mut lab, &mut generation, &Mutation::Control(Action::Reset)),
                StatusCode::NO_CONTENT
            );
            assert_eq!(
                mutate(&mut lab, &mut generation, &Mutation::Command(command)),
                StatusCode::NO_CONTENT
            );
            let mut rows = Vec::new();
            for window in 0..50 {
                let frame = lab.bench.child_frame();
                let mut activity = None;
                for _ in 0..TICK_CYCLES {
                    let segments = lab.advance_cycle().unwrap();
                    let current = lab.embryo.as_ref().unwrap().activity;
                    assert_eq!(current.tick, window + 1);
                    assert_eq!(current.input_time_ns, frame.now);
                    assert_eq!(*activity.get_or_insert(current), current);
                    for (i, phase) in current.phases.into_iter().enumerate() {
                        let drive = match phase.duty.cmp(&0) {
                            std::cmp::Ordering::Less => Drive::Reverse,
                            std::cmp::Ordering::Equal => Drive::Coast,
                            std::cmp::Ordering::Greater => Drive::Forward,
                        };
                        if drive == Drive::Coast {
                            assert!(segments.iter().all(|s| s.drives[i] == Drive::Coast));
                        } else {
                            assert!(segments.iter().all(
                                |s| matches!(s.drives[i], Drive::Brake) || s.drives[i] == drive
                            ));
                            let on_ns = segments
                                .iter()
                                .filter(|s| s.drives[i] == drive)
                                .map(|s| s.duration_s * 1e9)
                                .sum::<f64>();
                            let expected_ns = f64::from(phase.duty.abs())
                                * f64::from(lab.configuration.period_ns)
                                / 100.0;
                            assert!((on_ns - expected_ns).abs() <= 2.0);
                        }
                    }
                }
                let motor = lab.bench.observe().motor;
                rows.push((
                    activity.unwrap(),
                    motor.angle_rad.to_bits(),
                    motor.current_a.to_bits(),
                ));
            }
            rows
        };
        let rows = restart();
        assert_eq!(rows, restart());
        assert_eq!(generation, 2);
        assert_eq!(rows[0].0.inputs, [0; 12]);
        assert!(rows.iter().any(|r| r.0.inputs[10] > 0));
        assert!(rows.iter().any(|r| r.0.inputs[11] > 0));
        for phase in 0..2 {
            assert!(rows.iter().any(|r| r.0.phases[phase].mode == Mode::Slow));
        }
    }

    #[test]
    fn embryo_accepts_only_physical_parent_torque_and_ignores_privileged_state() {
        let mut lab = Session::configured(BenchProfile::default(), Some(0)).unwrap();
        let mut shifted = Session::configured(
            BenchProfile {
                initial_angle_rad: 0.1,
                ..BenchProfile::default()
            },
            Some(0),
        )
        .unwrap();
        let mut generation = 0;
        for command in [
            Command {
                position_deg: Some(5.0),
                ..Command::default()
            },
            Command {
                a: Phase {
                    duty: 10,
                    mode: Mode::Slow,
                },
                ..Command::default()
            },
        ] {
            assert_eq!(
                mutate(&mut lab, &mut generation, &Mutation::Command(command)),
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        shifted.command.torque_mnm = TORQUE_MNM;
        assert_ne!(lab.bench.rotor_angle_rad(), shifted.bench.rotor_angle_rad());
        assert_eq!(lab.bench.child_frame(), shifted.bench.child_frame());
        lab.advance_cycle().unwrap();
        shifted.advance_cycle().unwrap();
        assert_eq!(
            lab.embryo.unwrap().activity,
            shifted.embryo.unwrap().activity
        );
    }
}
