# Task 117 — the driver the fix never reached

**RFC:** MK-056. **Written:** 2026-12-31, architect. **Cycle:** C8, after 116.
Register: **D-86** (S2, re-ruled), plus the two nits recorded on D-83 and D-105.
Authorised by the owner, 2026-12-31.

**Read this part first, because it is the reason the task exists and it is my fault.** Task 090
replaced every fixed pause with a wait on observable state and the visible path then reproduced all
six baselines byte-identically. `scripts/ux/run-configuration.sh` today contains **no `sleep` at
all**. But **neither task 090's brief nor task 092's mentions `scripts/ux/walkthrough.sh` once** —
the facilitator's driver for the L2c unprimed walkthrough, the script that will record M6's
sittings with a participant in the room, where *"every action captures the frame that follows it"*
and the frame of record goes to the evidence directory. Nobody decided to leave it. It was never
looked at, and the briefs were mine.

Task 090's own sentence — **"`sleep 0.3` is not a synchronisation"** — applies verbatim to the
driver that has not had the fix.

---

## Part 1 — D-86's remainder: the walkthrough driver waits on durations

Measured by hand, not quoted. Three are the defect; one is redundant; three are fine, and I say so
explicitly so that nobody "fixes" a poll interval:

| line | what it is | verdict |
|---|---|---|
| `:110` | `act()` sleeps **1.0 s after every injected action**, before `take_frame` | **the defect** — the same shape task 090 removed from the capture path, on the path that records every session step |
| `:221` | a bare **`sleep 2`** after the window appears, before `ux_measure_nested_output` | **the defect** — unconditioned, and nothing re-checks |
| `:273` | **`sleep 0.5`** after `x key Shift_L`, before the **launch frame** | **the defect** — the first frame of record |
| `:180` | `sleep 0.5` before `ux_expect_requested_geometry` | **redundant** — that function polls 40 ticks itself; delete it, do not convert it |
| `:81` | `sleep 0.4` inside `take_frame`'s stillness loop | a poll interval, **leave it** |
| `:217` | `sleep 0.5` in the window-discovery loop | a poll interval, **leave it** |
| `:278` | `sleep 1` waiting for the stop file | a poll interval, **leave it** |

**What to replace them with is yours, and the rule is task 090's, not a new one:** wait on a state
you can observe and name, and **say what you would see if the wait were on the wrong signal**,
because a wait on the wrong signal is a sleep with extra steps. `take_frame` already waits for
stillness after `act()`, so `:110` may turn out to need nothing but deletion — if so, say that and
show it, rather than converting a pause into a wait that was never load-bearing.

**One thing I will not let this task claim.** Stillness is not settledness: **D-96** is the open
mechanism, and `take_frame`'s `a == b` loop inherits it. This task is not asked to solve D-96, and
it must not read as though it had. Fix the durations; leave the stillness signal where it is, and
if removing a pause makes the stillness window's weakness easier to hit, **that is a finding worth
more than the fix** — record it and stop, as task 090 did.

**Evidence.** The rig self-test already pins facts about `walkthrough.sh` by reading its text
(`rig-selftest.sh:150-153`). The three defects above should be pinned the same way, so a pause
cannot come back: **no bare `sleep` outside a loop that re-reads state** in this file, with the
check able to tell the two apart and its own self-test proving it can. If you judge that
distinction too brittle to machine-check honestly, **say so and pin the three sites individually
instead** — an honest narrow check beats a clever one that cannot be trusted.

This path cannot be exercised headlessly here, so **a capture run is not asked for** and no
baseline is touched. The acceptance is the source change, the text pins, and your own account of
what each former pause now waits on.

---

## Part 2 — the two nits from task 116

- `rig-selftest.sh` §5a's header says *"both of its inputs are replaced"*. Name which function
  therefore stays unexercised: `ux_measure_nested_output`'s field order is a copy in the stub, and
  nothing in the self-test would notice the real `jq` changing it. One clause, plus the reason it
  is tolerable — `ux_png_physical_size` cross-checks it with `file` at capture time.
- `mutations-part2.txt` carries blank `exit=` fields in its body, with the numbers only in a
  trailing line that omits the *moved* case. Nothing is hidden, but a filed artefact should not
  need its covering letter. Re-file it, or note at its head that the body's fields are void and
  where the real numbers are.

---

## What I will check when it comes back

Each of the three sites, against what it now waits on and what a wrong signal would look like;
`:180` deleted rather than converted; the three poll intervals untouched; the text pin failing when
a bare `sleep` is reintroduced at each of the three sites, with its self-test proving the pin can
tell a pause from a poll. Gate exit 0 and a six-leg read.
