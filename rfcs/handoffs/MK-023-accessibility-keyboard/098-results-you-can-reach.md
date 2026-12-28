# Task 098 — results you can reach (D-92, D-93)

**RFC:** MK-023. **Written:** 2026-12-28, architect. **Cycle:** C8, after 097.
Review: `.git-exclude/reviewed/2026-12-28-task094-review.md` §2.

You reported this against your own fix and I am taking it seriously for that
reason. Task 094 made Close and Run always present by bounding the body in a
`scrollable`; **the result lines below the fold are now reachable by mouse
wheel only**, in the project whose spine is keyboard reachability. Running a
test you cannot read is not a working feature.

## The design decision, which is mine and was not yours to make at 094

**Give the result area a region.** `Region::TestRule(…)` already varies with
the model, and the results are model state — so a region that exists **only
when there are results** keeps `Region::order_for` a pure function of the
model. **It must not consult bounds, measured sizes or the viewport**; that is
the same line task 091 and 094 held and it does not move here.

With the cursor on it: the arrow keys and Page Up / Page Down scroll the body,
and the existing `scroll_snap_target` / `snap_to` path keeps it in view. It
takes a visible focus ring like any other region, because a stop nobody can
see is D-87 again in another costume.

**If you find a reason this is wrong, say so before building it.** Two
alternatives I weighed and rejected, so you know what I considered: a region
per result line (unbounded in the number of conditions), and dialog-level
scroll keys with no region (works, but nothing tells the person it is there).

## Do

1. The region, the keys, the ring, and `order_for` still pure.
2. **D-93 in the same change**, since it is the same container: the scrollbar
   is drawn over the right border of the Path, Headers and Body fields. A few
   px of right padding on the body. **Measure it against `05-testrule`
   (`b0687a33`)** — you said at 094 that padding may move the frame when the
   scrollbar shows and that you had not proved it. Prove it now.
3. **A test that fails on today's code.** A guard asserting the results are
   reachable is worthless if it passes without the fix — the lesson from 091's
   vacuity guard. Show it red first, then green.
4. **Sweep for the same hole**, as you did for the modifiers at 093: every
   other scroll viewport in the app — the drawers, the routes list, the path
   assistant — and say for each whether its content is reachable by keyboard,
   or why the question does not apply. **An answer of "they are all fine" is
   worth as much as a fix, if it is measured.**
5. `05-testrule` and the five other defaults byte-identical, gate, commit by
   path, push, then **`scripts/ci-run-status.sh`** on the run before you
   report: it exits 2 when a leg never executed and 1 when one really failed.

## Do not

- Do not make `order_for` bounds-aware.
- Do not adopt snora 0.76's scrolling dialog to solve this; task 091 measured
  that it puts Close and Run *outside* the viewport, and the pin holds at 0.74.
- Do not re-baseline anything. If a frame moves, stop and show me the frame.

## Note on the rig

If task 097 has not yet made the rig able to finish a run, **the frame checks
here are owed, not waived** — land the code with the headless evidence, say
plainly which captures are outstanding, and take them when the rig is well.
