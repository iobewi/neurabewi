//! Mandatory ESP32-P4 PIE/`XespV` portability contract.
//! Hot state MUST remain contiguous SoA, independently 16-byte aligned.
//! Do not embed per-lane pointers or mix topology with arithmetic buffers.
//! Scalar kernels are the numerical reference; any accelerated backend must
//! preserve truncation, saturation, update order and arbitrary-length tails.
use crate::synapse::Config;
use crate::{Neuron, Signal, Source, Synapse};

/// A value with alignment of at least 16 bytes.
#[repr(C, align(16))]
pub struct Aligned<T>(pub T);

pub(crate) struct Neurons<const N: usize> {
    pub potential: Aligned<[i32; N]>,
    pub activity: Aligned<[u16; N]>,
    pub output: Aligned<[Signal; N]>,
    pub retention: Aligned<[u16; N]>,
    pub activity_retention: Aligned<[u16; N]>,
    pub adaptation_gain: Aligned<[u16; N]>,
}
impl<const N: usize> Neurons<N> {
    pub fn new(items: [Neuron; N]) -> Self {
        Self {
            potential: Aligned(core::array::from_fn(|i| items[i].potential)),
            activity: Aligned(core::array::from_fn(|i| items[i].activity)),
            output: Aligned(core::array::from_fn(|i| items[i].output)),
            retention: Aligned(core::array::from_fn(|i| items[i].retention)),
            activity_retention: Aligned(core::array::from_fn(|i| items[i].activity_retention)),
            adaptation_gain: Aligned(core::array::from_fn(|i| items[i].adaptation_gain)),
        }
    }
    pub fn snapshot(&self, i: usize) -> Neuron {
        Neuron {
            potential: self.potential.0[i],
            activity: self.activity.0[i],
            output: self.output.0[i],
            retention: self.retention.0[i],
            activity_retention: self.activity_retention.0[i],
            adaptation_gain: self.adaptation_gain.0[i],
        }
    }
}

pub(crate) struct Synapses<const S: usize> {
    pub source: Aligned<[Source; S]>,
    pub target: Aligned<[usize; S]>,
    pub weight: Aligned<[Signal; S]>,
    pub balance: Aligned<[u16; S]>,
    pub availability: Aligned<[u16; S]>,
    pub transmission: Aligned<[Signal; S]>,
    pub eligibility: Aligned<[i32; S]>,
    pub pre: Aligned<[Signal; S]>,
    pub residual: Aligned<[i128; S]>,
    pub recovery: Aligned<[u16; S]>,
    pub depletion: Aligned<[u16; S]>,
    pub retention: Aligned<[u16; S]>,
    pub eligibility_retention: Aligned<[u16; S]>,
    pub learning_rate: Aligned<[u16; S]>,
    pub consolidation_rate: Aligned<[u16; S]>,
    pub relaxation_rate: Aligned<[u16; S]>,
}
impl<const S: usize> Synapses<S> {
    pub fn new(items: [Synapse; S]) -> Self {
        Self {
            source: Aligned(core::array::from_fn(|i| items[i].source)),
            target: Aligned(core::array::from_fn(|i| items[i].target)),
            weight: Aligned(core::array::from_fn(|i| items[i].weight)),
            balance: Aligned(core::array::from_fn(|i| items[i].balance)),
            availability: Aligned(core::array::from_fn(|i| items[i].availability)),
            transmission: Aligned(core::array::from_fn(|i| items[i].transmission)),
            eligibility: Aligned(core::array::from_fn(|i| items[i].eligibility)),
            pre: Aligned(core::array::from_fn(|i| items[i].pre)),
            residual: Aligned(core::array::from_fn(|i| items[i].residual)),
            recovery: Aligned(core::array::from_fn(|i| items[i].config.recovery)),
            depletion: Aligned(core::array::from_fn(|i| items[i].config.depletion)),
            retention: Aligned(core::array::from_fn(|i| items[i].config.retention)),
            eligibility_retention: Aligned(core::array::from_fn(|i| {
                items[i].config.eligibility_retention
            })),
            learning_rate: Aligned(core::array::from_fn(|i| items[i].config.learning_rate)),
            consolidation_rate: Aligned(core::array::from_fn(|i| {
                items[i].config.consolidation_rate
            })),
            relaxation_rate: Aligned(core::array::from_fn(|i| items[i].config.relaxation_rate)),
        }
    }
    pub fn snapshot(&self, i: usize) -> Synapse {
        Synapse {
            source: self.source.0[i],
            target: self.target.0[i],
            weight: self.weight.0[i],
            balance: self.balance.0[i],
            availability: self.availability.0[i],
            transmission: self.transmission.0[i],
            eligibility: self.eligibility.0[i],
            pre: self.pre.0[i],
            residual: self.residual.0[i],
            config: Config {
                recovery: self.recovery.0[i],
                depletion: self.depletion.0[i],
                retention: self.retention.0[i],
                eligibility_retention: self.eligibility_retention.0[i],
                learning_rate: self.learning_rate.0[i],
                consolidation_rate: self.consolidation_rate.0[i],
                relaxation_rate: self.relaxation_rate.0[i],
            },
        }
    }
}
