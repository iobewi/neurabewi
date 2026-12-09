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

## SIM-02c — remaining work

The ideal absorbing bus and constant diode drops are not calibrated.
Add measured on-resistance, supply dynamics and loss/energy accounting
as required for the experimental hardware. Internal current
chopping, protection, dead time, losses and supply dynamics are not yet
implemented. No automatic commutation or controller.
