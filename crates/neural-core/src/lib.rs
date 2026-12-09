#![no_std]
#![forbid(unsafe_code)]

//! Experimental scalar recurrent network, with a deterministic two-phase tick.
pub mod neuron;
pub mod synapse;

pub use neuron::Neuron;
pub use synapse::Synapse;

/// Signed Q15 signals; unsigned coefficients use 32768 as unity.
pub const ONE: u16 = 32768;
pub type Signal = i16;

pub(crate) fn scale(x: i64, coefficient: u16) -> i64 {
    x * i64::from(coefficient.min(ONE)) / i64::from(ONE)
}

pub(crate) fn signal(x: i64) -> Signal {
    x.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as Signal
}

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

/// Fixed capacity, no allocation, parallel edges allowed.
pub struct Network<const N: usize, const S: usize, const I: usize> {
    neurons: [Neuron; N],
    synapses: [Synapse; S],
}

impl<const N: usize, const S: usize, const I: usize> Network<N, S, I> {
    pub fn new(neurons: [Neuron; N], synapses: [Synapse; S]) -> Result<Self, Error> {
        for (index, edge) in synapses.iter().enumerate() {
            if edge.target() >= N {
                return Err(Error::InvalidTarget(index));
            }
            if match edge.source() {
                Source::Neuron(id) => id >= N,
                Source::Input(id) => id >= I,
            } {
                return Err(Error::InvalidSource(index));
            }
        }
        Ok(Self { neurons, synapses })
    }

    pub fn neurons(&self) -> &[Neuron; N] {
        &self.neurons
    }

    pub fn synapses(&self) -> &[Synapse; S] {
        &self.synapses
    }

    /// All recurrent edges read the previous tick, independent of edge order.
    /// Endogenous drive is supplied by the caller; zero is a valid drive.
    /// None freezes weights and consolidation, but not short-term dynamics.
    pub fn tick(
        &mut self,
        inputs: &[Signal; I],
        endogenous: &[Signal; N],
        modulation: Option<Signal>,
    ) -> [Signal; N] {
        let previous: [Signal; N] = core::array::from_fn(|i| self.neurons[i].output());
        let mut sums = [0_i64; N];
        for edge in &mut self.synapses {
            let pre = match edge.source() {
                Source::Neuron(i) => previous[i],
                Source::Input(i) => inputs[i],
            };
            let target = edge.target();
            sums[target] = sums[target].saturating_add(i64::from(edge.transmit(pre)));
        }
        let outputs = core::array::from_fn(|i| {
            self.neurons[i].advance(sums[i].clamp(-262144, 262144) + i64::from(endogenous[i]))
        });
        for edge in &mut self.synapses {
            edge.observe(outputs[edge.target()]);
            if let Some(m) = modulation {
                edge.learn(m);
            }
        }
        outputs
    }
}
