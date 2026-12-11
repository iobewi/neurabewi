//! Routing is deliberately separate from contiguous arithmetic kernels.
//! Mandatory: no backend-specific arithmetic or per-edge virtual dispatch here.
use crate::{
    Error, Neuron, Signal, Source, Synapse,
    math::scalar,
    storage::{Aligned, Neurons, Synapses},
};

/// A fixed-size network with `N` neurons, `S` synapses and `I` external inputs.
pub struct Network<const N: usize, const S: usize, const I: usize> {
    neurons: Neurons<N>,
    synapses: Synapses<S>,
}

impl<const N: usize, const S: usize, const I: usize> Network<N, S, I> {
    /// Initialize a network and validate all synaptic indices.
    ///
    /// # Errors
    /// Returns an error identifying the first synapse with an invalid endpoint.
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

    /// Return diagnostic snapshots of the neurons.
    #[must_use]
    pub fn neurons(&self) -> [Neuron; N] {
        core::array::from_fn(|i| self.neurons.snapshot(i))
    }
    /// Return diagnostic snapshots of the synapses.
    #[must_use]
    pub fn synapses(&self) -> [Synapse; S] {
        core::array::from_fn(|i| self.synapses.snapshot(i))
    }

    /// Advance the network and return the new neuron outputs.
    /// All recurrent edges read the previous tick. `None` freezes learning and balance.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped drive plus i16 stimulus fits i32"
    )]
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
        for (&target, &transmission) in self
            .synapses
            .target
            .0
            .iter()
            .zip(&self.synapses.transmission.0)
        {
            sums[target] = sums[target].saturating_add(i64::from(transmission));
        }
        let drive = Aligned(core::array::from_fn(|i| {
            (sums[i].clamp(-262_144, 262_144) + i64::from(endogenous[i])) as i32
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
