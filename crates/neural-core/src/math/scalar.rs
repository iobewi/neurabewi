//! Scalar reference kernels. ESP32-P4 PIE compatibility is REQUIRED.
//! Keep arithmetic loops lane-independent; gather/scatter belongs to `network.rs`.
//! Never change Q15 rounding or saturation to match an instruction implicitly.
use crate::storage::{Neurons, Synapses};
use crate::{ONE, Signal, scale, signal};

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "rescaled availability and absolute activity are in 0..=ONE"
)]
pub(crate) fn transmit<const S: usize>(s: &mut Synapses<S>, pre: &[Signal; S]) {
    for (i, &x) in pre.iter().enumerate() {
        s.pre.0[i] = x;
        let d = s.availability.0[i];
        let recovered = d + scale(i64::from(ONE - d), s.recovery.0[i]) as u16;
        // The signed 16 x 16 product fits in i32, including MIN * MIN.
        let weighted = i64::from(i32::from(x) * i32::from(s.weight.0[i]) / i32::from(ONE));
        let effective = scale(weighted, recovered);
        let retention = s.retention.0[i].min(ONE);
        s.transmission.0[i] = signal(
            scale(i64::from(s.transmission.0[i]), retention) + scale(effective, ONE - retention),
        );
        let use_fraction = scale(i64::from(x).abs(), s.depletion.0[i]) as u16;
        s.availability.0[i] = recovered - scale(i64::from(recovered), use_fraction) as u16;
    }
}

fn integrate(potential: i32, retention: u16, drive: i32) -> i64 {
    (scale(i64::from(potential), retention) + i64::from(drive.clamp(-262_144, 262_144)))
        .clamp(-262_144, 262_144)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "activity and gain keep attenuation in 0..=ONE"
)]
fn attenuated_output(potential: i64, activity: u16, gain: u16) -> Signal {
    let attenuation = scale(i64::from(activity), gain);
    let remaining = ONE - attenuation as u16;
    signal(scale(i64::from(signal(potential)), remaining))
}

pub(crate) fn reference_output<const N: usize>(n: &Neurons<N>, i: usize, drive: i32) -> Signal {
    let potential = integrate(n.potential.0[i], n.retention.0[i], drive);
    attenuated_output(potential, n.activity.0[i], n.adaptation_gain.0[i])
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "potential and activity are explicitly clamped"
)]
pub(crate) fn advance<const N: usize>(n: &mut Neurons<N>, inputs: &[i32; N]) {
    for (i, &input) in inputs.iter().enumerate() {
        let potential = integrate(n.potential.0[i], n.retention.0[i], input);
        n.potential.0[i] = potential as i32;
        n.output.0[i] = attenuated_output(potential, n.activity.0[i], n.adaptation_gain.0[i]);
        let retention = n.activity_retention.0[i].min(ONE);
        n.activity.0[i] = (scale(i64::from(n.activity.0[i]), retention)
            + scale(i64::from(n.output.0[i]).abs(), ONE - retention))
        .clamp(0, i64::from(ONE)) as u16;
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "eligibility is clamped to the i32 range used by the kernel"
)]
pub(crate) fn observe<const S: usize>(s: &mut Synapses<S>, post: &[Signal; S]) {
    for (i, &y) in post.iter().enumerate() {
        let correlation = i32::from(s.pre.0[i]) * i32::from(y) / i32::from(ONE);
        s.eligibility.0[i] = (scale(i64::from(s.eligibility.0[i]), s.eligibility_retention.0[i])
            + i64::from(correlation))
        .clamp(-262_144, 262_144) as i32;
    }
}

// Wide learning is intentionally isolated from the inference hot path.
// Keep exact residual semantics until an equivalent bounded implementation is qualified.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Q15 factors bound the weight delta and the positive balance increment"
)]
pub(crate) fn learn<const S: usize>(s: &mut Synapses<S>, modulation: Signal) {
    for i in 0..S {
        let denom = i128::from(ONE).pow(3);
        let numerator = i128::from(s.eligibility.0[i])
            * i128::from(modulation)
            * i128::from(s.learning_rate.0[i].min(ONE))
            * i128::from(ONE - s.balance.0[i]);
        let total = numerator + s.residual.0[i];
        let proposed = i64::from(s.weight.0[i]) + (total / denom) as i64;
        s.weight.0[i] = signal(proposed);
        s.residual.0[i] = if proposed == i64::from(s.weight.0[i]) {
            total % denom
        } else {
            0
        };
        let activity = i64::from(s.pre.0[i]).abs();
        if modulation > 0 && activity > 0 && s.eligibility.0[i] != 0 {
            let increment = scale(
                scale(activity, modulation as u16),
                s.consolidation_rate.0[i],
            );
            s.balance.0[i] = s.balance.0[i].saturating_add(increment as u16).min(ONE);
        } else if activity == 0 {
            s.balance.0[i] = s.balance.0[i].saturating_sub(s.relaxation_rate.0[i].min(ONE));
        }
    }
}
