//! Routing is deliberately separate from contiguous arithmetic kernels.
//! Mandatory: no backend-specific arithmetic or per-edge virtual dispatch here.
use crate::{
    Error, Neuron, ONE, Signal, Source, Synapse,
    math::scalar,
    scale, signal,
    storage::{Aligned, Neurons, Synapses},
};

/// A fixed-size network with `N` neurons, `S` synapses and `I` external inputs.
pub struct Network<const N: usize, const S: usize, const I: usize> {
    neurons: Neurons<N>,
    synapses: Synapses<S>,
    bias: Aligned<[Signal; N]>,
    bias_trace: Aligned<[Signal; N]>,
    bias_residual: Aligned<[i64; N]>,
    bias_rate: u16,
    bias_retention: u16,
    bias_limit: i64,
    post_delta_eligibility: bool,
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
            bias: Aligned([0; N]),
            bias_trace: Aligned([0; N]),
            bias_residual: Aligned([0; N]),
            bias_rate: 0,
            bias_retention: 0,
            bias_limit: 0,
            post_delta_eligibility: false,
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

    /// Trace the correlation with the change in the target output, instead of
    /// its level. The signed difference saturates to the signal range.
    /// The rule affects synaptic eligibility only.
    #[must_use]
    pub fn with_post_delta_eligibility(mut self) -> Self {
        self.post_delta_eligibility = true;
        self
    }

    /// Install weights and biases on a newly constructed network.
    /// The caller can build a fresh network to evaluate parameters with cleared
    /// activity, traces and residuals. Use zero learning rates to freeze them.
    #[must_use]
    pub fn with_parameters(mut self, weights: [Signal; S], biases: [Signal; N]) -> Self {
        self.synapses.weight.0 = weights;
        self.bias.0 = biases;
        self
    }

    /// Enable reward-modulated per-neuron biases with Q15 learning and trace rates.
    /// The absolute bias is bounded by the supplied limit in signal codes.
    #[must_use]
    pub fn with_bias_learning(mut self, learning_rate: u16, retention: u16, limit: u16) -> Self {
        self.bias_rate = learning_rate.min(ONE);
        self.bias_retention = retention.min(ONE);
        self.bias_limit = i64::from(limit.min(ONE - 1));
        self
    }

    /// Return one learned bias per neuron, in signed Q15 drive codes.
    #[must_use]
    pub fn biases(&self) -> [Signal; N] {
        self.bias.0
    }

    /// Apply a signed reward to traces from completed ticks before processing
    /// the next observation. Zero reward leaves weights, biases and balance intact.
    pub fn modulate(&mut self, reward: Signal) {
        if reward != 0 {
            scalar::learn(&mut self.synapses, reward);
            self.learn_biases(reward);
        }
    }

    fn learn_biases(&mut self, reward: Signal) {
        if self.bias_rate == 0 || reward == 0 {
            return;
        }
        let denom = i64::from(ONE).pow(2);
        for i in 0..N {
            let total =
                i64::from(self.bias_trace.0[i]) * i64::from(reward) * i64::from(self.bias_rate)
                    + self.bias_residual.0[i];
            let proposed = i64::from(self.bias.0[i]) + total / denom;
            let bounded = proposed.clamp(-self.bias_limit, self.bias_limit);
            self.bias.0[i] = signal(bounded);
            self.bias_residual.0[i] = if proposed == bounded {
                total % denom
            } else {
                0
            };
        }
    }

    /// Advance the network and return the new neuron outputs.
    /// All recurrent edges read the previous tick. `None` freezes learning and balance.
    pub fn tick(
        &mut self,
        inputs: &[Signal; I],
        endogenous: &[Signal; N],
        modulation: Option<Signal>,
    ) -> [Signal; N] {
        self.tick_inner(
            inputs,
            endogenous,
            modulation,
            None::<fn(usize, Signal, Signal) -> Signal>,
        )
    }

    /// Advance with exploration and trace its immediate effect on each neuron.
    /// The callback receives the neuron index, its output without the current
    /// exploration drive, and its actual output. Its signed result supplies both
    /// synaptic and bias eligibility. The caller applies reward on a later tick.
    pub fn tick_with_perturbation_credit(
        &mut self,
        inputs: &[Signal; I],
        exploration: &[Signal; N],
        credit: impl FnMut(usize, Signal, Signal) -> Signal,
    ) -> [Signal; N] {
        self.tick_inner(inputs, exploration, None, Some(credit))
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped drive plus i16 bias fits i32"
    )]
    fn tick_inner(
        &mut self,
        inputs: &[Signal; I],
        endogenous: &[Signal; N],
        modulation: Option<Signal>,
        credit: Option<impl FnMut(usize, Signal, Signal) -> Signal>,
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
        let base: [i32; N] = core::array::from_fn(|i| {
            (sums[i].clamp(-262_144, 262_144) + i64::from(self.bias.0[i])) as i32
        });
        let drive = Aligned(core::array::from_fn(|i| base[i] + i32::from(endogenous[i])));
        let reference: Option<[Signal; N]> = credit
            .as_ref()
            .map(|_| core::array::from_fn(|i| scalar::reference_output(&self.neurons, i, base[i])));
        let before = self.post_delta_eligibility.then_some(self.neurons.output.0);
        scalar::advance(&mut self.neurons, &drive.0);
        let perturbation_credit: Option<[Signal; N]> =
            reference.zip(credit).map(|(old, mut credit)| {
                core::array::from_fn(|i| credit(i, old[i], self.neurons.output.0[i]))
            });
        let post = Aligned(core::array::from_fn(|i| {
            let target = self.synapses.target.0[i];
            let after = self.neurons.output.0[target];
            if let Some(credit) = &perturbation_credit {
                credit[target]
            } else {
                before
                    .as_ref()
                    .map_or(after, |old| after.saturating_sub(old[target]))
            }
        }));
        scalar::observe(&mut self.synapses, &post.0);
        if self.bias_rate != 0 {
            let bias_input = perturbation_credit.unwrap_or(self.neurons.output.0);
            for (trace, output) in self.bias_trace.0.iter_mut().zip(bias_input) {
                *trace = signal(
                    scale(i64::from(*trace), self.bias_retention)
                        + scale(i64::from(output), ONE - self.bias_retention),
                );
            }
        }
        if let Some(m) = modulation {
            scalar::learn(&mut self.synapses, m);
            self.learn_biases(m);
        }
        self.neurons.output.0
    }
}
