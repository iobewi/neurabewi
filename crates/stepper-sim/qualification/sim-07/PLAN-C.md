# SIM-07C — Final numerical simulator qualification

Reference f6b9e5e422dd903608cd13388d46bdf4b636a193: SIM-07B PASS,
105 tests Debug/Release and 63 historical CSVs unchanged (reported).
SIM-07A comparator remains available; physical validation deferred.
SIM-08 is the separate human-facing web dashboard, experiment execution,
recording, replay and reports. Neural learning validation is later.

## Monitor contract

Opt-in observer-only four-pin endpoint monitor, A+/A-/B+/B-.
Bounds independent of the selected conversion range; test example
-0.3..3.6 V assumes 3.3 V supply. Explicit limits, no hardware safety
claim, no ADC clamp and no feedback to child/parent or plant.
Track known endpoint extrema, sampled excursion episodes, sum of
durations of flagged segments (either endpoint outside), unknown
history duration. This duration is not exact time outside bounds;
coupled RC interior extrema are not guaranteed. Reset discontinuities
and unknown histories are not interpolated. No unbounded log allocation.

## Qualification

Four ordinary new tests plus one ignored opt-in endurance test.
Run fmt/clippy and full suite Debug/Release; expect 109 passed plus
one ignored (105 previous plus four). Run ignored endurance separately
in Release, 1.2 million 50-us cycles = 60 virtual seconds per copy.
Both monitored and unmonitored benches follow the same seeded sequence
of bounded irregular PWM/coast/brake and mechanical perturbations.
Compare frames every cycle, selected ground truth fields bitwise,
integer clock and final monitor coverage. This is a stress fixture,
not a controller, neural learning or actual physical qualification.

Independent diagnostics:
- Confirm all four pin statistics with a direct endpoint trace oracle,
  including idle, nonselected, unknown, reset and transactional failures.
- Repeat generator startup from SIM-07B and report minimum and flagged
  durations; compare to refined reference, no fabricated exact duration.
- Compare legacy CSVs, full trajectories and all energy fields.
- Sweep at least three motor R/L configurations and three seeds, vary
  divider mismatch, supply impedance, thermal coefficients and loads
  separately within numerical envelope; document all choices and errors.
- Run at least 60 virtual seconds, report wall time, peak RSS, observed
  voltage/current/temperature/angle extrema, validity counts and failures.
  Record identical run replay on same build/target; no cross-platform
  floating-point bit identity claim. If angle reaches +/-1000 rad or
  stability guards reject a step, retain the failure, do not relax guards.
- Verify rejected cycles rollback monitor together with plant/acquisition
  state. No threshold tuning to manufacture PASS.

The 60-s stress test uses artificial bounded excitations, not a desired
motion/current target or proof of autonomous learning. Existing
unmodeled electrical clamps, sensor noise, dry friction, thermal contact
and actual hardware parameters remain limitations. No GUI or report
generator in SIM-07C. Keep generated traces outside repository.
