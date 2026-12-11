use crate::Error;
use std::f64::consts::{PI, TAU};

// Keep the spacing of the unwrapped f64 input at or below one radian.
// Rounding the quotient then gives an exact integer candidate at most
// one turn away from the centered decomposition.
const INITIAL_ANGLE_LIMIT: f64 = 1_125_899_906_842_624.0 * TAU;

pub(crate) fn from_radians(angle: f64) -> Result<(i64, f64), Error> {
    if !angle.is_finite() || angle.abs() >= INITIAL_ANGLE_LIMIT {
        return Err(Error::InvalidInitialAngle);
    }
    let turns = (angle / TAU).round();
    // Subtract the revolution offset without rounding the product first.
    let local = (-turns).mul_add(TAU, angle);
    #[allow(clippy::cast_possible_truncation)]
    normalize(turns as i64, local)
}

pub(crate) fn unwrapped(turns: i64, local: f64) -> f64 {
    let turns_are_exact = turns.unsigned_abs() <= 1_u64 << 53;
    #[allow(clippy::cast_precision_loss)]
    let turns = turns as f64;
    if turns_are_exact {
        turns.mul_add(TAU, local)
    } else {
        // Adjacent integers can round to the same float. Adding local phase
        // after that rounding could make the cumulative display run backwards.
        turns * TAU
    }
}

/// Rebase a local endpoint. The RK4 angular-rate guard bounds displacement
/// to 0.1 rad per accepted substep, so at most one wrap is necessary.
pub(crate) fn normalize(turns: i64, angle: f64) -> Result<(i64, f64), Error> {
    if angle >= PI {
        Ok((
            turns.checked_add(1).ok_or(Error::NumericalFailure)?,
            angle - TAU,
        ))
    } else if angle < -PI {
        Ok((
            turns.checked_sub(1).ok_or(Error::NumericalFailure)?,
            angle + TAU,
        ))
    } else {
        Ok((turns, angle))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::{Drive, Load, Motor, Parameters};

    #[test]
    fn centered_decomposition_and_reconstruction() {
        for (input, turns, local) in [
            (0.0, 0, 0.0),
            (0.5, 0, 0.5),
            (-0.5, 0, -0.5),
            (PI, 1, -PI),
            (-PI, 0, -PI),
            (TAU, 1, 0.0),
            (-TAU, -1, 0.0),
            (16.0 * TAU + 0.125, 16, 0.125),
            (-16.0 * TAU - 0.125, -16, -0.125),
        ] {
            assert_eq!(from_radians(input), Ok((turns, local)));
            assert_eq!(unwrapped(turns, local), input);
        }
        let edge = f64::from_bits(INITIAL_ANGLE_LIMIT.to_bits() - 1);
        for input in [edge, -edge, 99_999_999.0, -99_999_999.0] {
            let (turns, local) = from_radians(input).unwrap();
            assert!((-PI..PI).contains(&local));
            assert_eq!(unwrapped(turns, local), input);
        }
        for input in [
            f64::NAN,
            f64::INFINITY,
            INITIAL_ANGLE_LIMIT,
            -INITIAL_ANGLE_LIMIT,
        ] {
            assert_eq!(from_radians(input), Err(Error::InvalidInitialAngle));
        }
    }

    #[test]
    fn oscillations_are_independent_of_accumulated_turns() {
        let delta = 2.0_f64.powi(-30);
        for turns in [0, i64::MAX - 1, i64::MIN + 1] {
            let initial = PI - delta;
            let mut position = (turns, initial);
            for _ in 0..10_000 {
                position = normalize(position.0, position.1 + 2.0 * delta).unwrap();
                assert_eq!(position, (turns + 1, -PI + delta));
                position = normalize(position.0, position.1 - 2.0 * delta).unwrap();
                assert_eq!(position, (turns, initial));
            }
        }
        assert_eq!(normalize(i64::MAX, PI), Err(Error::NumericalFailure));
        assert_eq!(
            normalize(i64::MIN, -PI - 1e-12),
            Err(Error::NumericalFailure)
        );
    }

    #[test]
    fn accumulated_output_is_monotone_when_turns_lose_float_precision() {
        let exact_limit = 1_i64 << 53;
        for start in [exact_limit - 16, -exact_limit - 16, i64::MAX - 32, i64::MIN] {
            for turn in start..start + 32 {
                let left = unwrapped(turn, PI - f64::EPSILON * 2.0);
                let right = unwrapped(turn + 1, -PI);
                assert!(left <= right, "{turn}: {left} > {right}");
            }
        }
    }

    #[test]
    fn overflow_keeps_the_motor_state_and_clock_intact() {
        for (turns, sign) in [(i64::MAX, 1.0), (i64::MIN, -1.0)] {
            let mut motor = Motor::new(Parameters::experimental(), sign * (PI - 1e-4)).unwrap();
            motor.state.turns = turns;
            motor.state.local.velocity_rad_s = sign * 20.0;
            let before = motor.state;
            assert_eq!(
                motor.step(Drive::default(), Load::default(), 10e-6),
                Err(Error::NumericalFailure)
            );
            assert_eq!(motor.state.turns, before.turns);
            assert_eq!(motor.state.local.angle_rad, before.local.angle_rad);
            assert_eq!(
                motor.state.local.velocity_rad_s,
                before.local.velocity_rad_s
            );
            assert_eq!(motor.state.local.time_s, before.local.time_s);
        }
    }
}
