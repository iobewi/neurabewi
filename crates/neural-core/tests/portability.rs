//! Regression tests for the storage and scalar numerical contracts.

use neural_core::synapse::Config;
use neural_core::{Network, Neuron, ONE, Source, Synapse, storage::Aligned};

fn config() -> Config {
    Config {
        recovery: 0,
        depletion: 0,
        retention: 0,
        eligibility_retention: 0,
        learning_rate: 0,
        consolidation_rate: 0,
        relaxation_rate: 0,
    }
}

#[test]
fn aligned_buffers() {
    let a = Aligned([0_i16; 9]);
    let b = Aligned([0_i32; 5]);
    assert_eq!(a.0.as_ptr() as usize % 16, 0);
    assert_eq!(b.0.as_ptr() as usize % 16, 0);
    assert_eq!(core::mem::align_of::<Aligned<[i16; 9]>>(), 16);
}

#[test]
fn nine_lanes_and_signed_truncation() {
    let neurons = [Neuron::new(0, 0, 0); 9];
    let synapses = core::array::from_fn(|i| Synapse::new(Source::Input(i), i, 16_384, config()));
    let mut net = Network::<9, 9, 9>::new(neurons, synapses).unwrap();
    let inputs = [-32_768, -3, -1, 0, 1, 3, 32_767, 10, -11];
    assert_eq!(
        net.tick(&inputs, &[0; 9], None),
        [-16_384, -1, 0, 0, 0, 1, 16_383, 5, -5]
    );
}

#[test]
fn signed_min_product_and_unsigned_unity() {
    let edge = Synapse::new(Source::Input(0), 0, i16::MIN, config());
    let mut net = Network::<1, 1, 1>::new([Neuron::new(ONE, 0, 0)], [edge]).unwrap();
    assert_eq!(net.tick(&[i16::MIN], &[0], None), [i16::MAX]);
    assert_eq!(net.synapses()[0].availability(), ONE);
}

#[test]
fn empty_population() {
    let mut net = Network::<0, 0, 0>::new([], []).unwrap();
    assert_eq!(net.tick(&[], &[], None), []);
}
