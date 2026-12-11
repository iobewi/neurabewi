# SIM-07A — Physical validation preparation

Numerically qualified baseline: `fbb955db56c1af5a1e2c73150e0a7a901781141d`.
No physical measurement has yet been supplied. SIM-07 is not PASS.

## Scope and dependencies

Reuse the existing HW-01..HW-13 plan in docs/src/05-qualification/02-plan-materiel.md.
HW-10 is a blocking prerequisite before parent stimulation or autonomous
exploration. For initial manually bounded commissioning, obey the separate
safety protocol in docs/src/04-materiel/10-securite.md. No actuator command
is issued by SIM-07A. Do not energize an unverified setup.

The NEMA17 listing gives 2.7 ohm, 4.7 mH, 1.5 A and 4.1 V nominal;
these are not measured values. The SIM-01 experimental parameters are
illustrative and must not be interpreted as the measured motor.

## Measurement sequence

| Stage | Existing HW tests | Evidence / identification |
|---|---|---|
| A0 | HW-01/02 | Inventory, exact motor and module references, continuity, R/L of both windings with test temperature/frequency and instrument uncertainty |
| A1 | HW-03/04/10 | Supply topology, independent stop and protection, safe limited-energy truth-table verification; actual brake rail and VM behavior |
| A2 | HW-05/06/07/08/09 | Independent references for INA gain/offset, divider and RC, ADC codes, bus, NTC surface and encoder orientation/zero |
| A3 | HW-12 | Common trigger, aperture/ready/publication timestamps, latency/jitter, missing records and conversion sequence |
| B1 | HW-02/04/05/06/07 | Bounded fixed-rotor excitation, current rise/decay, path resistances, diode drop, floating common mode and source impedance |
| B2 | HW-09/10/11/13 | After safety gate: controlled mechanical response, back-EMF versus speed and angle, inertia/friction/detent, thermal transient, regeneration |
| C | HW-12/13 | Held-out repeated traces using frozen parameters, distinct from identification runs |

Record actual measured terminal voltages, current and bus with independent
instrumentation where available, not only the MCU's reconstructed values.
Do not connect grounded oscilloscope probe clips to switching motor
terminals; use appropriate differential/isolated measurement equipment
and preserve protective earth. Stop if current, voltage, temperature,
mechanical motion or safety status leaves the operator-approved envelope.

Estimate R from DC winding voltage/current (exclude bridge and shunt
drops), L from current slope or RL transient at fixed rotor and documented
temperature, Kt from independent back-EMF/speed or torque measurement,
not holding torque alone. Record each phase separately; a significant
asymmetry may invalidate the shared-R/L model and must not be averaged
away without a justified error budget. Identify thermal contact/surface
lag separately from copper temperature. No unconstrained parameter fit.

## Trace contract

Keep raw instrument files, MCU capture, configuration and calibration
locally, with hashes. Each campaign records run ID, hardware identity,
firmware SHA, simulator SHA, calibration ID, instrument uncertainty,
clock origin/synchronization error, PWM commands and actual edge times,
initial state, measured VM, load, surface temperature, and safety events.
Mark each run as identification or held-out validation before fitting.

For reconstructed comparison records use channel, sequence, start_ns,
ready_ns, available_ns, validity, value. Units: microampere, microvolt,
centidegree Celsius, unwrapped encoder code. Only valid records have a
value; preserve raw clipped/faulted codes in the separate raw capture.
Fault detection may use ready_ns as documented in SIM-06.
Export actual acquisition events, not duplicated held snapshots.
Normalize measured and simulated clocks to an independently established
trigger; never optimize alignment on held-out traces. Pair by channel and
sequence, reject unmatched records; report gaps in raw acquisition
sequences separately (matching gaps do not prove capture completeness).
The comparison module is not a trace parser or simulator replay driver.

## Acceptance

SIM-07A: compile and qualify six synthetic comparator tests. They are
not physical validation. No existing plant/sensor code changes.
SIM-07B: obtain actual captures and identify parameters with uncertainty,
freeze the configuration and per-channel max/RMS/timestamp limits and
minimum valid counts before held-out testing.
SIM-07C: compare independent traces, report signed bias, RMS/max error,
validity mismatches, timing error and coverage. Report repeatability,
measurement uncertainty, and raw data loss separately. No PASS on missing
required channels, insufficient valid observations, unexplained faults,
or thresholds exceeded. Do not set limits retroactively to pass a run.

The current comparator uses exact channel/sequence pairing. It does not
fit parameters or handle arbitrary sample-rate alignment. Native export
and replay adapters must be implemented after the real capture interface
and timing are established. No firmware or real-board access is assumed.
No generated artifacts committed.
