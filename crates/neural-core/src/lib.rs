#![no_std]
#![forbid(unsafe_code)]

//! Experimental recurrent neural core.
//! # Mandatory target contract
//! ESP32-P4 PIE/XespV portability is a non-negotiable architectural invariant.
//! Keep hot state SoA and 16-byte aligned, fixed-point, batch-oriented and tail-safe.
//! Preserve the scalar numerical contract across all future backends.
//! No target-specific instructions are enabled in this reference implementation.
mod math;
mod network;
pub mod neuron;
pub mod storage;
pub mod synapse;
pub(crate) use math::fixed::{scale, signal};
pub use network::Network;
pub use neuron::Neuron;
pub use synapse::Synapse;
pub const ONE: u16 = 32768;
pub type Signal = i16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Neuron(usize),
    Input(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidSource(usize),
    InvalidTarget(usize),
}
