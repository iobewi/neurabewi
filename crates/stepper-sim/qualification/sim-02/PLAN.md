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

## SIM-02b — remaining work

Coast and fast decay require diode conduction with opposing terminal voltage,
zero-current events and a floating winding (including generator conduction
if back EMF exceeds the bus clamp). Do not approximate these as Brake or
reset a nonzero current at a switching edge. Preserve current continuity,
verify return of energy to an ideal absorbing bus and distinguish that
assumption from real bus capacitance. Explicitly parameterize diode drops
and on-resistance before claiming physical fidelity. Internal current
chopping, protection, dead time, losses and supply dynamics are not yet
implemented. No automatic commutation or controller.
