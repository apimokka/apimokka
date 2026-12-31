# Task 123 — a tolerance measured at one scale

**RFC:** MK-056. **Written:** 2026-12-31, architect. **Cycle:** C8, after 122.
Register: **D-110** (new, S2 — it blocks a release combination).
Your task 122 run found this. You named the cause as a guess and refused to assert it; it was right,
and the proof is a constant in the source, so this is a fix and not an investigation.

## What is wrong

`scripts/ux/frame-probe.py`:

```python
CARET_MAX_W, CARET_MIN_H, CARET_MAX_H = 2, 16, 48
'alike' if w <= CARET_MAX_W and CARET_MIN_H <= h <= CARET_MAX_H else 'different'
```

Physical pixels, and the comment beside them already says which scale they are for: *"1 or 2
physical pixels wide … about 21 tall **at the rig's 1.2 scale**."* Combination 3 runs the nested
output at **2.4**, where the same caret is **2–4 px wide and about 42 tall**. `w <= 2` fails, the
probe answers `different`, and every wait that can see a focused field reads a caret blink as a real
redraw. That is task 122's death, word for word.

I measured the doubling rather than inferring it: combination 3's launch frame and combination 4's
are the same screen, and halving the 2496×1680 one reproduces the 1248×840 one to 98.54% of pixels
within 16 levels, at exactly 2.0 in both axes.

## The fix

Express the three bounds in **logical** units and multiply them by the scale the frames were
rendered at. The probe takes no scale today, so that is the new argument.

**Three things this must get right, and each of them is a way to get it wrong:**

1. **It is the *nested* output's scale, not the host's.** `ux_host_scale_for_window` (`lib.sh:644`)
   returns the **host's** — and in every configuration that exists today the host and the nested
   output are both 1.2, so **a fix that reads the wrong one passes everywhere it is cheap to test
   and fails in the only case that matters.** An assertion a wrong implementation can also satisfy
   is not a test. If the nested scale is not reachable at `_ux_alike`'s call sites, derive it from
   what the rig already reads back (physical frame size ÷ nested-logical size) — or, if neither is
   reachable, **stop and say so** rather than hard-coding a second constant.
2. **All three bounds scale, not just the width.** Task 090's lesson is in that same comment: a
   width-only tolerance once took a typed `l` for a caret. At 2.4 an `l` stem is 4×28; with only the
   width doubled it passes `w <= 4` and the bug is back. The height floor doubling to 32 is what
   keeps it `different`.
3. **A missing or unreadable scale is a death, not a default.** D-77's rule: the rig does not guess
   a number it failed to read. A silent fallback to 1.2 would restore exactly today's bug in exactly
   today's invisible way.

## Evidence plan

Unit level, no real-UI run — the whole point is that this is provable from fixtures.

Add to `rig-selftest.sh`, beside the existing caret rows (`:667`–`:670`, which must keep their
current answers at 1.2):

* at scale 2.4: a 2×42 and a 4×42 difference are **`alike`**;
* at scale 2.4: a 4×28 `l` stem is **`different`** — this is the row that fails if only the width
  was scaled;
* at scale 1.2 the three existing answers are unchanged (`alike 1 21`, `alike 2 21`,
  `different 2 14`);
* **one row where the host scale and the nested scale differ** (host 1.2, nested 2.4) and the answer
  follows the **nested** one — the row that fails if the fix reads `ux_host_scale_for_window`;
* an unreadable or absent scale **dies**, and the death names what it could not read.

State in the write-up which row fails for each of the three mistakes above; if one of them has no
row that catches it, say so plainly instead of implying coverage.

## Then, and only then

Re-run combination 3, exactly `--only 3`, as **attempt 2** under the repeat rule — so a third
attempt is mine to approve, not yours to spend. The owner's authorisation for the display change
stands; the first attempt consumed none of what it was given, and the restore verified. Everything
task 122's brief asked of the host-output handling still applies, including quoting the way back.

The acceptance number is still **the measured nested-logical from `RESULTS.md` against 1040×700** —
the thing task 122 could not produce. Three facts pointing at it is not it, as you rightly said.

## Not in this task

D-108 and D-109 are registered and still unscheduled; do not fold them in.
