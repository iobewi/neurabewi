//! SIM-07 offline comparison of independently captured integer observations.
//! No hardware control, fitting, interpolation, or implicit clock alignment.

use std::collections::BTreeMap;

/// Sensor identity and unit, shared by measured and simulated traces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Channel {
    /// Phase A current, microamperes.
    CurrentA,
    /// Phase B current, microamperes.
    CurrentB,
    /// Phase A voltage, microvolts.
    VoltageA,
    /// Phase B voltage, microvolts.
    VoltageB,
    /// Bus voltage, microvolts.
    Bus,
    /// Surface temperature, centidegrees Celsius.
    Temperature,
    /// Parent's unwrapped encoder position, codes.
    Angle,
}

/// Acquisition disposition; do not turn an invalid reading into zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validity {
    /// Usable value.
    Valid,
    /// Sensor clipping.
    Saturated,
    /// Acquisition/transport fault.
    Fault,
    /// Physical input unavailable.
    Unavailable,
}

/// One acquired observation, not a repeatedly held controller snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    /// Sensor channel.
    pub channel: Channel,
    /// Acquisition sequence within the channel (gaps are retained).
    pub sequence: u32,
    /// Aperture/window start in aligned virtual nanoseconds.
    pub start_ns: u64,
    /// Completion timestamp, or fault detection for a fault record.
    pub ready_ns: u64,
    /// Publication timestamp.
    pub available_ns: u64,
    /// Acquisition disposition.
    pub validity: Validity,
    /// Reconstructed value in the channel's unit, only for valid records.
    pub value: Option<i64>,
}

/// Explicit acceptance bounds, fixed before examining validation data.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum absolute error in reconstructed channel units.
    pub max_abs: u64,
    /// Maximum RMS error in reconstructed channel units.
    pub rms: f64,
    /// Maximum absolute difference of each corresponding timestamp, ns.
    pub time_ns: u64,
    /// Minimum number of valid paired observations.
    pub min_valid: usize,
}

/// Comparison failure before statistical acceptance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareError {
    /// Empty trace or invalid limits.
    Configuration,
    /// Malformed timestamps, sequence or value/validity contract.
    Malformed,
    /// A duplicate or non-increasing sequence for a channel.
    Sequence,
    /// Missing counterpart, or channel without an explicit limit.
    Coverage,
}

/// Metrics for one channel; invalid records are never included in the RMS.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    /// All matched observations, including faults.
    pub matched: usize,
    /// Both observations valid.
    pub valid: usize,
    /// Different acquisition dispositions.
    pub validity_mismatches: usize,
    /// Maximum absolute value error.
    pub max_abs: u64,
    /// Signed simulation-minus-measurement bias.
    pub bias: f64,
    /// Root mean square value error.
    pub rms: f64,
    /// Maximum absolute difference of any matched timestamp.
    pub max_time_ns: u64,
    /// Meets all predeclared limits, including coverage and validity.
    pub pass: bool,
}

#[derive(Default)]
struct Accumulator {
    matched: usize,
    valid: usize,
    validity_mismatches: usize,
    max_abs: u64,
    sum: f64,
    squares: f64,
    max_time_ns: u64,
}

fn index(records: &[Record]) -> Result<BTreeMap<(Channel, u32), &Record>, CompareError> {
    let mut result = BTreeMap::new();
    let mut previous = BTreeMap::<Channel, (u32, u64)>::new();
    for record in records {
        if record.start_ns > record.ready_ns
            || record.ready_ns > record.available_ns
            || (record.validity == Validity::Valid) != record.value.is_some()
        {
            return Err(CompareError::Malformed);
        }
        if previous
            .get(&record.channel)
            .is_some_and(|(seq, time)| record.sequence <= *seq || record.start_ns < *time)
        {
            return Err(CompareError::Sequence);
        }
        previous.insert(record.channel, (record.sequence, record.start_ns));
        result.insert((record.channel, record.sequence), record);
    }
    Ok(result)
}

/// Compare one frozen measured trace and one simulation trace on a common
/// clock origin and acquisition identity. No nearest-neighbor matching,
/// time shifting, interpolation, or discarding unmatched samples.
///
/// # Errors
/// Invalid limits, malformed records, duplicate sequences or missing coverage.
/// Both traces must contain exactly the same channel/sequence keys.
#[allow(clippy::cast_precision_loss)]
pub fn compare(
    measured: &[Record],
    simulated: &[Record],
    limits: &BTreeMap<Channel, Limits>,
) -> Result<BTreeMap<Channel, Metrics>, CompareError> {
    if measured.is_empty()
        || simulated.is_empty()
        || limits.is_empty()
        || limits
            .values()
            .any(|l| !l.rms.is_finite() || l.rms < 0.0 || l.min_valid == 0)
    {
        return Err(CompareError::Configuration);
    }
    let measured = index(measured)?;
    let simulated = index(simulated)?;
    if !measured.keys().eq(simulated.keys()) {
        return Err(CompareError::Coverage);
    }
    let mut accumulators = BTreeMap::<Channel, Accumulator>::new();
    for (key, actual) in measured {
        if !limits.contains_key(&key.0) {
            return Err(CompareError::Coverage);
        }
        let predicted = simulated.get(&key).ok_or(CompareError::Coverage)?;
        let acc = accumulators.entry(key.0).or_default();
        acc.matched += 1;
        acc.max_time_ns = acc
            .max_time_ns
            .max(actual.start_ns.abs_diff(predicted.start_ns))
            .max(actual.ready_ns.abs_diff(predicted.ready_ns))
            .max(actual.available_ns.abs_diff(predicted.available_ns));
        if actual.validity != predicted.validity {
            acc.validity_mismatches += 1;
        }
        if let (Some(a), Some(b)) = (actual.value, predicted.value) {
            acc.valid += 1;
            acc.max_abs = acc.max_abs.max(a.abs_diff(b));
            let error = (i128::from(b) - i128::from(a)) as f64;
            acc.sum += error;
            acc.squares += error * error;
        }
    }
    if !accumulators.keys().eq(limits.keys()) {
        return Err(CompareError::Coverage);
    }
    Ok(accumulators
        .into_iter()
        .map(|(channel, a)| {
            let l = limits[&channel];
            let count = a.valid.max(1) as f64;
            let rms = (a.squares / count).sqrt();
            let metrics = Metrics {
                matched: a.matched,
                valid: a.valid,
                validity_mismatches: a.validity_mismatches,
                max_abs: a.max_abs,
                bias: a.sum / count,
                rms,
                max_time_ns: a.max_time_ns,
                pass: a.valid >= l.min_valid
                    && a.validity_mismatches == 0
                    && a.max_abs <= l.max_abs
                    && rms <= l.rms
                    && a.max_time_ns <= l.time_ns,
            };
            (channel, metrics)
        })
        .collect())
}
