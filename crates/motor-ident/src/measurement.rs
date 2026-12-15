//! Shared raw acquisition contract for virtual and physical sources.

use hw_ads1115::Conversion;
use stepper_sim::bench::{ChildCommand, ChildFrame, Reading};

/// All allowed measurements; no mechanical ground truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Raw SAR channels and their acquisition metadata.
    pub sar: ChildFrame,
    /// Raw differential ADS channels, including conversion tickets.
    pub phase: [Reading<Conversion>; 2],
}

/// One command and the measurement snapshot after its execution.
#[derive(Clone, Copy, Debug)]
pub struct Record {
    /// Command application time, in nanoseconds.
    pub start_ns: u64,
    /// Applied bridge excitation.
    pub command: ChildCommand,
    /// Published measurements after the command interval.
    pub frame: Frame,
}

/// A source exposes measurements, not the underlying plant.
pub trait Source {
    /// Source-specific failure.
    type Error;

    /// Apply one command interval and return the resulting publications.
    ///
    /// # Errors
    /// Acquisition, timing or safety failure.
    fn advance(&mut self, command: ChildCommand) -> Result<Record, Self::Error>;
}
