# Task 072 — the rig says when the machine is too busy

**RFC:** MK-056 (the L2 rig). **Written:** 2026-12-19, architect.
**Cycle:** C8. **Cause: today cost seven rig runs to a question the machine
could have answered before the first one.**

## What happened, with numbers

Tasks 070 and 071 could not produce the six default frames. The dev team ran
the rig four times, including a control on a stashed tree; I ran it three more.
Every one failed — the `01-routes` frame showed the Dashboard and the
`workspace-opened` checkpoint showed the **wizard**, so the scripted keystrokes
were landing on the wrong control. `UX_PAUSE_SCALE=3` did not help.

Then the other sessions on this machine finished, and the eighth run passed
with all six frames byte-exact, at the same code.

| | load, 1 min | GPU busy | result |
|---|---|---|---|
| the seven failures | **15.0–15.8** | — | wrong control, wrong frames |
| the pass | **2.87** | **0 %** | all six, exact |

Nobody was wrong and everybody paid. The rig's own `UX_PAUSE_SCALE` exists for
a slow renderer, and it was not enough, because the problem is not a slow
renderer — it is input racing a compositor that is not getting scheduled.

## Do

1. **Measure before launching, in `lib.sh`**, where every entry point passes:
   the 1-minute load average (`/proc/loadavg`), GPU busy percent
   (`/sys/class/drm/card*/device/gpu_busy_percent`, first one that exists; absent
   on some machines — treat missing as unknown, not as zero), and the count of
   processes holding `/dev/dri/renderD128` (`fuser`, if present).
2. **Refuse above a provisional line and say the number.** The message must
   name what was measured, what the line is, and that it is provisional — not
   "machine busy". Something a reader can act on:
   *"load average 15.3 (the rig needs ≤ 8.0); another build is running. The
   capture rig cannot drive the app reliably while the machine is loaded —
   wait, or set UX_IGNORE_LOAD=1 to run anyway."*
3. **The line is 8.0, and it is a guess with two data points.** Say so in the
   comment. This machine has 32 cores, so the line is not about cores; it is
   about competing work. `UX_IGNORE_LOAD=1` overrides it, like the rest of the
   rig's escapes.
4. **Record the three numbers in every run's manifest**, pass or fail. That is
   the point: after a dozen runs the line can be set from evidence instead of
   from today. A run that passes at load 9 is as interesting as one that fails
   at 7.
5. **Two self-test cases** in `rig-selftest.sh`, in its existing `expect`
   idiom: the guard refuses when the measured load is above the line, and
   `UX_IGNORE_LOAD=1` passes. Inject the reading rather than loading the
   machine — the function should take its numbers from a seam a test can set.

## Do not

- **Do not wait for the machine to go quiet.** A rig that blocks is worse than
  one that fails: it hides in a pipeline and nobody learns why. Refuse, say the
  number, exit.
- Do not read another project's lock file. The `flock` serialising the other
  session's GPU tests is internal to that project, and reaching into a tree
  that is not ours would be wrong whatever it bought.
- Do not raise `UX_PAUSE_SCALE`'s default or add retries. Seven runs is the
  evidence that retrying is not the answer.

## Evidence I will check

1. Gate exit 0; CI green. The six default frames — **and if the machine is busy
   when you try, this task is the thing that should tell you so**.
2. The two self-test cases, plus a mutation per case: the guard with the
   comparison inverted, and the override ignored.
3. The manifest from one real run, showing the three numbers.
4. The refusal's exact text in the review request, so I can read it as a user
   would.
