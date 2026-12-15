//! Reusable descriptive statistics. Missing outcomes are counted separately.

/// Finite observed sample statistics.
#[derive(Clone, Copy, Debug)]
pub struct Summary {
    /// Number of finite observations.
    pub count: usize,
    /// Median (midpoint of the two central values for even sample counts).
    pub median: f64,
    /// Nearest-rank 95th percentile.
    pub p95: f64,
    /// Largest value.
    pub maximum: f64,
}

/// Summarize finite values. An empty set has no summary.
#[must_use]
pub fn summarize(values: &[f64]) -> Option<Summary> {
    let mut sorted: Vec<_> = values.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    let count = sorted.len();
    let maximum = *sorted.last()?;
    let median = sorted[(count - 1) / 2].midpoint(sorted[count / 2]);
    // ceil(0.95 * n) = n - floor(n / 20), without overflow.
    let p95 = sorted[count - count / 20 - 1];
    Some(Summary {
        count,
        median,
        p95,
        maximum,
    })
}

/// Pearson correlation of finite paired observations, absent for fewer than
/// two pairs or zero variance. This is descriptive, not an uncertainty matrix.
#[must_use]
pub fn correlation(values: &[(f64, f64)]) -> Option<f64> {
    let mut n = 0.0;
    let (mut mx, mut my, mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(x, y) in values {
        if !x.is_finite() || !y.is_finite() {
            continue;
        }
        n += 1.0;
        let dx = x - mx;
        let dy = y - my;
        mx += dx / n;
        my += dy / n;
        xx += dx * (x - mx);
        yy += dy * (y - my);
        xy += dx * (y - my);
    }
    let denominator = (xx * yy).sqrt();
    if n < 2.0 || denominator <= 0.0 || !denominator.is_finite() {
        None
    } else {
        Some((xy / denominator).clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_and_correlation() {
        let s = summarize(&[4.0, 2.0, f64::NAN, 1.0, 3.0]).unwrap();
        assert_eq!(s.count, 4);
        assert!((s.median - 2.5).abs() < f64::EPSILON);
        assert!((s.p95 - 4.0).abs() < f64::EPSILON);
        assert!(summarize(&[]).is_none());
        assert!(correlation(&[(1.0, 2.0), (2.0, 4.0)]).is_some_and(|r| (r - 1.0).abs() < 1e-12));
        assert!(correlation(&[(1.0, 2.0), (1.0, 4.0)]).is_none());
    }
}
