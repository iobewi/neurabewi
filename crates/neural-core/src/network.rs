//! Routing is deliberately separate from contiguous arithmetic kernels.
//! Mandatory: no backend-specific arithmetic or per-edge virtual dispatch here.
use crate::{
    math::scalar,
    storage::{Aligned, Neurons, Synapses},
    Error, Neuron, Signal, Source, Synapse,
};

pub struct Network<const N: usize, const S: usize, const I: usize> {
    neurons: Neurons<N>,
    synapses: Synapses<S>,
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
        Ok(Self {
            neurons: Neurons::new(neurons),
            synapses: Synapses::new(synapses),
        })
    }

    /// Diagnostic snapshots, not the live hot-path layout.
    pub fn neurons(&self) -> [Neuron; N] {
        core::array::from_fn(|i| self.neurons.snapshot(i))
    }
    pub fn synapses(&self) -> [Synapse; S] {
        core::array::from_fn(|i| self.synapses.snapshot(i))
    }

    /// All recurrent edges read the previous tick. None freezes learning and balance.
    pub fn tick(
        &mut self,
        inputs: &[Signal; I],
        endogenous: &[Signal; N],
        modulation: Option<Signal>,
    ) -> [Signal; N] {
        let pre = Aligned(core::array::from_fn(|i| match self.synapses.source.0[i] {
            Source::Neuron(j) => self.neurons.output.0[j],
            Source::Input(j) => inputs[j],
        }));
        scalar::transmit(&mut self.synapses, &pre.0);
        // Keep exact wide routing accumulation; do not saturate individual i32 sums.
        let mut sums = [0_i64; N];
        for i in 0..S {
            let target = self.synapses.target.0[i];
            sums[target] = sums[target].saturating_add(i64::from(self.synapses.transmission.0[i]));
        }
        let drive = Aligned(core::array::from_fn(|i| {
            (sums[i].clamp(-262144, 262144) + i64::from(endogenous[i])) as i32
        }));
        scalar::advance(&mut self.neurons, &drive.0);
        let post = Aligned(core::array::from_fn(|i| {
            self.neurons.output.0[self.synapses.target.0[i]]
        }));
        scalar::observe(&mut self.synapses, &post.0);
        if let Some(m) = modulation {
            scalar::learn(&mut self.synapses, m);
        }
        self.neurons.output.0
    }
}
