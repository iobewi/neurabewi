# SIM-08B4a — Shared zoom and active commands

Base B3 R3 e788eb3089875f3ee83343c067efd5c1bb75fcf7.
This is the first independently qualified B4 lot, not the complete
perception implementation. Existing child/parent debug displays remain
until B4b. No change to physical plant, acquisition or trace API.

All existing scopes share X/Y zoom and independent X/Y position sliders.
X zoom defaults to following the right edge, Y centered. Automatic scale
restores the full extent. Full-capture stats explicitly remain full-capture
stats. Zoom only changes the viewport; no new HTTP requests, no additional
resolution, no changes to capture records. At aggregate boundaries the
whole intersecting bucket's observed extrema are displayed; cannot infer
within-bucket timing. Y clipping is deliberate. Default zoom preserves
previous rendering. Cursor follows viewport coordinates, including detail
relative origin. Resolution change restores full scale.

Active command displayed independently of draft. External mutations do
not overwrite drafts within the same generation. A reset, including an
external reset, invalidates the previous generation and synchronizes the
draft to the new active command. Synchronize explicitly copies active command.
ReleaseTorque is a server-side atomic mutation of torque alone, queued
and published before acknowledgement; preserves active phase modes/duty.
UI updates only draft torque on release, leaves phase drafts unchanged.

Qualification: fmt/clippy, 9 tests debug/release, JS syntax, browser.
Check all scope types zoom X/Y and pan X/Y, default scale oracle unchanged,
viewport cursor, relative/absolute time, partial buckets at edges,
resize in frozen view DPR1/2, freeze/resume, reset, no extra requests.
Compare scope.rows before/after zoom; check no artificial resolution.
Check external command changes, unsaved draft, synchronize/apply, release
with divergent phase drafts and concurrent client phase updates, reset.
Verify phase duty/mode unchanged at release, torque zero, ack ordering.
No B1/B2 historical campaign; targeted B3 graphical oracle and ordinary
latency checks. No merge or B4b until review.