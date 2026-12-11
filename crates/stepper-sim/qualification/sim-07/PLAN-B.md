# SIM-07B — Autonomous virtual plant

Baseline: 1986f9cdf066d5c71a14ed90173dffeb720abd60 (98 qualified tests).
The physical bench is not operational. SIM-07 is virtual qualification,
SIM-08 neural experiments; real hardware comparison is deferred to SIM-09.
The SIM-07A comparator remains an independent utility, not a gate.

## Autonomous floating measurement

In an open winding the lumped plant retains zero current and differential
EMF e. In the high-impedance measurement approximation, model it as an
ideal floating source. Let x,y be the actual capacitor voltages, Ra,Rb
the upper resistors, ga,gb the lower conductances and Ca,Cb capacitances.

i=(e-x+y)/(Ra+Rb), Va=x+Ra*i, Vb=y-Rb*i.
Ca*x'=i-ga*x; Cb*y'=-i-gb*y.

This satisfies terminal KCL and Va-Vb=e. Integrate both capacitor states
and their means with RK4 over each accepted fixed-path segment; EMF is
held at the mean of its endpoints. Conservative rate guard h*rate<=0.1.
Nonzero capacitors required. Driven/diode paths retain SIM-06 integration.
An explicit externally supplied common mode overrides the autonomous law.
No additional winding current, torque, diode transition or energy due to
divider loading is fed back to the plant; approximation assumes the
57-kohm measurement impedance is large compared to the winding.
No ADC protection clamp or parasitic capacitance model; out-of-range
conditioned pins remain invalid, never silently clamped to valid.
The existing pin range is configurable and must not be interpreted as
a guaranteed physical ADS1115 operating range. For exploration use
slow decay or qualify the floating operating envelope separately.

## Thermal network

Optional case node integrated in the same RK4 stages as the copper,
electrical and mechanical states. Existing Cw retained, Rw reinterpreted
as copper-to-case resistance. Cc and Rc explicit additional parameters.
Tw'=(Pj-(Tw-Tc)/Rw)/Cw
Tc'=((Tw-Tc)/Rw-(Tc-Ta)/Rc)/Cc.
Both begin at ambient. Copper resistance still depends on Tw. The
internal exchange cancels in the combined thermal energy balance.
NTC samples Tc unless explicitly overridden; ideal surface contact,
no separate sensor adhesive lag. No calibrated parameter values claimed.
Legacy single-node model and external temperature input unchanged.

## Profile and qualification

nominal_nema17 uses listed 2.7 ohm, 4.7 mH, 20 mNm detent; remaining
constants are illustrative, not inferred from holding torque.
No defaults changed for historical fixtures.

Seven new tests: nominal profile, unequal-divider KCL, analytical
matched RC modes and integral, transactional rejection, coupled
heating/cooling, invalid thermal configuration, autonomous bench
and deterministic replay. Expected total 105.

Repeat SIM-02c, SIM-03, SIM-04, SIM-05, SIM-06 and SIM-07B. Compare
historical CSVs because powered integration was modified.
Diagnostics: independent two-node thermal oracle (including combined
energy balance and steady state), unequal RC oracle, step refinement
and fast-decay/regen/negative pin fault behavior; verify legacy plant
bit identity and report speed. Do not silently relax pin limits.
SIM-07C will address long runs, parameter sweeps and experiment
reproducibility; no neural code, hardware tests or generated artifacts.
