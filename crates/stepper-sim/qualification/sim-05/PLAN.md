# SIM-05 — Virtual time and acquisition primitives

Baseline SIM-04: `801f4ef16ed2b7a81e2ea70c41f223e1d9308efd`.

The authoritative clock uses integer nanoseconds. Physical integration
receives only local elapsed intervals. PWM edges are rounded to the
nearest nanosecond from the shared HR8833 duty contract; right-limit
states are used within half-open cycles. Legacy continuous PWM remains
unchanged. Explicit current apertures may be separated and guarded
against switching edges. No assumed MCU conversion rate.

Point observations record sequence, aperture, ready and publication
times. A held observation is not a new sample. The consumer must check
age and validity (including the sensor-specific saturation flags).

Four RC nodes are advanced on explicit held terminal intervals.
The same exponential yields both endpoint and exact interval mean.
ADS single-shot windows use a rectangular average of conditioned pins;
this is an explicit approximation, not the actual digital filter.
The nominal conversion duration comes from hw-ads1115. One conversion
or unread result at a time; ALERT/RDY generated exactly once, ticket
retained, publication occurs at actual read. Abandonment requires
explicit resync after completion. The caller must invalidate the affected
channel after a lost alert or failed read. Pin-range faults during a
window invalidate it even if the average is within range.

## Qualification

Eight new tests: clock/age/point publication, PWM edges and guard,
RC integral and partition, ADS window across a terminal edge,
multiplexing/ticket identity, abandon/resync, transient pin fault,
transactional interval rejection. All 72 historical tests remain.
Expected 80 tests in Debug and Release, fmt and clippy PASS, 63 historical
non-timing CSVs identical. No generated evidence committed.

## Integration boundary

These are acquisition primitives, not a fully connected laboratory.
The caller drives the virtual clock and splits plant intervals at
physical/acquisition events, supplies held pin voltages, samples
currents at the chosen apertures and publishes observations.
SIM-06 must enforce that orchestration, per-channel freshness and
sequence rules, and child/parent access separation. No fabricated
common-mode voltage for floating windings, no copper-to-surface
temperature substitution. No calibrated jitter, ADC aperture, ADS
digital-filter kernel, thermal contact or physical safety model.
