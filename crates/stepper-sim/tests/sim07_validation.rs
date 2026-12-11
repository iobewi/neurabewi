//! SIM-07 comparator contract; synthetic records are not hardware evidence.
use std::collections::BTreeMap;
use stepper_sim::validation::{Channel, CompareError, Limits, Record, Validity, compare};

fn record(seq: u32, value: i64) -> Record {
    let t = u64::from(seq) * 100;
    Record {
        channel: Channel::CurrentA,
        sequence: seq,
        start_ns: t,
        ready_ns: t + 10,
        available_ns: t + 20,
        validity: Validity::Valid,
        value: Some(value),
    }
}
fn limits() -> BTreeMap<Channel, Limits> {
    BTreeMap::from([(
        Channel::CurrentA,
        Limits {
            max_abs: 4,
            rms: 3.0,
            time_ns: 5,
            min_valid: 2,
        },
    )])
}

#[test]
fn signed_bias_rms_and_max_are_independent() {
    let measured = [record(1, 100), record(2, 200)];
    let simulated = [record(1, 102), record(2, 196)];
    let result = compare(&measured, &simulated, &limits()).unwrap();
    let m = result[&Channel::CurrentA];
    assert_eq!(m.max_abs, 4);
    assert!((m.bias + 1.0).abs() < 1e-12);
    assert!((m.rms - 10.0_f64.sqrt()).abs() < 1e-12);
    assert!(!m.pass);
}
#[test]
fn exact_records_pass_and_timestamp_error_fails() {
    let measured = [record(1, 100), record(2, 200)];
    assert!(compare(&measured, &measured, &limits()).unwrap()[&Channel::CurrentA].pass);
    let mut simulated = measured;
    simulated[1].available_ns += 6;
    let m = compare(&measured, &simulated, &limits()).unwrap()[&Channel::CurrentA];
    assert_eq!(m.max_time_ns, 6);
    assert!(!m.pass);
}
#[test]
fn missing_and_duplicate_records_are_rejected() {
    let records = [record(1, 100), record(2, 200)];
    assert!(matches!(
        compare(&records, &records[..1], &limits()),
        Err(CompareError::Coverage)
    ));
    let duplicate = [records[0]; 2];
    assert!(matches!(
        compare(&duplicate, &duplicate, &limits()),
        Err(CompareError::Sequence)
    ));
}
#[test]
fn invalid_values_are_not_silently_zero_or_discarded() {
    let measured = [record(1, 100), record(2, 200)];
    let mut simulated = measured;
    simulated[1].validity = Validity::Unavailable;
    simulated[1].value = None;
    let m = compare(&measured, &simulated, &limits()).unwrap()[&Channel::CurrentA];
    assert_eq!(m.valid, 1);
    assert_eq!(m.validity_mismatches, 1);
    assert!(!m.pass);
    simulated[1].value = Some(0);
    assert!(matches!(
        compare(&measured, &simulated, &limits()),
        Err(CompareError::Malformed)
    ));
}
#[test]
fn matching_faults_do_not_satisfy_valid_coverage() {
    let mut records = [record(1, 0), record(2, 0)];
    for r in &mut records {
        r.validity = Validity::Fault;
        r.value = None;
    }
    let m = compare(&records, &records, &limits()).unwrap()[&Channel::CurrentA];
    assert_eq!(m.validity_mismatches, 0);
    assert_eq!(m.valid, 0);
    assert!(!m.pass);
}
#[test]
fn malformed_time_and_unconfigured_channel_fail() {
    let mut records = [record(1, 100), record(2, 200)];
    records[0].ready_ns = 0;
    assert!(matches!(
        compare(&records, &records, &limits()),
        Err(CompareError::Malformed)
    ));
    records[0] = record(1, 100);
    records[1].channel = Channel::Angle;
    assert!(matches!(
        compare(&records, &records, &limits()),
        Err(CompareError::Coverage)
    ));
}
