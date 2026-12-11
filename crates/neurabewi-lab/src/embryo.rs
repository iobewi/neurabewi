//! Host adapter for a first Embryo experiment with frozen weights.

use crate::{Mode, Phase};
use hw_ntc::Temperature;
use neural_core::{Network, Neuron, Signal, Source, Synapse, synapse};
use serde::Serialize;
use stepper_sim::bench::{ChildFrame, Quality, Reading};

pub(crate) const TICK_CYCLES: u64 = 19;
const CHANNELS: usize = 6;
const INPUTS: usize = CHANNELS * 2;
const HIDDEN: usize = 6;
const OUTPUTS: usize = 2;
const NEURONS: usize = HIDDEN + OUTPUTS;
const EDGES: usize = INPUTS * HIDDEN + HIDDEN * HIDDEN + HIDDEN * OUTPUTS;
const MAX_DUTY_PERCENT: i32 = 25;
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

/// One observer snapshot of the last neural tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Activity {
    pub(crate) seed: u64,
    pub(crate) tick: u64,
    pub(crate) input_time_ns: u64,
    pub(crate) inputs: [Signal; INPUTS],
    pub(crate) state: [Signal; HIDDEN],
    pub(crate) outputs: [Signal; OUTPUTS],
    pub(crate) phases: [Phase; OUTPUTS],
}

pub(crate) struct Embryo {
    network: Network<NEURONS, EDGES, INPUTS>,
    noise: Random,
    pub(crate) activity: Activity,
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
            activity: Activity {
                seed,
                tick: 0,
                input_time_ns: 0,
                inputs: [0; INPUTS],
                state: [0; HIDDEN],
                outputs: [0; OUTPUTS],
                phases: [Phase::COAST; OUTPUTS],
            },
        }
    }

    pub(crate) fn tick(&mut self, frame: &ChildFrame) {
        let inputs = encode(frame);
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
        self.activity = Activity {
            tick: self.activity.tick + 1,
            input_time_ns: frame.now,
            inputs,
            state: std::array::from_fn(|i| outputs[i]),
            outputs: readout,
            phases: readout.map(phase),
            ..self.activity
        };
    }
}

fn encode(frame: &ChildFrame) -> [Signal; INPUTS] {
    let now = frame.now;
    let channels = [
        fresh(frame.current[0], now).map(|s| s.current.ua),
        fresh(frame.current[1], now).map(|s| s.current.ua),
        fresh(frame.voltage[0], now).map(|s| s.phase_uv),
        fresh(frame.voltage[1], now).map(|s| s.phase_uv),
        fresh(frame.bus, now).map(|s| s.bus_uv),
        fresh(frame.temperature, now).and_then(|s| match s.temperature {
            Ok(Temperature::Centi(value)) => Some(value),
            _ => None,
        }),
    ];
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

fn fresh<T>(reading: Reading<T>, now: u64) -> Option<T> {
    let observation = reading.observation?;
    if reading.quality != Quality::Fresh || observation.age(now).is_none() {
        return None;
    }
    observation.value.ok()
}

fn phase(value: Signal) -> Phase {
    let magnitude = i32::from(value.unsigned_abs().saturating_sub(DEAD_ZONE));
    let magnitude = (magnitude * 100 / i32::from(neural_core::ONE)).min(MAX_DUTY_PERCENT);
    if magnitude == 0 {
        return Phase::COAST;
    }
    Phase {
        duty: i16::try_from(magnitude * i32::from(value.signum())).unwrap(),
        mode: Mode::Slow,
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
    use crate::Session;

    #[test]
    fn encodes_only_fresh_published_values_and_marks_valid_zero() {
        let mut lab = Session::new();
        assert_eq!(encode(&lab.bench.child_frame()), [0; INPUTS]);
        lab.advance_cycle().unwrap();
        let mut frame = lab.bench.child_frame();
        let nominal = encode(&frame);
        assert!(nominal[..2].iter().all(|v| v.abs() < 64));
        assert_eq!(&nominal[6..], &[4096, 4096, 0, 0, 4096, 4096]);

        let a = frame.current[0].observation.as_mut().unwrap();
        a.value.as_mut().unwrap().current.ua = i32::MIN;
        assert_eq!(encode(&frame)[0], i16::MIN);
        frame.current[0].quality = Quality::Stale;
        frame.current[1].quality = Quality::Invalid;
        frame.bus.observation.as_mut().unwrap().t_available = frame.now + 1;
        let unavailable = encode(&frame);
        for i in [0, 1, 4] {
            assert_eq!(unavailable[i], 0);
            assert_eq!(unavailable[CHANNELS + i], 0);
        }
    }

    #[test]
    fn pwm_mapping_is_bounded_for_all_outputs_and_has_a_rest_region() {
        for v in i16::MIN..=i16::MAX {
            let p = phase(v);
            assert!(i32::from(p.duty.abs()) <= MAX_DUTY_PERCENT);
            if p.mode == Mode::Coast {
                assert_eq!(p.duty, 0);
            } else {
                assert_eq!(p.mode, Mode::Slow);
                assert_eq!(p.duty.signum(), v.signum());
            }
        }
        assert_eq!(phase(0), Phase::COAST);
        assert_eq!(phase(i16::MIN).duty, -25);
        assert_eq!(phase(i16::MAX).duty, 25);
    }
}
