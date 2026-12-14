//! Causal baseline for signed reflex rewards.

use neural_core::Signal;

const FRACTION: i64 = 1 << 16;
const TIME_CONSTANT_WINDOWS: i64 = 128;

#[derive(Default)]
pub(crate) struct RewardBaseline {
    mean: Option<i64>,
    pub(crate) raw_sum: i64,
    pub(crate) centered_sum: i64,
}

impl RewardBaseline {
    pub(crate) fn center(&mut self, reward: Signal) -> Signal {
        let sample = i64::from(reward) * FRACTION;
        let prior = self.mean.unwrap_or(sample);
        let difference = sample - prior;
        self.mean = Some(prior + difference / TIME_CONSTANT_WINDOWS);
        let centered = Signal::try_from(
            (difference / FRACTION).clamp(i64::from(Signal::MIN), i64::from(Signal::MAX)),
        )
        .unwrap_or_default();
        self.raw_sum = self.raw_sum.saturating_add(i64::from(reward));
        self.centered_sum = self.centered_sum.saturating_add(i64::from(centered));
        centered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_cost_is_neutral_from_the_first_window() {
        let mut baseline = RewardBaseline::default();
        for _ in 0..6000 {
            assert_eq!(baseline.center(-574), 0);
        }
        assert_eq!(baseline.raw_sum, -3_444_000);
        assert_eq!(baseline.centered_sum, 0);
    }

    #[test]
    fn centering_uses_prior_mean_and_resolves_fractional_changes() {
        let mut baseline = RewardBaseline::default();
        assert_eq!(baseline.center(0), 0);
        assert_eq!(baseline.center(-4096), -4096);
        assert_eq!(baseline.center(0), 32);
        for _ in 0..2048 {
            baseline.center(-17);
        }
        assert_eq!(baseline.center(-17), 0);
    }
}
