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

/// Find a conditional R/L estimate using a bounded grid and two refinements.
/// All other parameters are fixed by the public reference profile. Use
/// [`replay`] on a separate capture to measure predictive error.
///
/// # Errors
/// Invalid or non-positive search bounds, failed candidate replay, or no usable measurements.
pub fn fit(
    records: &[Record],
    reference: &BenchProfile,
    mut resistance_ohm: [f64; 2],
    mut inductance_h: [f64; 2],
    limits: Limits,
) -> Result<Candidate, String> {
    const POINTS: usize = 5;

    fn axis([low, high]: [f64; 2]) -> [f64; POINTS] {
        let span = high - low;
        [
            low,
            low + span * 0.25,
            low.midpoint(high),
            high - span * 0.25,
            high,
        ]
    }

    fn refine(values: [f64; POINTS], index: usize) -> [f64; 2] {
        [
            values[index.saturating_sub(1)],
            values[(index + 1).min(POINTS - 1)],
        ]
    }

    for [low, high] in [resistance_ohm, inductance_h] {
        if !low.is_finite() || !high.is_finite() || low <= 0.0 || low >= high {
            return Err("invalid positive search interval".into());
        }
    }

    let mut best = None;
    for _ in 0..3 {
        let resistance = axis(resistance_ohm);
        let inductance = axis(inductance_h);
        let candidates = grid(records, reference, &resistance, &inductance, limits)?;
        let mut round_best = None;
        for (index, candidate) in candidates.into_iter().enumerate() {
            let error = candidate.score.mean_lsb_squared()?;
            if round_best.is_none_or(|(minimum, _, _)| error < minimum) {
                round_best = Some((error, index, candidate));
            }
        }
        let (error, index, candidate) = round_best.ok_or("empty parameter grid")?;
        if best.is_none_or(|(minimum, _)| error < minimum) {
            best = Some((error, candidate));
        }
        resistance_ohm = refine(resistance, index / POINTS);
        inductance_h = refine(inductance, index % POINTS);
    }
    best.map(|(_, candidate)| candidate)
        .ok_or_else(|| "empty parameter search".into())
}
