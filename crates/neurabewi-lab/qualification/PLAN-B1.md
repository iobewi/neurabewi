# SIM-08B1 — Accepted physical segment observation

Base: SIM-08A PASS, 1da5bc0be5ac70083f201f76c85c5678afed1bb5.
Observer-only API, no new physics, no controller feedback.

The enclosing integer held interval is authoritative; fractional offsets
and durations use the same normalized durations as ADS integration.
Current [endpoint][phase], differential voltage [phase][endpoint],
bus [endpoint], conditioned ADC pins [endpoint][pin].
A segment uses the same physical path at both ends; a diode event may
project the next initial state. Never join across a voltage discontinuity
as if it were a continuous ramp. Endpoint extrema are sampled extrema,
not certified continuous-time extrema. For floating paths the differential
voltage is back EMF, not an invented common mode. Unknown pin history
remains absent. Logical drives are not physical diode path identifiers.

Only successful complete cycles return the trace. No trial RK or event
search points. Existing child and parent interfaces unchanged.
B1 is the instrumentation API only; B2/B3 will consume it in the lab.

Qualification: fmt/clippy, 113 ordinary stepper-sim tests and one ignored
endurance test, 4 lab tests, Debug/Release. Verify 63 legacy CSVs and
historical trajectories. Compare traced and untraced full state, frames,
diagnostics and pin stats bitwise. Exercise fast/slow PWM, brake/coast,
generation, fractional diode transitions, unknown/reset and rollback.
Independent endpoint oracle: verify differential voltage with accepted
path equations and pin endpoints with RC model, time coverage with
integer interval boundaries. Measure observed/unobserved throughput
and segment counts. No requirement for real-time simulation.
Do not rerun SIM-07C long endurance unless a regression appears.
No dashboard or transport changes in B1. Keep generated traces outside git.
