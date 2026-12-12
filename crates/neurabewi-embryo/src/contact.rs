//! Intrinsic reward from electrical changes under a comparable action.

use neural_core::Signal;

const CONTACT_THRESHOLD: i64 = 4_096;
const REWARD_LIMIT: i64 = 8_192;
const RESPONSE_TICKS: u8 = 8;
const STABLE_TICKS: u8 = 3;

#[derive(Clone, Copy, Default)]
pub(crate) struct Reward {
    pub(crate) discovery: Signal,
    pub(crate) response: Signal,
}

impl Reward {
    pub(crate) fn modulation(self) -> Signal {
        self.discovery.saturating_add(self.response)
    }
}

struct Sample {
    electrical: [Option<i32>; 4],
    duty: [i16; 2],
    stable: [u8; 2],
}

struct Interaction {
    remaining: u8,
    initial: i64,
    channel: usize,
    duty: i16,
    responded: bool,
}

#[derive(Default)]
pub(crate) struct Contact {
    previous: Option<Sample>,
    interaction: Option<Interaction>,
}

impl Contact {
    pub(crate) fn observe(&mut self, measures: [Option<i32>; 6], duty: [i16; 2]) -> Reward {
        let sample = Sample {
            electrical: [measures[0], measures[1], measures[2], measures[3]],
            duty,
            stable: core::array::from_fn(|i| {
                self.previous
                    .as_ref()
                    .filter(|previous| previous.duty[i] == duty[i])
                    .map_or(1, |previous| previous.stable[i].saturating_add(1))
            }),
        };
        let changes: [Option<i64>; 4] = core::array::from_fn(|i| {
            let previous = self.previous.as_ref()?;
            let phase = i % 2;
            if sample.stable[phase] < STABLE_TICKS {
                return None;
            }
            let delta = i64::from(sample.electrical[i]?) - i64::from(previous.electrical[i]?);
            Some(delta.abs())
        });
        self.previous = Some(sample);

        if let Some(interaction) = &mut self.interaction {
            let phase = interaction.channel % 2;
            let response = if !interaction.responded && duty[phase] != interaction.duty {
                changes[interaction.channel].map(|value| {
                    let score = normalize(value, interaction.channel, interaction.duty);
                    bounded(interaction.initial - score)
                })
            } else {
                None
            };
            interaction.responded |= response.is_some();
            interaction.remaining -= 1;
            if interaction.remaining == 0 {
                self.interaction = None;
            }
            return Reward {
                discovery: 0,
                response: response.unwrap_or(0),
            };
        }

        if let Some((channel, value)) = changes
            .into_iter()
            .enumerate()
            .filter_map(|(i, value)| value.map(|value| (i, normalize(value, i, duty[i % 2]))))
            .max_by_key(|&(_, value)| value)
            .filter(|&(_, value)| value >= CONTACT_THRESHOLD)
        {
            self.interaction = Some(Interaction {
                remaining: RESPONSE_TICKS,
                initial: value,
                channel,
                duty: duty[channel % 2],
                responded: false,
            });
            return Reward {
                discovery: bounded(value),
                response: 0,
            };
        }
        Reward::default()
    }
}

fn normalize(delta: i64, channel: usize, duty: i16) -> i64 {
    let reference = match (channel < 2, duty == 0) {
        (true, _) => 16_000,
        (false, true) => 25_000,
        (false, false) => 80_000,
    };
    delta * CONTACT_THRESHOLD / reference
}

fn bounded(value: i64) -> Signal {
    Signal::try_from(value.clamp(-REWARD_LIMIT, REWARD_LIMIT)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voltage(value: Option<i32>) -> [Option<i32>; 6] {
        [None, None, None, value, None, None]
    }

    #[test]
    fn coast_detects_voltage_then_grades_a_later_response() {
        for (next, expected_sign) in [(25_000, 1), (80_000, -1)] {
            let mut contact = Contact::default();
            for _ in 0..STABLE_TICKS {
                assert_eq!(contact.observe(voltage(Some(0)), [0, 0]).modulation(), 0);
            }
            assert!(contact.observe(voltage(Some(40_000)), [0, 0]).discovery > 0);
            for value in [30_000, 28_000] {
                assert_eq!(
                    contact.observe(voltage(Some(value)), [0, 3]).modulation(),
                    0
                );
            }
            assert_eq!(
                contact
                    .observe(voltage(Some(next)), [0, 3])
                    .response
                    .signum(),
                expected_sign
            );
        }
    }

    #[test]
    fn changed_duty_and_missing_samples_provide_no_evidence() {
        let mut contact = Contact::default();
        for (sample, duty) in [
            (Some(0), 0),
            (Some(400_000), 4),
            (None, 4),
            (Some(800_000), 4),
        ] {
            assert_eq!(contact.observe(voltage(sample), [0, duty]).modulation(), 0);
        }
    }
}
