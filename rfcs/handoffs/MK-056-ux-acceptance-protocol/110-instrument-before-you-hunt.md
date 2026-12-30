# Task 110 — instrument before you hunt

**RFC:** MK-056. **Written:** 2026-12-30, architect. **Cycle:** C8, after 109.
Register: **D-82** (the drop face), and the carried item from the task 106 review.

**No GUI run. No application change. No cargo gate** (nothing under `crates/` or `Cargo.*`).
`scripts/ux/{lib.sh,app-nav.sh,manifest.sh,run-configuration.sh,walkthrough.sh,rig-selftest.sh,manifest-selftest.sh,README.md}`.
`git diff --check`, `rig-selftest.sh` 0 WRONG, `manifest-selftest.sh` 0 WRONG.

The queue was empty and the owner asked for the next thing. **It is D-82**, because it is the
one open defect with a stated gate — *before M6's Japanese sittings* — and M6 is the whole
critical path. What it is **not** is a hunt: D-82 drops a character at a different palette step
every time, at loads 3.7 to 13.1, and nobody can summon it. Two or three runs chasing it would
spend the owner's approvals and very likely come back clean.

So this task buys no runs and asks no questions. It makes the **next** Japanese run — the one
M6 needs anyway — answer two questions it currently cannot answer at all.

## Part 1 — a run that cannot say how long it took

The carried item says: *the next evidence run, whatever it is for, reports the wall-time delta
against `d103a`, and if the cost of `UX_APP_WAYLAND_DEBUG=1` is negligible the manifest gains
the `repeat_info` the application actually received.* **That delta cannot be computed from
anything we have.** I checked before writing this, so you do not have to:

- The six PNGs of `d101b` (log off) and of `d103a` (log on) are on disk, but all six mtimes in
  each set agree to within 300 microseconds — they were copied out of the scratchpad without
  preserving times. There is no timeline in them.
- `run.log` has no timestamps.
- The manifest records machine load, pointer and key repeat, and **no time at all** — not even
  the date. A frame manifest today cannot say when it was made.

So: **record it.**

- A run writes `<name>-TIMING.txt` — start and end as ISO-8601 UTC, elapsed seconds, and
  whether the application's wire log was on (the value of `UX_APP_WAYLAND_DEBUG`). Start is
  taken before the application launches; end after the last frame is kept.
- `manifest.sh` gains `--timing <file>` and copies it in as its own section, **exactly like
  `--pointer` and `--key-repeat`**: not passed means *not recorded by this entry point*, never
  a zero and never an invented time. Both writers pass it — `run-configuration.sh:484` and
  `walkthrough.sh:310`.
- The value is **passed in, not read from the clock inside `manifest.sh`**. That is what keeps
  `manifest-selftest.sh` deterministic: the fixture passes a fixed file and the comparison stays
  byte-exact. If you find yourself making the self-test tolerate a varying string, stop — the
  design is wrong at that point, not the test.

**What this must not become.** No time budget, no refusal, no warning line. The machine guard
already decides whether a run may start; a run that takes longer than some number is not an
error and the rig must not start having an opinion about it. This records a fact.

## Part 2 — a death that cannot say where the key went

`ux_app_type_text` (`app-nav.sh:54`) sends one visible character and waits for it, so a dropped
character is already a death that names **which** character. What it cannot name is **where the
character was lost**, which is the whole of D-82's open question: `wtype`'s pacing, the nested
compositor, or the palette's own input handling.

The application's wire log answers it, and task 104 already built the reader — `key-stress.py
wire <log> <start> <end>` prints the presses and releases in a byte window, with evdev codes.
Point it at the typing path:

- `ux_app_type_text` records the wire log's size before each `ux_wtype_text`.
- When the wait for that character dies **and a wire log exists**, the death reports what the
  log holds for that window.
- **The decision rule, which is the point of the whole task** — write it in the code and in the
  README so that nobody re-derives it at 2 a.m.:
  - **no press in the window** → the application never received the character. The loss is
    upstream of it: `wtype` or the nested compositor.
  - **a press in the window** → the application received it and did not show it. The loss is its
    own input handling, and the palette is where to look.
- **No log** → say exactly that, and nothing else. D-99's rule stands: a check that cannot see
  its subject must not answer. Do not guess from the frame.

**Constraint on the mechanism, which is yours to choose:** do not weaken `ux_die`. A death still
stops the run there and then; nothing continues past one, and no cleanup trap is skipped to make
this work. If the only way you can see to attach the reading is to let a wait fail without
dying, come back and tell me instead — that is a trade I will not take silently.

**Do not turn the wire log on by default anywhere in this task.** D-82's own row records
`WAYLAND_DEBUG=client` as a candidate cause of the `d103a` stalls, so switching it on for the
path we are investigating risks changing what we are measuring. Part 1 is what tells us whether
that is affordable. Instrument first, decide after.

## Part 3 — write the rule down

One short paragraph in `scripts/ux/README.md` — under the key-repeat material or its own small
heading, your call now that the file has headings: what the timing section is (a record, not a
budget) and what the two answers of Part 2 mean. Keep it to the standard the file now holds:
say what is **checked** and what is **derived**.

## Not in this task

- Any run, any capture, any attempt to reproduce D-82.
- Turning `UX_APP_WAYLAND_DEBUG=1` on by default, anywhere.
- D-82's other face (the lost release) — closed as a symptom at task 107, see its row.
- The `d103a` bimodal gaps. Still an open question with no run.
- D-98, D-90 (MK-028, and they need a design call from me, not a rig change).

## Report

The real `git diff --stat`. And one line I want in your own words: **what the next Japanese run
will now be able to say that today's cannot.** If the answer is not two specific sentences, this
task did not land and I would rather know from you than find it.

## Decision

None needed from the owner. This changes no evidence already taken and commissions no run.
