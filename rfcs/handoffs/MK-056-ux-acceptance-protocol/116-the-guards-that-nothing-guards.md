# Task 116 — the guards that nothing guards

**RFC:** MK-056 (part 1), MK-054 (part 2). **Written:** 2026-12-30, architect. **Cycle:** C8, after 115.
Register: **D-83** (part 1), **D-105** (part 2).
Authorised by the owner, 2026-12-30.

Two guards that work today and that **nothing in the tree would notice if they stopped**. Both are
small; neither is cosmetic. Nothing under `crates/` changes, so the supersession argument applies
to CI, and the six-leg read is now reliable — task 115's fix is measured, not assumed.

---

## Part 1 — D-83: the rig's second layer can be neutered without a single row going red

Task 086 built three layers. Layers 1 and 3 are pinned by the self-test and by five mutations.
**Layer 2 is not pinned by anything.** Re-measured today, not quoted from the register: I rewrote
`ux_expect_requested_geometry` (`scripts/ux/lib.sh:660`) so that it reads its *expected* size from
the very output it is checking —

```sh
read -r _lw0 _lh0 _ns0 ew eh < <(ux_measure_nested_output "$sock")   # can never fail
```

— and `scripts/ux/rig-selftest.sh` **exited 0**, with **zero** lines mentioning geometry in its
entire log. The self-test does not exercise the function at all. Layer 2 is the layer that catches
a wrong *nested* output while the *host* window looks right, which is the shape D-78's unexplained
failure could take again, and it is the reason every captured frame is the size the run asked for.

**Build a self-test case where the nested output disagrees with the host window.** The self-test
runs with no display here (one of its own rows is *"the machine guard invoked no display tool"*),
so this is fixture work: stub `ux_host_scale_for_window` and `ux_measure_nested_output`, call
`ux_expect_requested_geometry`, and judge what it does.

Four things the case must get right, and the first is the one that makes it a test at all:

1. **A control, or it proves nothing.** A disagreeing output must die *and* an agreeing one must
   pass and export `UX_EXPECT_PNG`. A check that died unconditionally would satisfy a one-sided
   test exactly as well as a correct one.
2. **Scale is the interesting half.** 1280×720 host-logical at host scale 2 must expect 2560×1440,
   so a nested output that reads back 1280×720 physical is a **failure** — that is the real
   confusion this guard exists to catch, not a transposed number.
3. **Pin the tolerance at its boundary.** The comparison allows ±1 px. One pixel out must pass and
   two must die; a guard whose slack is untested is a guard whose slack can drift.
4. **The death must still name the numbers.** Its message carries the read-back, the request, the
   scale and the expectation — that is what makes a failed run diagnosable, so assert the message,
   not only the exit code.

`UX_HOST_SETTLE_TICKS` is already an environment override; set it low in the fixture so a failing
case does not spend the poll loop's full ten seconds. That shortens the wait and weakens nothing —
say so in the row rather than leaving a reader to wonder whether the test dodged the loop.

**The mutation I will run is the one above.** It must go red.

---

## Part 2 — D-105: the whole of D-104's fix is one line nothing keeps

`max-parallel: 1` on `build-and-test-macos` is the entire remedy for the 901 s drop. I deleted it
during task 115's review: `check-ci-job-steps.sh`, its self-test and the **full release gate** all
passed, because that checker compares the two jobs' `steps:` blocks and `strategy:` is not a step.
**Your report predicted this and left it alone, which is what the brief asked for — the gap is the
brief's**, which promised a mutation and never said what should happen when one found a hole.

What must fail is **the deletion of that line**. Where the assertion lives is yours to choose, and
the choice has a real trade-off: `check-ci-job-steps.sh` is the natural home but its name, its gate
wiring and its self-test all say *steps*, so either widen all three or assert the workflow's shape
where it is already being read. Say which you did and why.

Two things the assertion must carry beyond the grep:

- **The reason, attached to the line.** Not *"`max-parallel: 1` is present"* but *why* — two macOS
  cells **contending for a runner** is what the ceiling eats. Task 115's own run corrected my
  understanding here and the register now records it: the second macOS job queued **1,144 s, 243 s
  past the 901 s ceiling, and was not cancelled**, because a job held behind its own job's
  concurrency slot is not contending. A future reader who knows only "901 s timeout" will conclude
  the line cannot help and remove it.
- **It must fail for the right reason.** Mutate it both ways: delete the line (red), and move it to
  the *other* job where it would serialise the four legs that were never in trouble (also wrong, and
  worth a sentence on whether your check can tell).

---

## What I will check when it comes back

Layer 2's fixture in both directions, at scale, at the ±1 px boundary, with the death's numbers
asserted — and my neutering mutation going red. For part 2, the deletion going red with its reason
legible. Gate exit 0, and a six-leg CI read that I now trust.
