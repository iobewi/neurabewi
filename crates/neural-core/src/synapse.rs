use crate::{scale, signal, Signal, Source, ONE};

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
    source: Source,
    target: usize,
    weight: Signal,
    balance: u16,
    availability: u16,
    transmission: Signal,
    eligibility: i32,
    pre: Signal,
    residual: i128,
    config: Config,
}

impl Synapse {
    pub const fn new(source: Source, target: usize, weight: Signal, config: Config) -> Self {
        Self {
            source, target, weight, balance: 0, availability: ONE,
            transmission: 0, eligibility: 0, pre: 0, residual: 0, config,
        }
    }

    pub fn source(&self) -> Source { self.source }
    pub fn target(&self) -> usize { self.target }
    pub fn weight(&self) -> Signal { self.weight }
    pub fn balance(&self) -> u16 { self.balance }
    pub fn plasticity(&self) -> u16 { ONE - self.balance }
    pub fn availability(&self) -> u16 { self.availability }
    pub fn eligibility(&self) -> i32 { self.eligibility }

    /// Rate-based depression/recovery, not a literal spike-based TM model.
    pub(crate) fn transmit(&mut self, pre: Signal) -> Signal {
        self.pre = pre;
        let recovery = scale(i64::from(ONE - self.availability), self.config.recovery);
        self.availability = (i64::from(self.availability) + recovery) as u16;
        let weighted = i64::from(pre) * i64::from(self.weight) / i64::from(ONE);
        let effective = scale(weighted, self.availability);
        let retention = self.config.retention.min(ONE);
        self.transmission = signal(scale(i64::from(self.transmission), retention)
            + scale(effective, ONE - retention));
        let use_fraction = scale(i64::from(pre).abs(), self.config.depletion) as u16;
        self.availability -= scale(i64::from(self.availability), use_fraction) as u16;
        self.transmission
    }

    pub(crate) fn observe(&mut self, post: Signal) {
        let correlation = i64::from(self.pre) * i64::from(post) / i64::from(ONE);
        self.eligibility = (scale(i64::from(self.eligibility), self.config.eligibility_retention)
            + correlation).clamp(-262144, 262144) as i32;
    }

    /// Experimental three-factor rule. Positive modulation alone does not
    /// consolidate an unused connection. Inactivity releases consolidation.
    pub(crate) fn learn(&mut self, modulation: Signal) {
        let denom = i128::from(ONE).pow(3);
        let numerator = i128::from(self.eligibility) * i128::from(modulation)
            * i128::from(self.config.learning_rate.min(ONE))
            * i128::from(self.plasticity());
        let total = numerator + self.residual;
        let delta = total / denom;
        let proposed = i64::from(self.weight) + delta as i64;
        self.weight = signal(proposed);
        self.residual = if proposed != i64::from(self.weight) { 0 } else { total % denom };
        let activity = i64::from(self.pre).abs();
        if modulation > 0 && activity > 0 && self.eligibility != 0 {
            let increment = scale(scale(activity, modulation as u16), self.config.consolidation_rate);
            self.balance = self.balance.saturating_add(increment as u16).min(ONE);
        } else if activity == 0 {
            self.balance = self.balance.saturating_sub(self.config.relaxation_rate.min(ONE));
        }
    }
}
