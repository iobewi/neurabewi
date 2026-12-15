//! Conditional electrical grid search. Other parameters are fixed hypotheses.

use crate::measurement::{Record, Source};
use crate::replay::{Limits, SimSource};
use crate::score::{Comparator, Score};
use neurabewi_lab::profile::BenchProfile;

/// One candidate result, not a confidence interval or a complete identified profile.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Winding resistance in ohms.
    pub resistance_ohm: f64,
    /// Winding inductance in henrys.
    pub inductance_h: f64,
    /// Native-code residual statistics.
    pub score: Score,
}

/// Replay only the recorded commands through a fresh candidate bench.
///
/// # Errors
/// Invalid candidate, safety failure or incompatible acquisition.
pub fn replay(
    records: &[Record],
    candidate: &BenchProfile,
    limits: Limits,
) -> Result<Score, String> {
    let mut source = SimSource::new(candidate, limits)?;
    let mut compare = Comparator::default();
    for target in records {
        let simulated = source.advance(target.command)?;
        compare.push(target, &simulated)?;
    }
    let score = compare.finish();
    score.mean_lsb_squared()?;
    Ok(score)
}

/// Evaluate an explicit R/L grid. The caller must provide only a public
/// reference profile, never a secret profile. Failed candidates remain errors.
///
/// # Errors
/// Empty grid, invalid candidate or acquisition failure.
pub fn grid(
    records: &[Record],
    reference: &BenchProfile,
    resistance: &[f64],
    inductance: &[f64],
    limits: Limits,
) -> Result<Vec<Candidate>, String> {
    if resistance.is_empty() || inductance.is_empty() {
        return Err("empty parameter grid".into());
    }
    let mut candidates = Vec::new();
    for &r in resistance {
        for &l in inductance {
            let profile = BenchProfile {
                resistance_ohm: r,
                inductance_h: l,
                ..reference.clone()
            };
            candidates.push(Candidate {
                resistance_ohm: r,
                inductance_h: l,
                score: replay(records, &profile, limits)?,
            });
        }
    }
    Ok(candidates)
}
