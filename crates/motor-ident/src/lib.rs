//! Sensor-domain identification primitives. No parent observations.
#![forbid(unsafe_code)]

/// Acquisition scheduling primitives.
pub mod acquisition;
/// Raw acquisition averaging primitives.
pub mod averaging;
/// Electrical primitives.
pub mod electrical;
/// Repeatable electrical excitation and acquisition protocols.
pub mod experiment;
/// Measurement primitives.
pub mod measurement;
/// Native-code noise adapter.
pub mod noise;
/// Deterministic population primitives.
pub mod population;
/// Replay primitives.
pub mod replay;
/// Score primitives.
pub mod score;
/// Raw-domain stabilization evidence.
pub mod stability;
/// Descriptive campaign statistics.
pub mod statistics;
