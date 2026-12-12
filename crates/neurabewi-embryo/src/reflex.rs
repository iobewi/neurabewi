//! An intrinsic reward for a gentle excitation followed by a quiet interval.

use neural_core::Signal;

const MIN_CURRENT_UA: u32 = 20_000;
const MAX_CURRENT_UA: u32 = 90_000;
const MAX_CHANGE_UA: u32 = 12_000;
const PEAK_UA: u32 = 150_000;
const QUIET_UA: u32 = 6_000;
const STABLE_TICKS: u8 = 4;
const QUIET_TICKS: u8 = 3;
const RETURN_TICKS: u8 = 24;

#[derive(Default)]
enum Bout {
    #[default]
    Seeking,
    Returning(u8),
    WaitingForRest,
}

#[derive(Default)]
pub(crate) struct Reflex {
    previous: [Option<i32>; 2],
    last_direction: [i16; 2],
    phase_quiet: [u8; 2],
    stable: u8,
    quiet: u8,
    bout: Bout,
    pub(crate) stats: Stats,
}

#[derive(Default)]
pub(crate) struct Stats {
    pub(crate) stable_windows: u64,
    pub(crate) longest_stable: u64,
    pub(crate) completed: u64,
    pub(crate) peak_ua: u32,
    pub(crate) peaks: u64,
    pub(crate) reversals: u64,
    pub(crate) fresh_windows: u64,
    current_streak: u64,
}

impl Reflex {
    pub(crate) fn observe(&mut self, current: [Option<i32>; 2], duty: [i16; 2]) -> Signal {
        let mut reversals = 0;
        for (i, phase) in duty.into_iter().enumerate() {
            if phase != 0 {
                self.phase_quiet[i] = 0;
                let direction = phase.signum();
                reversals += u64::from(self.last_direction[i] == -direction);
                self.last_direction[i] = direction;
            } else if current[i].is_some_and(|value| value.unsigned_abs() <= QUIET_UA) {
                self.phase_quiet[i] = self.phase_quiet[i].saturating_add(1);
                if self.phase_quiet[i] >= QUIET_TICKS {
                    self.last_direction[i] = 0;
                }
            } else {
                self.phase_quiet[i] = 0;
            }
        }
        let previous = core::mem::replace(&mut self.previous, current);
        let peak = current
            .into_iter()
            .flatten()
            .map(i32::unsigned_abs)
            .max()
            .unwrap_or(0);
        self.stats.peak_ua = self.stats.peak_ua.max(peak);
        let excessive = peak > PEAK_UA;
        self.stats.peaks += u64::from(excessive);
        self.stats.reversals += reversals;
        let fresh = current.iter().all(Option::is_some);
        self.stats.fresh_windows += u64::from(fresh);
        let quiet = fresh && peak <= QUIET_UA && duty == [0, 0];
        let stable = fresh
            && peak <= MAX_CURRENT_UA
            && reversals == 0
            && (0..2).any(|i| {
                duty[i] != 0
                    && current[i].zip(previous[i]).is_some_and(|(now, last)| {
                        (MIN_CURRENT_UA..=MAX_CURRENT_UA).contains(&now.unsigned_abs())
                            && now.signum() == last.signum()
                            && now.abs_diff(last) <= MAX_CHANGE_UA
                    })
            })
            && current.into_iter().zip(previous).all(|(now, last)| {
                now.zip(last)
                    .is_some_and(|(now, last)| now.abs_diff(last) <= MAX_CHANGE_UA)
            });

        if stable {
            self.stable = self.stable.saturating_add(1);
            self.stats.current_streak += 1;
            self.stats.longest_stable = self.stats.longest_stable.max(self.stats.current_streak);
        } else {
            self.stable = 0;
            self.stats.current_streak = 0;
        }
        self.stats.stable_windows += u64::from(self.stable >= STABLE_TICKS);

        self.quiet = if quiet {
            self.quiet.saturating_add(1)
        } else {
            0
        };
        if let Bout::Returning(wait) = &mut self.bout {
            *wait = wait.saturating_add(1);
        }
        if excessive || reversals != 0 {
            self.bout = Bout::WaitingForRest;
            return if excessive { -8_192 } else { -4_096 };
        }
        if self.quiet == QUIET_TICKS {
            return match core::mem::take(&mut self.bout) {
                Bout::Returning(wait) if wait <= RETURN_TICKS => {
                    self.stats.completed += 1;
                    8_192
                }
                // A missing measurement at the deadline may have deferred
                // the penalty until this fresh, but late, return.
                Bout::Returning(_) => -4_096,
                _ => 0,
            };
        }
        if matches!(self.bout, Bout::Returning(wait) if wait >= RETURN_TICKS) && fresh {
            self.bout = Bout::WaitingForRest;
            return -4_096;
        }
        if self.stable == STABLE_TICKS && matches!(self.bout, Bout::Seeking) {
            self.bout = Bout::Returning(0);
            return 4_096;
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_bout_then_rest_earns_two_rewards() {
        let mut reflex = Reflex::default();
        for _ in 0..6 {
            assert_eq!(reflex.observe([Some(0); 2], [0; 2]), 0);
        }
        for i in 0..10 {
            let reward = reflex.observe([Some(35_000), Some(0)], [3, 0]);
            assert_eq!(reward, if i == 4 { 4096 } else { 0 });
        }
        for i in 0..5 {
            let reward = reflex.observe([Some(0); 2], [0; 2]);
            assert_eq!(reward, if i == 2 { 8192 } else { 0 });
        }
        assert_eq!(reflex.stats.completed, 1);
    }

    #[test]
    fn missing_feedback_cannot_complete_a_bout_and_peaks_cancel_credit() {
        let mut reflex = Reflex::default();
        for _ in 0..8 {
            assert_eq!(reflex.observe([Some(35_000), None], [3, 0]), 0);
        }
        assert_eq!(reflex.observe([Some(160_000), None], [3, 0]), -8192);
        assert_eq!(reflex.observe([Some(-35_000), Some(0)], [-3, 0]), -4096);
        assert_eq!(reflex.stats.completed, 0);
    }

    #[test]
    fn third_quiet_window_on_deadline_counts_as_a_return() {
        let mut reflex = Reflex::default();
        for window in 0..=(RETURN_TICKS + STABLE_TICKS - QUIET_TICKS) {
            let reward = reflex.observe([Some(35_000), Some(0)], [3, 0]);
            assert_eq!(reward, if window == STABLE_TICKS { 4096 } else { 0 });
        }
        for window in 1..=QUIET_TICKS {
            let reward = reflex.observe([Some(0); 2], [0; 2]);
            assert_eq!(reward, if window == QUIET_TICKS { 8192 } else { 0 });
        }
        assert_eq!(reflex.stats.completed, 1);
    }

    #[test]
    fn missing_measurements_defer_overdue_penalty_once() {
        let mut reflex = Reflex::default();
        for window in 0..(RETURN_TICKS + STABLE_TICKS) {
            let reward = reflex.observe([Some(35_000), Some(0)], [3, 0]);
            assert_eq!(reward, if window == STABLE_TICKS { 4096 } else { 0 });
        }
        for _ in 0..2 {
            assert_eq!(reflex.observe([None, Some(0)], [3, 0]), 0);
        }
        assert_eq!(reflex.observe([Some(35_000), Some(0)], [3, 0]), -4096);
        for _ in 0..5 {
            assert_eq!(reflex.observe([Some(0); 2], [0; 2]), 0);
        }
        assert_eq!(reflex.stats.completed, 0);
    }
}
