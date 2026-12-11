//! Q15 contract: signed signal/weight, unsigned coefficient in `0..=32_768`.
//! Every division truncates toward zero (not arithmetic shift for negatives).
//! Preserve every intermediate quantization point and clamp in future PIE kernels.
use crate::{ONE, Signal};

pub(crate) fn scale(x: i64, coefficient: u16) -> i64 {
    x * i64::from(coefficient.min(ONE)) / i64::from(ONE)
}
#[expect(
    clippy::cast_possible_truncation,
    reason = "clamped to the Signal range"
)]
pub(crate) fn signal(x: i64) -> Signal {
    x.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as Signal
}
