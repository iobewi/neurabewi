//! Host adapter for the Embryo controller.

use crate::{
    contact::{Contact, Reward},
    reflex::Reflex,
    reward_baseline::RewardBaseline,
};

use neurabewi_link::{MAX_DUTY_PERCENT, Output, Tick};
use neural_core::{Network, Neuron, Signal, Source, Synapse, synapse};
const CHANNELS: usize = 6;
const INPUTS: usize = CHANNELS * 2;
const HIDDEN: usize = 6;
const OUTPUTS: usize = 2;
pub(crate) const NEURONS: usize = HIDDEN + OUTPUTS;
pub(crate) const EDGES: usize = INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN * OUTPUTS;
const DEAD_ZONE: u16 = 256;
const TONIC_NOISE: i16 = 1024;
const NOISE_SALT: u64 = 0xD1B5_4A32_D192_ED03;
const SYNAPSE: synapse::Config = synapse::Config {
    recovery: neural_core::ONE,
    depletion: 0,
    retention: 0,
    eligibility_retention: 0,
    learning_rate: 0,
    consolidation_rate: 0,
    relaxation_rate: 0,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Learning {
    Off,
    Probe,
    Enabled,
    TrainReflex,
    EvaluateReflex,
}

impl Learning {
    fn plastic(self) -> bool {
        matches!(self, Self::Enabled | Self::TrainReflex)
    }

    pub(crate) fn reflex(self) -> bool {
        matches!(self, Self::TrainReflex | Self::EvaluateReflex)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionLearning {
    Level,
    Perturbation,
}

const ACTION_NOISE_SALT: u64 = 0xA076_1D64_78BD_642F;

pub(crate) type Parameters = ([Signal; EDGES], [Signal; NEURONS]);

pub(crate) struct Embryo {
    network: Network<NEURONS, EDGES, INPUTS>,
    noise: Random,
    action_noise: Option<Random>,
    pub(crate) effective_action_windows: Option<u64>,
    learning: Learning,
    contact: Contact,
    pub(crate) reflex: Reflex,
    previous_duty: [i16; 2],
    pub(crate) reward_baseline: Option<RewardBaseline>,
}

impl Embryo {
    pub(crate) fn new(seed: u64, noise_seed: Option<u64>, learning: Learning) -> Self {
        let mut weights = Random(seed);
        let mut synapse_config = SYNAPSE;
        if learning.plastic() {
            synapse_config.learning_rate = if learning.reflex() { 128 } else { 64 };
            synapse_config.eligibility_retention = 28_672;
        }
        let neurons = std::array::from_fn(|i| {
            if i < HIDDEN {
                Neuron::new(28672, 30000, 2048)
            } else {
                Neuron::new(0, 0, 0)
            }
        });
        // Keep these three contiguous blocks in order: each edge consumes one
        // seeded weight draw. Within a block the second index varies fastest.
        let edges = std::array::from_fn(|index| {
            let input_edges = INPUTS * HIDDEN;
            let recurrent_edges = HIDDEN * HIDDEN;
            let (source, target, amplitude) = if index < input_edges {
                // Each input connects to all recurrent neurons.
                (Source::Input(index / HIDDEN), index % HIDDEN, 1024)
            } else if index < input_edges + recurrent_edges {
                // Each recurrent neuron connects to all recurrent neurons.
                let edge = index - input_edges;
                (Source::Neuron(edge / HIDDEN), edge % HIDDEN, 2048)
            } else {
                // Each output receives all recurrent neurons in index order.
                let edge = index - input_edges - recurrent_edges;
                (Source::Neuron(edge % HIDDEN), HIDDEN + edge / HIDDEN, 24576)
            };
            Synapse::new(source, target, weights.signed(amplitude), synapse_config)
        });
        let mut network = Network::new(neurons, edges).expect("fixed Embryo topology");
        if learning.plastic() {
            let gain = if learning.reflex() { 128 } else { 64 };
            network = network.with_bias_learning(gain, 24_576, 1_024);
        }
        Self {
            network,
            noise: Random(noise_seed.unwrap_or(seed ^ NOISE_SALT)),
            action_noise: None,
            effective_action_windows: None,
            learning,
            contact: Contact::default(),
            reflex: Reflex::default(),
            previous_duty: [0; 2],
            reward_baseline: None,
        }
    }

    pub(crate) fn with_action_noise(mut self, learning: Option<ActionLearning>) -> Self {
        self.action_noise = learning.map(|_| Random(self.noise.0 ^ ACTION_NOISE_SALT));
        self.effective_action_windows = learning
            .filter(|&mode| mode == ActionLearning::Perturbation)
            .map(|_| 0);
        self
    }

    pub(crate) fn with_parameters(mut self, parameters: Parameters) -> Self {
        self.network = self.network.with_parameters(parameters.0, parameters.1);
        self
    }

    pub(crate) fn with_post_delta_eligibility(mut self) -> Self {
        self.network = self.network.with_post_delta_eligibility();
        self
    }

    pub(crate) fn with_centered_reward(mut self) -> Self {
        self.reward_baseline = Some(RewardBaseline::default());
        self
    }

    pub(crate) fn tick(
        &mut self,
        tick: Tick,
        forced_reward: Option<Signal>,
    ) -> (Output, Reward, Signal) {
        let reward = match self.learning {
            Learning::Off => Reward::default(),
            Learning::Probe | Learning::Enabled => {
                self.contact.observe(tick.measurements, self.previous_duty)
            }
            Learning::TrainReflex | Learning::EvaluateReflex => Reward {
                discovery: 0,
                response: self.reflex.observe(
                    [tick.measurements[0], tick.measurements[1]],
                    self.previous_duty,
                ),
            },
        };
        let applied = forced_reward.unwrap_or_else(|| {
            let raw = reward.modulation();
            self.reward_baseline
                .as_mut()
                .map_or(raw, |baseline| baseline.center(raw))
        });
        if self.learning.plastic() {
            self.network.modulate(applied);
        }
        let inputs = encode(tick.measurements);
        let noise = std::array::from_fn(|i| {
            if i < HIDDEN {
                let x = self.noise.signed(TONIC_NOISE);
                // Inject a nonzero stimulus even when the draw lands on zero.
                if x == 0 { 1 } else { x }
            } else {
                self.action_noise
                    .as_mut()
                    .map_or(0, |rng| rng.signed(TONIC_NOISE))
            }
        });
        let outputs = if let Some(windows) = &mut self.effective_action_windows {
            let mut action_changed = false;
            let outputs =
                self.network
                    .tick_with_perturbation_credit(&inputs, &noise, |i, base, actual| {
                        let credit = perturbation_credit(i, base, actual);
                        action_changed |= i >= HIDDEN && credit != 0;
                        credit
                    });
            *windows += u64::from(action_changed);
            outputs
        } else {
            self.network.tick(&inputs, &noise, None)
        };
        let readout = [outputs[HIDDEN], outputs[HIDDEN + 1]];
        self.previous_duty = readout.map(duty);
        (
            Output {
                id: tick.id,
                inputs,
                state: std::array::from_fn(|i| outputs[i]),
                outputs: readout,
                duty: self.previous_duty,
            },
            reward,
            applied,
        )
    }

    pub(crate) fn parameters(&self) -> Parameters {
        (
            self.network.synapses().map(|edge| edge.weight()),
            self.network.biases(),
        )
    }
}

fn encode(channels: [Option<i32>; CHANNELS]) -> [Signal; INPUTS] {
    let zero = [0, 0, 0, 0, 4_100_000, 2500];
    let span = [900_000, 900_000, 5_000_000, 5_000_000, 5_000_000, 2500];
    std::array::from_fn(|i| {
        if i >= CHANNELS {
            return if channels[i - CHANNELS].is_some() {
                4096
            } else {
                0
            };
        }
        channels[i].map_or(0, |value| {
            let code = (i64::from(value) - zero[i]) * i64::from(neural_core::ONE) / span[i];
            i16::try_from(code.clamp(i64::from(i16::MIN), i64::from(i16::MAX))).unwrap()
        })
    })
}

fn duty(value: Signal) -> i16 {
    let magnitude = i32::from(value.unsigned_abs().saturating_sub(DEAD_ZONE));
    let magnitude =
        (magnitude * 100 / i32::from(neural_core::ONE)).min(i32::from(MAX_DUTY_PERCENT));
    i16::try_from(magnitude * i32::from(value.signum())).unwrap()
}

fn perturbation_credit(neuron: usize, base: Signal, actual: Signal) -> Signal {
    if neuron < HIDDEN {
        actual.saturating_sub(base)
    } else {
        // The duty difference is in -50..=50. 512 codes represent one percent.
        (duty(actual) - duty(base)) * 512
    }
}

/// `SplitMix64`. Integer wrapping keeps sequences independent of the host.
struct Random(u64);

impl Random {
    fn signed(&mut self, bound: i16) -> i16 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let width = 2 * u32::from(bound.unsigned_abs()) + 1;
        let sample = u32::try_from((z ^ (z >> 31)) >> 32).unwrap();
        i16::try_from(i32::try_from(sample % width).unwrap() - i32::from(bound)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_seed_is_independent_of_initial_parameters() {
        let seed = 42;
        let mut historical = Embryo::new(seed, None, Learning::Off);
        let mut matching = Embryo::new(seed, Some(seed ^ NOISE_SALT), Learning::Off);
        let mut different = Embryo::new(seed, Some(5), Learning::Off);
        assert_eq!(historical.parameters(), matching.parameters());
        assert_eq!(historical.parameters(), different.parameters());
        let next = |embryo: &mut Embryo| {
            core::array::from_fn::<_, 8, _>(|_| embryo.noise.signed(TONIC_NOISE))
        };
        let reference = next(&mut historical);
        assert_eq!(reference, next(&mut matching));
        assert_ne!(reference, next(&mut different));
        assert_eq!(
            next(&mut Embryo::new(seed, Some(5), Learning::Off)),
            next(&mut Embryo::new(0, Some(5), Learning::Off))
        );
    }

    #[test]
    fn encodes_available_zero_and_saturates_extremes() {
        assert_eq!(encode([None; CHANNELS]), [0; INPUTS]);
        let encoded = encode([Some(i32::MIN), Some(0), Some(i32::MAX), None, None, None]);
        assert_eq!(&encoded[..CHANNELS], &[i16::MIN, 0, i16::MAX, 0, 0, 0]);
        assert_eq!(&encoded[CHANNELS..], &[4096, 4096, 4096, 0, 0, 0]);
    }

    #[test]
    fn action_credit_respects_pwm_quantization_and_saturation() {
        assert_eq!(perturbation_credit(HIDDEN, 0, 256), 0);
        assert_eq!(perturbation_credit(HIDDEN, 500, 700), 512);
        assert_eq!(perturbation_credit(HIDDEN, -500, -700), -512);
        assert_eq!(perturbation_credit(HIDDEN, 20_000, i16::MAX), 0);
        assert_eq!(perturbation_credit(0, -500, 300), 800);
    }

    #[test]
    fn pwm_mapping_is_bounded_for_all_outputs_and_has_a_rest_region() {
        for value in i16::MIN..=i16::MAX {
            let percent = duty(value);
            assert!(percent.abs() <= MAX_DUTY_PERCENT);
            assert!(percent == 0 || percent.signum() == value.signum());
        }
        assert_eq!(duty(0), 0);
        assert_eq!(duty(i16::MIN), -25);
        assert_eq!(duty(i16::MAX), 25);
    }
}
