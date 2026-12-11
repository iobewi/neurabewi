use crate::{Signal, Source, ONE};

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub recovery: u16,
    pub depletion: u16,
    pub retention: u16,
    pub eligibility_retention: u16,
    pub learning_rate: u16,
    pub consolidation_rate: u16,
    pub relaxation_rate: u16,
}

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

    pub fn source(&self) -> Source {
        self.source
    }
    pub fn target(&self) -> usize {
        self.target
    }
    pub fn weight(&self) -> Signal {
        self.weight
    }
    pub fn balance(&self) -> u16 {
        self.balance
    }
    pub fn plasticity(&self) -> u16 {
        ONE - self.balance
    }
    pub fn availability(&self) -> u16 {
        self.availability
    }
    pub fn eligibility(&self) -> i32 {
        self.eligibility
    }
}
