//! Sensor-domain identification primitives. No parent observations.
#![forbid(unsafe_code)]

/// Electrical primitives.
pub mod electrical;
/// Repeatable electrical excitation and acquisition protocols.
pub mod experiment;
/// Measurement primitives.
pub mod measurement;
/// Replay primitives.
pub mod replay;
/// Score primitives.
pub mod score;

/// Deterministic population primitives.
pub mod population;
/// Native-code noise adapter.
pub mod noise;
/// Descriptive campaign statistics.
pub mod statistics;
