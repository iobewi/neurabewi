#![no_std]
#![forbid(unsafe_code)]

//! Experimental recurrent neural core.
//! # Mandatory target contract
//! ESP32-P4 PIE/`XespV` portability is a non-negotiable architectural invariant.
//! Keep hot state `SoA` and 16-byte aligned, fixed-point, batch-oriented and tail-safe.
//! Preserve the scalar numerical contract across all future backends.
//! No target-specific instructions are enabled in this reference implementation.
mod math;
mod network;
/// Individual neuron state and updates.
pub mod neuron;
/// Aligned storage primitives for the scalar and vector backends.
pub mod storage;
/// Synapse state and Q15 configuration.
pub mod synapse;
pub(crate) use math::fixed::{scale, signal};
pub use network::Network;
pub use neuron::Neuron;
pub use synapse::Synapse;
/// Unity in unsigned Q15.
pub const ONE: u16 = 32_768;

/// Signed Q15 signal or weight.
pub type Signal = i16;

/// Origin of a synaptic signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Index of a neuron whose previous output is read.
    Neuron(usize),
    /// Index of an external input for the current tick.
    Input(usize),
}
/// Invalid topology found while constructing a network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Synapse index with a source outside the configured inputs or neurons.
    InvalidSource(usize),
    /// Synapse index with a target outside the configured neurons.
    InvalidTarget(usize),
}
