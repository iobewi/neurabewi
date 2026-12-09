# SIM-04 — Sensor transfer laws

Baseline SIM-03: `66c329c3e77baf33b6c5e03bd54c7e3b70f44fed`.

The physical sensor module adds explicit forward analog transfer and
quantization, reusing integer reconstruction from hw-ina240, hw-ads1115,
hw-rc-divider, hw-ntc and hw-as5600. Legacy ideal Q15 fixtures remain
unchanged for regression. All quantities crossing the acquisition
boundary are raw codes, reconstructed integers and validity information.

## Channels

- INA240: shared gain/shunt/reference, analog clipping before SAR
  quantization, clipping propagated through reconstruction. ADC resolution
  and effective full scale are explicit, not calibrated ESP32-P4 values.
- ADS1115: separate conditioned pins with explicit valid range, signed
  PGA quantization and preserved ticket. Settled matched differential
  shortcut has no common-mode guarantee.
- RC: exact held-input first-order response, independent state per pin.
  Mismatch is permitted. No automatic integration of plant PWM edges yet.
- Bus: actual bus voltage supplied as a scalar through divider and SAR.
  The measurement component never receives the privileged plant state.
- NTC: independent beta forward law using supplied surface temperature;
  shared divider and table reconstruct integer centidegrees. Rail and
  table-range faults remain explicit. No assumed copper-to-surface mapping.
- Parent: ideal wrapped 12-bit angle, shared AngleTracker for multi-turn
  tracking. No parent angle in a child measurement type.

## Acceptance

Nine new external tests: SAR, current chain, ADS signed conversion,
pin-range checks, RC response, RC mismatch, dynamic bus, NTC and encoder.
All 63 historical tests and nine new tests pass in Debug/Release, fmt and
Clippy -D warnings pass, 63 historical CSVs remain byte-identical.
No generated artifacts committed. No tests executed by implementation author.

## Remaining integration

SIM-05 owns the common virtual clock, edge-driven filter updates and
conversion windows, PWM-synchronized SAR, ADS single-shot scheduling,
ALERT/RDY, channel sequence, age and faults. The differential plant does
not supply individual terminal common-mode voltages; do not fabricate
them, particularly during floating coast. The NTC measures motor surface,
not copper: contact and thermal lag remain to be characterized. Noise,
offset, bandwidth, shunt loading, divider loading, ADC nonlinearity,
encoder magnetic status and physical calibration are not claimed.
The four-point NTC table used for the tests is deliberately sparse and is
not a production calibration table. The measured interpolation error in
that fixture is about 4.5 K, distinct from ADC quantization error.
No safety or controller logic is introduced.
