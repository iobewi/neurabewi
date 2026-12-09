# SIM-02 — HR8833

Baseline SIM-01: C5.3, `c975dfa35a9b5ecc00c93ce621b3f780a636d6dc`.

Reference: hw-hr8833 and HR8833-S402-V1.2, pp. 8–11
(https://datasheet.lcsc.com/lcsc/2504101957_Jiaxing-Heroic-Elec-Tech-HR8833MTE_C128666.pdf).

## SIM-02a — ideal switched driven/shorted modes

Use two logical bridges, one per winding. Reuse Excitation::duties(), with
synchronized active-high, edge-aligned inputs. Integrate at every input
transition. Forward/Reverse apply exact ±VM; Brake shorts the winding.
No Q15 quantization in the new path. Legacy averaged API remains unchanged.
A full PWM period is transactional; any unsupported coast interval rejects it.
The observation at the end of the period is the left limit, not the next edge.

Qualification: all 35 SIM-01 tests and CSV unchanged; six new tests cover
truth table, exact rail symmetry, piecewise analytic RL, PWM endpoints,
two-phase edge ordering and rollback. Run fmt, clippy and Debug/Release
with --locked. No claim of execution yet.

## SIM-02b — candidate

The explicit diode API takes a constant nonnegative drop per body diode.
For coast with nonzero current the terminal voltage is opposite its sign,
with magnitude VM + 2 Vd. At zero current the winding floats with terminal
voltage equal to its back EMF until the clamp is exceeded. RK4 uses the
same coupled plant and holds the conduction path fixed within each segment.
Half/end samples bracket events and bisection locates the first crossing;
only a bracketed diode event projects current to zero. This does not
guarantee detection of an unbracketed grazing excursion. The bounded event
loop fails transactionally if it cannot complete. The original APIs keep
their rejection contract so SIM-02a tests and legacy behavior are preserved.

Seven external tests cover analytical decay and extinction at three steps,
continuity/polarity, fast PWM, generator onset, energy balance including
ideal bus return and diode loss, invalid diode parameters, and open rest.
Re-run the 41 previous tests and compare the 63 historical CSVs.
No tests have been executed by the implementation author.

## SIM-02c — powered bridge candidate

Use a common ideal capacitor C, an isolated or resistively connected voltage
source (with explicit permission to sink current), constant diode drops and
effective total logical-bridge MOSFET resistances for driven/brake paths.
All are explicit parameters, not datasheet defaults or measured values.

For each phase, positive bus current means draw. Forward: v = Vbus - Ron*i,
j = i. Reverse: v = -Vbus - Ron*i, j = -i. Brake: v = -Rb*i, j = 0.
Coast conducting: v = -sign(i)*(Vbus + 2Vd), j = -abs(i).
Open: v = back EMF, j = 0. At an event, use the actual stage bus voltage.

C*dVbus/dt = Isource - jA - jB. Source current is (Vs - Vbus)/Rs,
limited to nonnegative current for a source-only supply, or zero when
isolated. The motor and bus plus six energy integrals share a generic
RK4 kernel. PWM edges and diode event search are shared with SIM-02a/b.
The rigid-bus APIs and original five-state plant path remain supported.

Energy accounting: signed upstream source work, source resistor heat,
MOSFET heat, diode heat, gross bus draw and gross bus return. Copper heat
stays in the original winding thermal node; no bridge thermal node yet.
The balance is delta capacitor energy = source work - source loss -
gross draw + gross return. Gross integrals use RK4 quadrature and may
lose formal order at current sign changes. The accepted diode grazing
limitation remains. Positive bus voltage and local numerical envelope
are enforced, not physical undervoltage/overvoltage protection.

Eight new external tests: independent RLC driven transient, brake decay,
RLC diode extinction with capacitor rise, source RC and reverse blocking,
generator onset on a dynamic bus, total two-phase PWM energy balance,
transactional depletion rejection, invalid parameters. Re-run all 49
historical tests and compare the 63 historical CSVs. No tests have been
executed by the implementation author.

Not included: switching losses, dead time, intrinsic current chopping,
OCP, UVLO, thermal shutdown, source regulation, wiring inductance, ESR,
or calibrated hardware. Do not equate the positive-voltage rejection with
a physical protection circuit. These behaviors require measured/reference
parameters and a separate qualification if needed. No automatic commutation.
