# SIM-03 — Mechanical and winding thermal qualification

Baseline: SIM-02c, `416738c93e63a0234044398d4a22457a99dcbba5`.

The existing plant already integrates inertia, applied parent torque,
gravity, a periodic detent harmonic, viscous damping, copper resistance
feedback and a lumped winding thermal node. SIM-03 extends independent
verification of those laws without modifying the functional model.

## Mechanical references

- Constant parent torque and several fixed inertias: exact kinematics,
  both polarities, then withdrawal of the external torque.
- Rigid pendulum with a point mass: gravity coefficient m*g*l and added
  inertia m*l^2, nonlinear period from the complete elliptic integral and
  conservation of mechanical energy. Both winding circuits are open.
- Detent: transformed nonlinear pendulum with harmonic 4*p, adjacent
  stable wells, energy and period. The assumed harmonic is not calibrated.
- Distinguish a passive gravity equilibrium from an energized magnetic
  equilibrium with the same position. Compare their response to a
  transverse perturbation and verify the energy/temperature cost.

Historical SIM-01 tests already cover viscous analytical response,
thermal convolution and passive full-plant energy balance.

## Thermal references

- After current extinction: exponential cooling with tau = Cth*Rth.
- DC thermal equilibrium with nonzero copper coefficient: solve
  deltaT*(1+alpha*deltaT) = Rth*V^2/R0 and compare current and temperature.
  The accelerated thermal fixture is not a measured thermal model.

## Acceptance

All 57 historical tests and six new tests pass in Debug and Release.
Rustfmt and Clippy -D warnings pass. Historical 63 non-timing CSVs
remain byte-identical to C5.3. No new generated evidence is committed.
The author has not executed the tests.

## Scope

Load inertia is fixed at construction, not changed while rotating.
Parent action is an externally supplied torque, not a second actuator
controller. No dry friction, backlash, hard-stop contact or calibrated
coupler model is claimed. Physical safety limits, bridge temperature,
NTC sensor thermal lag and hardware calibration remain separate.
The existing numerical limits of SIM-01 and SIM-02 remain applicable.
