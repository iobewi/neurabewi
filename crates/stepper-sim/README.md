# stepper-sim

Host-only physical plant for NeuraBeWI, independent of neural-core and actuator hardware.
Uses the shared hardware crates; all tests live outside the functional source.

## Model

Two-phase bipolar permanent-magnet equivalent with 50 electrical cycles/rev
(200 full steps/rev). Phase fluxes are proportional to cos(p*theta), sin(p*theta).
Back EMF: eA = -Kt*w*sin(phi), eB = Kt*w*cos(phi).
Torque: Kt*(-iA*sin(phi)+iB*cos(phi)); electrical/mechanical coupling is reciprocal.
Each substep uses classical RK4 on the five coupled states (iA, iB, theta,
omega, temperature). Each stage evaluates resistance, electrical derivatives,
torque, acceleration and copper heating at the same intermediate state.
State exposes instantaneous torque and back EMF satisfying eA*iA + eB*iB = T*w.
The stationary RL response is approximate, not analytically exact; the
historical numerical tolerances remain unchanged.
The thermal model is one lumped node
with copper losses and ambient cooling. Gravity uses -m*g*l*sin(theta);
parent torque is a separate external input. Arm inertia must be included in total inertia.

Drive is signed Q15 averaged terminal voltage, not PWM pin commands. Zero voltage
models an ideal shorted winding, NOT a disconnected/coasting bridge.
No automatic commutation or position controller. The simulator never supplies a
reward or privileged position to the child. Motor::observe is for parent/observer;
Motor::perceive provides only quantized electrical and thermal channels.
The future lab MUST enforce this separation at the controller interface.

## Switched bridge and common DC bus

The bridge module uses the actual hw-hr8833 duty and pin contract.
The original Q15 and ideal switched APIs remain available for numerical
qualification. The diode API supports coast and fast decay with event
localization. PoweredMotor adds a common capacitive DC bus, explicit
driven/brake path resistances and optional resistive source/sink.
It integrates motor, bus voltage and electrical work at the same RK4 stages.
The bus can rise during regeneration; a source-only supply cannot absorb
current. Effective path resistance is supplied by the caller, including
the effect of parallel bridges. No implicit calibrated component values.
Use PoweredMotor::observe only for the privileged observer. Actual sensor
perception of the dynamic bus will be integrated in the timed sensor path.

## Qualification

cargo test -p stepper-sim
cargo test -p stepper-sim --release

The illustrative parameters are not a calibrated NEMA17 model: resistance is inferred
from 4.1 V / 1.5 A; all other electrical, mechanical, thermal and detent values are
candidate values. 4.1 V is a candidate ideal DC bus, not a measured bench voltage.
No physical validation has been performed. Substep convergence must be qualified
over operating envelopes, including high speed and stiff mechanical loads.

## Numerical envelope

The default maximum substep is 10 µs. Local characteristic rates times the
substep must not exceed 0.1: electrical, viscous, electromechanical, detent,
gravity, electrical angular speed, magnetic stiffness and thermal rates.
For 50 electrical cycles/rev, the speed guard alone gives 200 rad/s at 10 µs;
other guards may be more restrictive. Static coupling and thermal products
must be normal finite floating-point values; extreme parameters that cannot
be represented reliably are rejected at construction.
The rotor uses a local angle in `[-π, π)` and a signed 64-bit turn counter.
RK4 stages stay in one continuous coordinate. Each candidate endpoint is
rebased after the RK4 checks, and an overflowing turn counter rejects the step
transactionally. The electromagnetic, detent and gravity terms depend only
on the local angle. The old ±1000 rad cutoff has been removed.

`State::angle_rad` is still the unwrapped angle in radians. Its `f64` spacing
grows at large magnitudes, so tiny movements can disappear from this display
even while the rotor and its encoder keep moving. Beyond 2^53 accumulated turns,
the display projects the integer turns alone to stay monotone across wraps.
The initial unwrapped input
must be finite and have a magnitude below 2^50 turns. The local angle's
spacing is at most about 4.4 × 10⁻¹⁶ rad. Integration and rounding errors can
still accumulate with simulated time. The AS5600 samples the local angle and
its tracker retains its independent cadence and displacement limits.

These are conservative local numerical guards, not a proof of global
stability or a physical safety limit. A rejected step leaves the state intact.

Determinism is expected on identical builds/platforms, not bit-identical across libm implementations.

Missing: transistor switching losses, dead time, current chopping/protection,
calibrated supply behavior, sensor noise, ADC/ADS1115 timing, NTC response, dry friction, backlash,
mechanical stops, spatial magnetic harmonics, saturation and physical calibration.
No safety guarantee. Do not treat simulated limits as physical protection.
The floating-point implementation must never enter neural-core or its ESP32-P4 firmware.

## Hardware baseline

The simulator is integrated with the workspace at f82dca611a147f8a4a78a9ff8f4eac0bae9cb509.
The hardware module derives plant parameters from hw_stepper::StepperMotor and explicit environmental parameters. The old experimental parameters and ideal Q15 perceptions remain test fixtures, not the integration contract.
The legacy averaged slow-decay adapter rejects Coast and fast decay; use the switched diode or powered bridge API for those modes. INA240, differential RC/ADS1115, NTC and AS5600 conversion helpers reuse the hardware crates. These are instantaneous adapters, not yet a complete virtual acquisition chain. The lab must not use ideal truth or ideal Q15 fixtures as a substitute for the real sensor path. Next: timed acquisition and fault propagation, then end-to-end equivalence.
