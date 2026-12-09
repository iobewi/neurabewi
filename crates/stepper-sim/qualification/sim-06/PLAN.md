# SIM-06 — Integrated virtual bench

Baseline SIM-05: `03b842277404c6cd0c5e8134e3017b059bee9498`.

## Contract

The independent Bench owns a PoweredMotor, an AdsTiming, integer clock,
current/bus/temperature/encoder acquisition schedules and publication
slots. Child commands are two shared Excitations; parent stimulation is
external Load, not a digital educational message. No policy/controller
or learner is implemented. ChildFrame carries only integer current,
phase voltage, bus and surface temperature observations; ParentFrame
only encoder observations. The privileged bench is not passed to either
controller. This is a typed interface, not sandboxing arbitrary code.

Each cycle is transactional. The timeline is split at PWM edges,
maximum held-input intervals, point apertures, publication ticks, ADS
completion/read and discarded-alert events. Shared SAR apertures are
serialized conservatively even at different cadences; point conversion
and publication must finish within the PWM period. ADS spans periods.
The previous observation remains in Latest until actual publication;
pending values are separate. Age and sensor-specific validity classify
each channel as Missing, Invalid, Stale or Fresh. Invalid samples replace
older valid ones. No fabricated zero or new sequence on re-reading.

ADS alternates phase channels after each completed read, retaining its
ticket across the configured I2C delay. Abandonment invalidates the
affected channel immediately and schedules the physical late alert if
conversion was ongoing. The abandoned alert is discarded and counted;
resync is explicit at a cycle boundary, after physical completion.
No automatic timeout or stochastic I2C failure is assumed: the bench
caller can abandon an outstanding conversion/read.

## Physical closure and limitations

Terminal pairs are derived from the same powered path selection using
a symmetric split of total conduction resistance and explicit brake
rail assumption. Diode paths use the existing constant drops. Open
winding common mode is an explicit optional experimental input. If
unknown, the corresponding RC history becomes unavailable until the
caller reestablishes capacitor initial conditions; do not silently
assume a potential or a reset. The other phase remains operational.
R1 records accepted fixed-path integration segments, including the
localized diode extinction/onset boundaries. Both endpoints use the
same path (left limit at a transition). Sensor integration uses their
midpoint voltage as a held input, with fractional-nanosecond local
durations and no rounding of internal events. Smooth-path approximation
remains and must be qualified by refining max_hold_ns. The plant integrator itself is
unchanged. The integer clock is authoritative; plant time_s remains a
floating accumulated diagnostic.

Surface temperature is an optional independently supplied physical
input, never a substitution of copper temperature. No calibrated
surface thermal/contact model is claimed. Missing surface temperature
produces an invalid observation. A real floating common-mode and surface
thermal model or measured replay is still needed for those channels in
unrestricted experiments. The bus ADC remains a settled-divider model.

## Acceptance

Ten new external tests: terminal pairs, static plant equivalence and
separate apertures, slow-channel age, ADS publication/retention,
late alert/resync, missing physical inputs, RC history recovery,
electrical symmetry/non-leakage, transactional cycle rejection,
shared SAR and guard faults. Expected 90 tests (80 prior, 10 new).

Because timing.rs changes, rerun SIM-05 and SIM-04 in addition to
SIM-06; run full Debug/Release and historical CSVs once before final
integration. No generated evidence committed. No hardware calibration
or physical safety guarantee. No SIM-07/08 work in this change.

## R1 differential acceptance

The initial campaign found about 966 LSB mean error in discontinuous
fast decay at 5 us. This is not accepted. The new regression requires
at most 5 LSB per phase-A result versus 312 ns in its explicit 20%
fast-decay fixture, with actual regeneration and extinction. Repeat the
original three diagnostic scenarios and report max/mean errors and
runtime. Verify accepted plant trajectories are unchanged at equal
partitions. Re-run SIM-02c, SIM-04, SIM-05 and SIM-06 plus historical
CSV comparison, since the accepted-segment instrumentation changes
power.rs. Two added tests: 12 SIM-06, 92 total expected. For arbitrary
read latency, filter reset requests are serviced at the next idle
instant before starting a new conversion; the provided capacitor state
must be applicable then. Abandonment fault records use t_ready as the
fault detection timestamp, not physical completion (invalid value).
