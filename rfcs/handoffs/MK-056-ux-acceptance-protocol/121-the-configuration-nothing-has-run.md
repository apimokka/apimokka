# Task 121 — the configuration nothing has run

**RFC:** MK-056. **Written:** 2026-12-31, architect. **Cycle:** C8, after 120.
Register: **D-82** (the carried instrumented Japanese run), and the first exercise of task 119's
derived windows; the frames task 120 changed.
Authorised by the owner, 2026-12-31.

This is a **capture task**: no source change is asked for. Per the GUI rules, the evidence plan is
stated here, before work starts, and the reason each run is being spent is stated with it.

**Why now, and it is not "the code changed".** Task 119 replaced every mandatory combination's
window with one derived from `MIN_SIZE`, so combinations 1, 3 and 4 and the carried Japanese run
are configured at **1040×700, a size this rig has never captured** — every 880×700 frame on disk
predates the floor. The rule *"do not repeat an expensive pass on unchanged code"* does not cover
this: the pass is being run because its **configuration** changed and has never been exercised,
which is a different reason and a sufficient one.

**No frame here can be byte-compared to anything.** The old combination frames were taken at 880,
so there is no diff to read. What stands in for it is each run's own internal refusals — two kept
frames never byte-identical, the ground-pixel check, the geometry guard — plus your eyes on the
frames. Say that in the write-up rather than implying a comparison happened.

---

## The evidence plan, cheapest first, and stop at the first anomaly

**1. Combination 4 — English, Expert, at the floor.** First because it is the cheapest honest proof
that the derived configuration works at all, and because English avoids the Japanese drop face
entirely: if `ux_app_min_size` or the derived `--width/--height` is wrong, this says so without
spending a Japanese run. **If this aborts, stop and report. Do not go on to 1.**

**2. Combination 1 — Japanese, Guided, at the floor, instrumented.** This is D-82's carried item and
it is now also the first Japanese run at the floor. It sets **`UX_APP_WAYLAND_DEBUG=1` and
`UX_APP_STDERR`**, and reports its **elapsed time beside `d103a`'s** — that comparison is the whole
point of task 110's timing file, since this row itself names `WAYLAND_DEBUG=client` as a candidate
cause of the stalls it measures.

If a character drops, task 110's instrument is to answer it **three ways and not two**: no press in
the window means the application never received it (upstream); a press means it received it and did
not show it (its own input handling). Report whichever it says. **Do not hunt it** — that is this
row's standing instruction and it has not changed.

**3. The two Trace frames, each a run of its own.** Task 120 changed both notes, so both frames
move: `--trace-off` (`11-trace-off`, needs `--mode expert`) and `--trace-paused` (recording stays
on). They are mutually exclusive and neither is ever part of the default set. **What to look at**:
the note's background now begins and ends where the cards' backgrounds do, and the paused frame
should show the list pushed down by the strip's own height and by nothing else — the limitation
D-80(b) is held on, so that movement is expected and is not an anomaly to abort on.

**Not run, and why.** Combination 2 (high-contrast, keyboard-only) captures no Trace screen and its
configuration did not move, so the rule above applies and it is skipped.

## Combination 3 is deliberately excluded, and the reason is the owner's machine

Combination 3 now derives a 2080×1400 host window and **switches the host output to a mode at least
2000 px tall, then restores it**. I checked this host myself: the widest such mode is 3840×2160 and
the segment needs 2496 physical, so it fits — but the run changes the resolution of the screen the
owner is working on, and a mid-run failure leaves that to the restore path. That is an
owner-facing action, not a rig detail, so **it is not in this task** and needs the owner's say-so
separately. Everything else here leaves the display alone.

## Repeats

The rules allow a second attempt on the same set; **a third needs me**, with what changed between
the second and the third. An abort is a result: report it with the death's own words rather than
retrying straight away.

## What I will check when it comes back

That combination 4 ran before 1, and that 1's instrumentation and elapsed time are reported beside
`d103a`'s; the measured geometry in each `RESULTS.md` (never the requested geometry); the two Trace
frames against task 120's rule; and the write-up saying plainly that nothing was byte-compared.
No gate is owed unless something in the tree changed, and nothing should.
