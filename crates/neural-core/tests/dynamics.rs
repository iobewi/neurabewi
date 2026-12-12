//! Regression tests for the scalar network dynamics.

use neural_core::{Error, Network, ONE, Source, Synapse, neuron::Neuron, synapse::Config};

fn config() -> Config {
    Config {
        recovery: 1024,
        depletion: 8192,
        retention: 0,
        eligibility_retention: 16_384,
        learning_rate: 256,
        consolidation_rate: 512,
        relaxation_rate: 16,
    }
}

fn neuron() -> Neuron {
    Neuron::new(0, 16_384, 0)
}

#[test]
fn signed_input_and_recovery() {
    let mut n = Neuron::new(16_384, 16_384, 0);
    assert_eq!(n.advance(-16_000), -16_000);
    assert_eq!(n.advance(0), -8000);
    assert_eq!(n.advance(0), -4000);
}

#[test]
fn bounded_extremes() {
    let mut n = Neuron::new(ONE, 0, ONE);
    for _ in 0..100 {
        n.advance(i64::MAX);
    }
    assert_eq!(n.potential(), 262_144);
    assert!(n.activity() <= ONE);
}

#[test]
fn invalid_topology_rejected() {
    let edge = Synapse::new(Source::Neuron(1), 0, 16_384, config());
    assert!(matches!(
        Network::<1, 1, 0>::new([neuron()], [edge]),
        Err(Error::InvalidSource(0))
    ));
    let edge = Synapse::new(Source::Neuron(0), 1, 16_384, config());
    assert!(matches!(
        Network::<1, 1, 0>::new([neuron()], [edge]),
        Err(Error::InvalidTarget(0))
    ));
}

#[test]
fn recurrent_edges_read_previous_tick() {
    let mut c = config();
    c.depletion = 0;
    let edges = [
        Synapse::new(Source::Input(0), 0, 16_384, c),
        Synapse::new(Source::Neuron(0), 1, 16_384, c),
    ];
    let mut net = Network::<2, 2, 1>::new([neuron(); 2], edges).unwrap();
    assert_eq!(net.tick(&[16_000], &[0; 2], None), [8000, 0]);
    assert_eq!(net.tick(&[0], &[0; 2], None), [0, 4000]);
}

#[test]
fn parallel_edges_have_independent_temporal_state() {
    let mut fast = config();
    fast.depletion = 0;
    let mut slow = fast;
    slow.retention = 16_384;
    let edges = [
        Synapse::new(Source::Input(0), 0, 16_384, fast),
        Synapse::new(Source::Input(0), 0, 16_384, slow),
    ];
    let mut net = Network::<1, 2, 1>::new([neuron()], edges).unwrap();
    assert_eq!(net.tick(&[16_000], &[0], None), [12_000]);
    assert_eq!(net.tick(&[0], &[0], None), [2000]);
}

#[test]
fn depression_recovers_without_changing_weight() {
    let edge = Synapse::new(Source::Input(0), 0, 16_384, config());
    let mut net = Network::<1, 1, 1>::new([neuron()], [edge]).unwrap();
    for _ in 0..32 {
        net.tick(&[30_000], &[0], None);
    }
    let low = net.synapses()[0].availability();
    assert!(low < ONE);
    for _ in 0..128 {
        net.tick(&[0], &[0], None);
    }
    assert!(net.synapses()[0].availability() > low);
    assert_eq!(net.synapses()[0].weight(), 16_384);
}

#[test]
fn learning_and_balance_then_relaxation() {
    let mut c = config();
    c.depletion = 0;
    let edge = Synapse::new(Source::Input(0), 0, 16_384, c);
    let mut net = Network::<1, 1, 1>::new([neuron()], [edge]).unwrap();
    for _ in 0..64 {
        net.tick(&[16_000], &[0], Some(16_000));
    }
    let s = &net.synapses()[0];
    assert!(s.weight() > 16_384);
    assert!(s.balance() > 0);
    assert_eq!(
        u32::from(s.balance()) + u32::from(s.plasticity()),
        u32::from(ONE)
    );
    let balance = s.balance();
    for _ in 0..10 {
        net.tick(&[0], &[0], Some(0));
    }
    assert!(net.synapses()[0].balance() < balance);
}

#[test]
fn frozen_learning_preserves_weight_and_balance() {
    let edge = Synapse::new(Source::Input(0), 0, 16_384, config());
    let mut net = Network::<1, 1, 1>::new([neuron()], [edge]).unwrap();
    for _ in 0..100 {
        net.tick(&[16_000], &[0], None);
    }
    assert_eq!(net.synapses()[0].weight(), 16_384);
    assert_eq!(net.synapses()[0].balance(), 0);
    assert!(net.synapses()[0].availability() < ONE);
}

