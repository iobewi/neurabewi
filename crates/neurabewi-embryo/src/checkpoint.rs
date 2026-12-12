//! Versioned storage of learned parameters without runtime activity or traces.

use crate::embryo::Parameters;
use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind, Write};

const FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    version: u32,
    seed: u64,
    weights: Vec<i16>,
    biases: Vec<i16>,
}

pub(crate) fn load(path: &str, seed: u64) -> io::Result<Parameters> {
    let saved: Checkpoint = serde_json::from_slice(&std::fs::read(path)?)?;
    if saved.version != FORMAT_VERSION || saved.seed != seed {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "checkpoint version or seed mismatch",
        ));
    }
    let invalid_shape = |_| io::Error::new(ErrorKind::InvalidData, "checkpoint topology mismatch");
    let weights = saved.weights.try_into().map_err(invalid_shape)?;
    let biases = saved.biases.try_into().map_err(invalid_shape)?;
    Ok((weights, biases))
}

pub(crate) fn save(path: &str, seed: u64, parameters: Parameters) -> io::Result<()> {
    let checkpoint = Checkpoint {
        version: FORMAT_VERSION,
        seed,
        weights: parameters.0.to_vec(),
        biases: parameters.1.to_vec(),
    };
    let bytes = serde_json::to_vec(&checkpoint)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    if let Err(error) = file.write_all(&bytes) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}
