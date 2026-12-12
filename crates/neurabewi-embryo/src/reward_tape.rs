//! Offline replay of scalar rewards for timeline controls in reflex trials.

use crate::checkpoint;
use neural_core::Signal;
use std::io::{self, ErrorKind};

// Centering can subtract a baseline of the opposite sign.
const MAX_MODULATION: u16 = 16_384;

pub(crate) enum TapeOption {
    Record(String),
    Replay(String),
}

pub(crate) enum Tape {
    Off,
    Record { path: String, rewards: Vec<Signal> },
    Replay(Vec<Signal>),
}

impl Tape {
    pub(crate) fn open(option: Option<TapeOption>, windows: Option<u64>) -> io::Result<Self> {
        match option {
            None => Ok(Self::Off),
            Some(TapeOption::Record(path)) => {
                checkpoint::require_new_path(&path, "reward trace")?;
                Ok(Self::Record {
                    path,
                    rewards: Vec::new(),
                })
            }
            Some(TapeOption::Replay(path)) => {
                let rewards: Vec<Signal> = serde_json::from_slice(&std::fs::read(path)?)?;
                if u64::try_from(rewards.len()).ok() != windows
                    || rewards.iter().any(|r| r.unsigned_abs() > MAX_MODULATION)
                {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "invalid reflex reward sequence length or value",
                    ));
                }
                Ok(Self::Replay(rewards))
            }
        }
    }

    pub(crate) fn reward(&self, tick: u64) -> io::Result<Option<Signal>> {
        match self {
            Self::Replay(rewards) => usize::try_from(tick)
                .ok()
                .and_then(|i| rewards.get(i).copied())
                .map(Some)
                .ok_or_else(|| {
                    io::Error::new(ErrorKind::UnexpectedEof, "reward sequence exhausted")
                }),
            Self::Off | Self::Record { .. } => Ok(None),
        }
    }

    pub(crate) fn record(&mut self, reward: Signal) {
        if let Self::Record { rewards, .. } = self {
            rewards.push(reward);
        }
    }

    pub(crate) fn finish(self) -> io::Result<()> {
        if let Self::Record { path, rewards } = self {
            checkpoint::write_new_json(&path, &rewards)?;
        }
        Ok(())
    }
}
