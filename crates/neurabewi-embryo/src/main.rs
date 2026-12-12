//! Standalone Embryo controller for `NeuraBeWI` Lab.
#![forbid(unsafe_code)]

mod contact;
mod embryo;

use embryo::{Embryo, Learning};

use neurabewi_link::{DEFAULT_ADDRESS, Hello, Tick, VERSION, local_address, read, write};
use std::io::ErrorKind;
use tokio::net::TcpStream;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args
        .next()
        .ok_or("Usage: neurabewi-embryo SEED [CONTROLLER_ADDRESS]")?
        .parse()?;
    let mut addr = None;
    let mut learning = Learning::Off;
    for arg in args {
        match arg.as_str() {
            "--learn-contact" if learning == Learning::Off => learning = Learning::Enabled,
            "--probe-contact" if learning == Learning::Off => learning = Learning::Probe,
            flag if !flag.starts_with('-') && addr.is_none() => addr = Some(arg),
            _ => return Err("Usage: neurabewi-embryo SEED [CONTROLLER_ADDRESS] [--learn-contact | --probe-contact]".into()),
        }
    }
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
    let mut controller = Embryo::new(seed, learning);
    let initial = controller.parameters();
    if learning != Learning::Off {
        eprintln!(
            "generation,cycle,discovery_q15,response_q15,weight_changes,max_weight_delta,bias_changes,max_bias_delta"
        );
    }
    let mut generation = None;
    loop {
        let tick: Tick = match read(&mut stream).await {
            Ok(tick) => tick,
            Err(error) if error.kind() == ErrorKind::UnexpectedEof && generation.is_some() => {
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        if generation != Some(tick.id.generation) {
            controller = Embryo::new(seed, learning);
            generation = Some(tick.id.generation);
        }
        let (output, reward) = controller.tick(tick);
        if learning != Learning::Off && reward.modulation() != 0 {
            let (weights, biases) = controller.parameters();
            let (changed_weights, weight_peak) = differences(&initial.0, &weights);
            let (changed_biases, bias_peak) = differences(&initial.1, &biases);
            eprintln!(
                "{},{},{},{},{changed_weights},{weight_peak},{changed_biases},{bias_peak}",
                tick.id.generation, tick.id.cycle, reward.discovery, reward.response
            );
        }
        write(&mut stream, &output).await?;
    }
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
