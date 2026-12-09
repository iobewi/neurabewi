# stepper-sim

Host-only physical plant for NeuraBeWI, independent of neural-core and actuator hardware.
No dependencies; all tests live outside the functional source.

## Model

Two-phase bipolar permanent-magnet equivalent with 50 electrical cycles/rev
(200 full steps/rev). Phase fluxes are proportional to cos(p*theta), sin(p*theta).
Back EMF: eA = -Kt*w*sin(phi), eB = Kt*w*cos(phi).
Torque: Kt*(-iA*sin(phi)+iB*cos(phi)); electrical/mechanical coupling is reciprocal.
Each phase integrates RL under frozen EMF and temperature over each substep.
Mechanical integration is semi-implicit Euler; thermal model is one lumped node
with copper losses and ambient cooling. Gravity uses -m*g*l*sin(theta);
parent torque is a separate external input. Arm inertia must be included in total inertia.

Drive is signed Q15 averaged terminal voltage, not PWM pin commands. Zero voltage
models an ideal shorted winding, NOT a disconnected/coasting bridge.
No automatic commutation or position controller. The simulator never supplies a
reward or privileged position to the child. Motor::observe is for parent/observer;
Motor::perceive provides only quantized electrical and thermal channels.
The future lab MUST enforce this separation at the controller interface.

## Qualification

cargo test
cargo test --release

The illustrative parameters are not a calibrated NEMA17 model: resistance is inferred
from 4.1 V / 1.5 A; all other electrical, mechanical, thermal and detent values are
candidate values. 4.1 V is a candidate ideal DC bus, not a measured bench voltage.
No physical validation has been performed. Substep convergence must be qualified
over operating envelopes, including high speed and stiff mechanical loads.
Determinism is expected on identical builds/platforms, not bit-identical across libm implementations.

Missing: actual HR8833 bridge truth table, decay/coast modes, switching/current limiting,
supply dynamics, sensor noise, ADC/ADS1115 timing, NTC response, dry friction, backlash,
mechanical stops, spatial magnetic harmonics, saturation and physical calibration.
No safety guarantee. Do not treat simulated limits as physical protection.
The floating-point implementation must never enter neural-core or its ESP32-P4 firmware.