#[test]
fn delayed_signed_reward_modulates_both_previous_bias_and_weight_traces() {
    fn network() -> Network<1, 1, 1> {
        let edge = Synapse::new(Source::Input(0), 0, 16_384, config());
        Network::new([neuron()], [edge])
            .unwrap()
            .with_bias_learning(4096, 0, 32)
    }
    let mut positive = network();
    let mut negative = network();
    for net in [&mut positive, &mut negative] {
        let _ = net.tick(&[16_000], &[0], None);
        net.modulate(0);
        assert_eq!(net.biases(), [0]);
        assert_eq!(net.synapses()[0].weight(), 16_384);
    }
    positive.modulate(i16::MAX);
    negative.modulate(i16::MIN);
    assert_eq!(positive.biases(), [32]);
    assert_eq!(negative.biases(), [-32]);
    assert!(positive.synapses()[0].weight() > 16_384);
    assert!(negative.synapses()[0].weight() < 16_384);
    assert_eq!(positive.tick(&[0], &[0], None), [32]);
    assert_eq!(negative.tick(&[0], &[0], None), [-32]);
}

#[test]
fn restored_bias_and_weight_affect_inference_with_zero_learning_rates() {
    let edge = Synapse::new(
        Source::Input(0),
        0,
        0,
        Config {
            learning_rate: 0,
            ..config()
        },
    );
    let mut frozen = Network::<1, 1, 1>::new([neuron()], [edge])
        .unwrap()
        .with_parameters([16_384], [256]);
    assert_eq!(frozen.tick(&[16_000], &[0], None), [8256]);
    assert_eq!(frozen.synapses()[0].weight(), 16_384);
    assert_eq!(frozen.biases(), [256]);
}

#[test]
fn post_delta_trace_ignores_unchanged_response_at_zero_retention() {
    let edge = Synapse::new(
        Source::Input(0),
        0,
        0,
        Config {
            eligibility_retention: 0,
            ..config()
        },
    );
    let mut level = Network::<1, 1, 1>::new([neuron()], [edge]).unwrap();
    let mut delta = Network::<1, 1, 1>::new([neuron()], [edge])
        .unwrap()
        .with_post_delta_eligibility();
    for net in [&mut level, &mut delta] {
        assert_eq!(net.tick(&[16_000], &[8_000], None), [8_000]);
        assert_eq!(net.synapses()[0].eligibility(), 3906);
        assert_eq!(net.tick(&[16_000], &[8_000], None), [8_000]);
    }
    assert_eq!(level.synapses()[0].eligibility(), 3906);
    assert_eq!(delta.synapses()[0].eligibility(), 0);
    assert_eq!(delta.tick(&[16_000], &[4_000], None), [4_000]);
    assert_eq!(delta.synapses()[0].eligibility(), -1953);
}

#[test]
fn exploration_credits_only_the_effective_output_difference() {
    let edge = Synapse::new(
        Source::Input(0),
        0,
        0,
        Config {
            eligibility_retention: 0,
            ..config()
        },
    );
    let mut net = Network::new([neuron()], [edge])
        .unwrap()
        .with_bias_learning(4096, 0, 1024);
    let difference = |i, base: i16, actual: i16| {
        assert_eq!(i, 0);
        actual.saturating_sub(base)
    };
    assert_eq!(
        net.tick_with_perturbation_credit(&[16_000], &[-4096], difference),
        [-4096]
    );
    assert_eq!(net.synapses()[0].eligibility(), -2000);
    net.modulate(i16::MAX);
    assert!(net.synapses()[0].weight() < 0);
    assert!(net.biases()[0] < 0);

    let edge = Synapse::new(
        Source::Input(0),
        0,
        i16::MAX,
        Config {
            eligibility_retention: 0,
            ..config()
        },
    );
    let mut saturated = Network::new([neuron()], [edge; 2])
        .unwrap()
        .with_bias_learning(4096, 0, 1024);
    assert_eq!(
        saturated.tick_with_perturbation_credit(&[i16::MAX], &[4096], difference),
        [i16::MAX]
    );
    assert_eq!(saturated.synapses().map(|s| s.eligibility()), [0; 2]);
    saturated.modulate(i16::MAX);
    assert_eq!(saturated.biases(), [0]);
}
