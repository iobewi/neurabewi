//! Reproducible, short observer traces for the first Embryo trials.

use crate::{
    Session,
    profile::BenchProfile,
    remote::{Activity, Peer, publication},
};
use neurabewi_link::{TICK_CYCLES, TickId};
use std::io::{self, Write};
use tokio::net::TcpListener;

const WINDOWS: u64 = 300;
const PULSE_START: u64 = 80;
const PULSE_END: u64 = 110;
const TORQUE_MNM: f64 = 12.0;

pub(crate) struct ReflexTrial {
    pub(crate) windows: u32,
    pub(crate) angle_mdeg: i32,
}

pub(crate) async fn run(
    seed: u64,
    listener: TcpListener,
    reflex: Option<ReflexTrial>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (stream, _) = listener.accept().await?;
    let mut peer = Peer::handshake(stream).await?;
    if peer.seed != seed {
        return Err(format!("expected controller seed {seed}, got {}", peer.seed).into());
    }
    let mut profile = BenchProfile::default();
    let mut windows = WINDOWS;
    let scenarios: &[(&str, bool, bool)] = if let Some(reflex) = reflex {
        profile.initial_angle_rad = (f64::from(reflex.angle_mdeg) / 1000.0).to_radians();
        windows = u64::from(reflex.windows);
        &[("reflex", true, false)]
    } else {
        &[
            ("coast", false, false),
            ("exploration", true, false),
            ("parent_coast", false, true),
            ("parent_exploration", true, true),
        ]
    };
    eprintln!("seed={seed}; profile={}", serde_json::to_string(&profile)?);
    let mut trace = io::BufWriter::new(io::stdout().lock());
    writeln!(
        trace,
        "trial,seed,window,start_ns,parent_mNm,mode_A,duty_A_pct,mode_B,duty_B_pct,output_A,output_B,neuron_peak,fresh_mask,current_A_end_A,current_B_end_A,current_A_abs_peak_A,current_B_abs_peak_A,angle_end_rad,angle_min_rad,angle_max_rad"
    )?;
    for (generation, &(name, neural, pulse)) in scenarios.iter().enumerate() {
        let mut lab = Session::configured(profile.clone())?;
        let mut activity = Activity::new(seed);
        for window in 0..windows {
            lab.command.torque_mnm = if pulse && (PULSE_START..PULSE_END).contains(&window) {
                TORQUE_MNM
            } else {
                0.0
            };
            let frame = lab.bench.child_frame();
            let start = frame.now;
            if neural {
                let id = TickId {
                    generation: u64::try_from(generation)?,
                    cycle: lab.cycles,
                };
                let output = peer.exchange(publication(id, &frame)).await?;
                activity.record(start, output);
                [lab.command.a, lab.command.b] = activity.phases;
            }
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
            let [a, b] = activity.phases;
            let [out_a, out_b] = activity.outputs;
            let peak = activity
                .state
                .into_iter()
                .map(i16::unsigned_abs)
                .max()
                .unwrap_or_default();
            let fresh = activity.inputs[6..]
                .iter()
                .enumerate()
                .fold(0_u8, |mask, (i, &v)| mask | (u8::from(v != 0) << i));
            writeln!(
                trace,
                "{name},{seed},{window},{start},{},{:?},{},{:?},{},{out_a},{out_b},{peak},{fresh},{:.9},{:.9},{:.9},{:.9},{:.9},{angle_min:.9},{angle_max:.9}",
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
