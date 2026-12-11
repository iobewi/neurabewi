//! Host adapter for a first Embryo experiment with frozen weights.

use neurabewi_link::{MAX_DUTY_PERCENT, Output, Tick};
use neural_core::{Network, Neuron, Signal, Source, Synapse, synapse};
const CHANNELS: usize = 6;
const INPUTS: usize = CHANNELS * 2;
const HIDDEN: usize = 6;
const OUTPUTS: usize = 2;
const NEURONS: usize = HIDDEN + OUTPUTS;
const EDGES: usize = INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN * OUTPUTS;
const DEAD_ZONE: u16 = 256;
const TONIC_NOISE: i16 = 1024;
const SYNAPSE: synapse::Config = synapse::Config {
    recovery: neural_core::ONE,
    depletion: 0,
    retention: 0,
    eligibility_retention: 0,
    learning_rate: 0,
    consolidation_rate: 0,
    relaxation_rate: 0,
};

pub(crate) struct Embryo {
    network: Network<NEURONS, EDGES, INPUTS>,
    noise: Random,
}

impl Embryo {
    pub(crate) fn new(seed: u64) -> Self {
        let mut weights = Random(seed);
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
            Synapse::new(source, target, weights.signed(amplitude), SYNAPSE)
        });
        Self {
            network: Network::new(neurons, edges).expect("fixed Embryo topology"),
            noise: Random(seed ^ 0xD1B5_4A32_D192_ED03),
        }
    }

    pub(crate) fn tick(&mut self, tick: Tick) -> Output {
        let inputs = encode(tick.measurements);
        let noise = std::array::from_fn(|i| {
            if i < HIDDEN {
                let x = self.noise.signed(TONIC_NOISE);
                // Inject a nonzero stimulus even when the draw lands on zero.
                if x == 0 { 1 } else { x }
            } else {
                0
            }
        });
        let outputs = self.network.tick(&inputs, &noise, None);
        let readout = [outputs[HIDDEN], outputs[HIDDEN + 1]];
        Output {
            id: tick.id,
            inputs,
            state: std::array::from_fn(|i| outputs[i]),
            outputs: readout,
            duty: readout.map(duty),
        }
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
    fn encodes_available_zero_and_saturates_extremes() {
        assert_eq!(encode([None; CHANNELS]), [0; INPUTS]);
        let encoded = encode([Some(i32::MIN), Some(0), Some(i32::MAX), None, None, None]);
        assert_eq!(&encoded[..CHANNELS], &[i16::MIN, 0, i16::MAX, 0, 0, 0]);
        assert_eq!(&encoded[CHANNELS..], &[4096, 4096, 4096, 0, 0, 0]);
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
