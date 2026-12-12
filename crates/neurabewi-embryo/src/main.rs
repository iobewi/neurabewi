//! Standalone Embryo controller for `NeuraBeWI` Lab.
#![forbid(unsafe_code)]

mod checkpoint;
mod contact;
mod embryo;
mod reflex;

use embryo::{Embryo, Learning};

use neurabewi_link::{DEFAULT_ADDRESS, Hello, Tick, VERSION, local_address, read, write};
use std::io::ErrorKind;
use tokio::net::TcpStream;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Options {
        seed,
        noise_seed,
        addr,
        learning,
        checkpoint_path,
        expected_ticks,
    } = options()?;
    if let Some(path) = checkpoint_path
        .as_deref()
        .filter(|_| learning == Learning::TrainReflex)
    {
        if std::path::Path::new(path).try_exists()? {
            return Err(std::io::Error::new(
                ErrorKind::AlreadyExists,
                format!("checkpoint already exists: {path}"),
            )
            .into());
        }
    }
    let saved = checkpoint_path
        .as_deref()
        .filter(|_| learning == Learning::EvaluateReflex)
        .map(|path| checkpoint::load(path, seed))
        .transpose()?;
    let start = || {
        let controller = Embryo::new(seed, noise_seed, learning);
        if let Some(parameters) = saved {
            controller.with_parameters(parameters)
        } else {
            controller
        }
    };
    let mut stream =
        TcpStream::connect(local_address(addr.as_deref().unwrap_or(DEFAULT_ADDRESS))?).await?;
    stream.set_nodelay(true)?;
    write(
        &mut stream,
        &Hello {
            version: VERSION,
            seed,
        },
    )
    .await?;
    let mut controller = start();
    let initial = controller.parameters();
    if !learning.reflex() && learning != Learning::Off {
        eprintln!(
            "generation,cycle,discovery_q15,response_q15,weight_changes,max_weight_delta,bias_changes,max_bias_delta"
        );
    }
    let mut generation = None;
    let mut ticks = 0;
    loop {
        let tick: Tick = match read(&mut stream).await {
            Ok(tick) => tick,
            Err(error) if error.kind() == ErrorKind::UnexpectedEof && generation.is_some() => {
                if learning.reflex() {
                    let final_parameters = controller.parameters();
                    print_reflex_stats(&controller, &initial, &final_parameters, noise_seed);
                    if let Some(expected) = expected_ticks {
                        if ticks != expected {
                            return Err(format!(
                                "incomplete training: {ticks} of {expected} windows"
                            )
                            .into());
                        }
                        if let Some(path) = checkpoint_path {
                            checkpoint::save(&path, seed, final_parameters)?;
                        }
                    }
                }
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        if generation != Some(tick.id.generation) {
            controller = start();
            generation = Some(tick.id.generation);
            ticks = 0;
        }
        let (output, reward) = controller.tick(tick);
        if !learning.reflex() && learning != Learning::Off && reward.modulation() != 0 {
            let (weights, biases) = controller.parameters();
            let (changed_weights, weight_peak) = differences(&initial.0, &weights);
            let (changed_biases, bias_peak) = differences(&initial.1, &biases);
            eprintln!(
                "{},{},{},{},{changed_weights},{weight_peak},{changed_biases},{bias_peak}",
                tick.id.generation, tick.id.cycle, reward.discovery, reward.response
            );
        }
        write(&mut stream, &output).await?;
        ticks += 1;
    }
}

struct Options {
    seed: u64,
    noise_seed: Option<u64>,
    addr: Option<String>,
    learning: Learning,
    checkpoint_path: Option<String>,
    expected_ticks: Option<u64>,
}

fn options() -> Result<Options, Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args
        .next()
        .ok_or("Usage: neurabewi-embryo SEED [CONTROLLER_ADDRESS] [--noise-seed N]")?
        .parse()?;
    let mut noise_seed = None;
    let mut addr = None;
    let mut learning = Learning::Off;
    let mut checkpoint_path = None;
    let mut expected_ticks = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--noise-seed" if noise_seed.is_none() => {
                noise_seed = Some(args.next().ok_or("missing noise seed")?.parse()?);
            }
            "--learn-contact" if learning == Learning::Off => learning = Learning::Enabled,
            "--probe-contact" if learning == Learning::Off => learning = Learning::Probe,
            "--reflex-train" if learning == Learning::Off => {
                learning = Learning::TrainReflex;
                checkpoint_path = Some(args.next().ok_or("missing output checkpoint path")?);
                let windows = args.next().ok_or("missing expected training windows")?.parse::<u64>()?;
                if windows == 0 { return Err("training requires at least one window".into()) }
                expected_ticks = Some(windows);
            }
            "--reflex-evaluate" if learning == Learning::Off => learning = Learning::EvaluateReflex,
            "--load" if learning == Learning::EvaluateReflex && checkpoint_path.is_none() => {
                checkpoint_path = Some(args.next().ok_or("missing input checkpoint path")?);
            }
            flag if !flag.starts_with('-') && addr.is_none() => addr = Some(arg),
            _ => return Err("Usage: neurabewi-embryo SEED [ADDRESS] [--noise-seed N] [--learn-contact | --probe-contact | --reflex-train CHECKPOINT WINDOWS | --reflex-evaluate [--load CHECKPOINT]]".into()),
        }
    }
    Ok(Options {
        seed,
        noise_seed,
        addr,
        learning,
        checkpoint_path,
        expected_ticks,
    })
}

fn differences(initial: &[i16], current: &[i16]) -> (usize, u32) {
    initial
        .iter()
        .zip(current)
        .fold((0, 0), |(count, peak), (&a, &b)| {
            let delta = i32::from(a).abs_diff(i32::from(b));
            (count + usize::from(delta != 0), peak.max(delta))
        })
}

fn print_reflex_stats(
    controller: &Embryo,
    initial: &embryo::Parameters,
    final_parameters: &embryo::Parameters,
    noise_seed: Option<u64>,
) {
    let stats = &controller.reflex.stats;
    let (changed_weights, weight_peak) = differences(&initial.0, &final_parameters.0);
    let (changed_biases, bias_peak) = differences(&initial.1, &final_parameters.1);
    let noise = noise_seed.map_or_else(String::new, |seed| format!(" noise_seed={seed}"));
    eprintln!(
        "steady_windows={} longest_streak={} completed_bouts={} peak_uA={} peak_windows={} reversals={} fresh_windows={} changed_weights={changed_weights} weight_peak={weight_peak} changed_biases={changed_biases} bias_peak={bias_peak}{noise}",
        stats.stable_windows,
        stats.longest_stable,
        stats.completed,
        stats.peak_ua,
        stats.peaks,
        stats.reversals,
        stats.fresh_windows
    );
}
