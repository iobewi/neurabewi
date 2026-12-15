//! Sensor-domain identification primitives. No parent observations.
#![forbid(unsafe_code)]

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
/// Descriptive campaign statistics.
pub mod statistics;
