//! Reproducible open-loop electrical excitation sequences.

use crate::measurement::{Record, Source};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use stepper_sim::bench::ChildCommand;

/// Separate acquisitions for fitting and checking a replay on different commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    /// Long single-phase steps in paired directions, with coast intervals.
    Calibration,
    /// Shorter steps with reversed polarities and a different phase order.
    Validation,
}

const COAST: ChildCommand = ChildCommand {
    a: Excitation::Coast,
    b: Excitation::Coast,
};

const fn pwm(direction: Direction, duty: u16) -> Excitation {
    Excitation::Pwm {
        direction,
        decay: Decay::Slow,
        duty: Duty(duty),
    }
}

impl Protocol {
    /// Execute on a fresh source, preserving the original publications and their timestamps.
    /// Durations are expressed in PWM cycles of the source.
    ///
    /// # Errors
    /// The first acquisition, timing or limit failure aborts the acquisition.
    pub fn capture<S: Source>(self, source: &mut S) -> Result<Vec<Record>, S::Error> {
        let blocks = match self {
            Self::Calibration => [
                (24, COAST),
                (
                    192,
                    ChildCommand {
                        a: pwm(Direction::Forward, 8_192),
                        ..COAST
                    },
                ),
                (64, COAST),
                (
                    192,
                    ChildCommand {
                        b: pwm(Direction::Reverse, 12_288),
                        ..COAST
                    },
                ),
                (64, COAST),
            ],
            Self::Validation => [
                (36, COAST),
                (
                    112,
                    ChildCommand {
                        b: pwm(Direction::Forward, 14_336),
                        ..COAST
                    },
                ),
                (32, COAST),
                (
                    144,
                    ChildCommand {
                        a: pwm(Direction::Reverse, 10_240),
                        ..COAST
                    },
                ),
                (64, COAST),
            ],
        };
        let mut records = Vec::with_capacity(blocks.iter().map(|(cycles, _)| cycles).sum());
        for (cycles, command) in blocks {
            for _ in 0..cycles {
                records.push(source.advance(command)?);
            }
        }
        Ok(records)
    }
}
