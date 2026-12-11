use crate::{ONE, Signal, Source};

/// Unsigned Q15 coefficients for transmission, learning and plasticity.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Fraction of missing availability recovered per tick.
    pub recovery: u16,
    /// Activity-dependent fraction of availability consumed per tick.
    pub depletion: u16,
    /// Fraction of the previous transmission retained.
    pub retention: u16,
    /// Fraction of the previous eligibility retained.
    pub eligibility_retention: u16,
    /// Gain for modulation-driven weight updates.
    pub learning_rate: u16,
    /// Gain for increases in synaptic balance.
    pub consolidation_rate: u16,
    /// Balance removed per silent tick when modulation is supplied.
    pub relaxation_rate: u16,
}

/// Directed connection with its own transmission and plasticity state.
#[derive(Clone, Copy, Debug)]
pub struct Synapse {
    pub(crate) source: Source,
    pub(crate) target: usize,
    pub(crate) weight: Signal,
    pub(crate) balance: u16,
    pub(crate) availability: u16,
    pub(crate) transmission: Signal,
    pub(crate) eligibility: i32,
    pub(crate) pre: Signal,
    pub(crate) residual: i128,
    pub(crate) config: Config,
}

impl Synapse {
    /// Initialize a fully available synapse with the given weight and topology.
    #[must_use]
    pub const fn new(source: Source, target: usize, weight: Signal, config: Config) -> Self {
        Self {
            source,
            target,
            weight,
            balance: 0,
            availability: ONE,
            transmission: 0,
            eligibility: 0,
            pre: 0,
            residual: 0,
            config,
        }
    }

    /// Source of the transmitted signal.
    #[must_use]
    pub fn source(&self) -> Source {
        self.source
    }
    /// Index of the receiving neuron.
    #[must_use]
    pub fn target(&self) -> usize {
        self.target
    }
    /// Current signed Q15 weight.
    #[must_use]
    pub fn weight(&self) -> Signal {
        self.weight
    }
    /// Consolidation state in unsigned Q15.
    #[must_use]
    pub fn balance(&self) -> u16 {
        self.balance
    }
    /// Remaining plasticity in unsigned Q15.
    #[must_use]
    pub fn plasticity(&self) -> u16 {
        ONE - self.balance
    }
    /// Transmission availability in unsigned Q15.
    #[must_use]
    pub fn availability(&self) -> u16 {
        self.availability
    }
    /// Accumulated pre/post correlation used by learning.
    #[must_use]
    pub fn eligibility(&self) -> i32 {
        self.eligibility
    }
}
