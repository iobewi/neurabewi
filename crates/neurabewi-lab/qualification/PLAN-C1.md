# SIM-08C1 — Configurable physical bench

Base qualified B4c R1 a570598ae305372ebfbf8ad307a712e1250a6e7b.
Editable motor, total inertia, gravity coefficient, initial angle, thermal,
bridge and DC source/capacitor parameters. Schema v1 full required editable
profile, nominal defaults exactly inherited. Source can be isolated or
Thevenin with optional reverse current. Units SI, no hidden mass/arm
inference. Static acquisition profile, PWM 50 us, substeps and sensor
topology unchanged; B4b one-publication-per-cycle guarantee unchanged.
No changes to stepper-sim. Hardware/acquisition configuration deferred
to C2; experiment recording/replay later. JSON exports contain editable
physical parameters only, not a complete validated bench artifact.
GET/POST /api/configuration, GET /api/configuration/nominal.
Apply only paused and matching generation; build candidate before
replacing session. Reject invalid constructor inputs, leave current state
intact. Accepted apply resets time/commands/trace rings, increments
generation, publishes before ack. Reset retains active configuration.
Browser draft independent, import/export local files, explicit confirmation.
Construction validity is not a guarantee of stable future trajectories.

Targeted qualification: fmt, clippy, lab release tests; nominal defaults
compare against qualified baseline on one short command sequence; change
physical settings and confirm actual behavior, reset retains settings,
invalid/running/stale generation rejected without state change; browser
import/export and apply. No full historical campaign. No merge.

## R1
Frontend only: clear the file picker before parsing (same file can be retried),
retain draft across dialog close/open, explicit generation refresh without
replacing the draft; confirm if the active profile changed externally.
Reload active explicitly replaces the draft after confirmation.
Keep constructor validation and runtime solver protections; no arbitrary
physical bounds. Zero loss coefficients are legitimate idealizations.
An isolated DC link may discharge until the model's positive-bus domain
ends; this is a runtime fault, not a configuration import defect.
Targeted check: JS syntax, retry same invalid then corrected file, stale
409 with draft retained through close/open and generation refresh, apply
with new generation; external profile change confirmation. No replay.
