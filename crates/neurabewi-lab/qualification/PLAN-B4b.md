# SIM-08B4b — Native perception history, nominal lab profile

Base qualified B4a R2 ac0a1b4acbae73165c25c9d101e50a0eefb5177f.
No stepper-sim changes, no controller changes, no new dependencies.
The nominal lab profile has at most one publication per channel per PWM
cycle (SAR and parent schedules, ADS single-shot duration > 50 us).
Read committed frames each cycle, detect changed observations, retain exact
publication timestamps. This is profile-specific, not a generic event hook.
Quality is sampled at cycle boundaries, not exact intra-cycle expiry.
Raw integer codes only, no reconstruction or display conversion.
Parent position/delta are native tracker values; original AS5600 register
is not exposed by ParentFrame and is not fabricated. Invalid raw codes
are preserved if available; missing/error values null. No error reason
or full native conversion payload in this first transport schema.
Child/parent debug UI remains until B4c.

One ring 40000 cycles (2 virtual seconds), page 128 cycles,
generation + cursor, explicit replace/gap, seed for held values on
replacement. Live reads may skip old records, flagged when a cursor exists.
Use /api/perceptions?generation=0&after=0&live=false for sequential reads;
live=true explicitly selects tail page. No browser polling added yet.
Shared existing two serialization slots, bounded copy, serialize outside lock.
Not a continuous lossless network recorder: all retained events are pageable;
a slow consumer may be overtaken and must display gaps.

Qualification (targeted): fmt, clippy, lab Release tests; check one nominal
run against independent per-cycle frames (all seven channels, timestamps,
raw values, invalidity, no repeats, ADS sequence alternation), ring rollover
and page recovery/reset, one short resource check. No B3/B4a replay, no
physical campaign. Format only permitted. No merge or B4c before review.
