# SIM-08C2 — Acquisition configuration

Base qualified C1 R1 2d019820ed243a5d87ed20783b6082b4caa432dd.
Schema v2, explicit required fields; v1 imports rejected, no silent migration.
Shared INA/SAR and matched phase dividers; independent VM divider.
Configurable gain, shunt, rails, ADC bits/full scale, ADS PGA/rate/read/age,
NTC physical beta law, divider, parent delta, PWM and five point schedules.
Fixed NTC calibration table, fixed ADS absolute monitor bounds, fixed
brake rail and initial RC state, static VM/NTC sensing (no RC dynamics).
No claim of hardware calibration. Sensor topology unchanged.
PWM period less than ADS conversion time, point schedule validated by
Bench::new. Nonzero phase C and floating RK4 rate check; no new solver.
Rings and sampling stride remain bounded in cycles; time spans change
with PWM. State API period_ns, frontend uses it before generation reset.
No new dependencies. Nominal values preserved.
Targeted qualification: fmt/clippy/lab release tests, JS syntax; nominal
short bitwise comparison, one changed period and acquisition profile
against independent frames and actual plot timestamps; invalid schedule,
gain/rate/shunt/RC rejected transactionally; JSON import/export and reset.
No historical replay or merge.
