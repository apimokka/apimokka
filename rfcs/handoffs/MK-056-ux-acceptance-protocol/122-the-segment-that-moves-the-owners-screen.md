# Task 122 — the segment that moves the owner's screen

**RFC:** MK-056. **Written:** 2026-12-31, architect. **Cycle:** C8, after 121.
Register: the combination 3 segment held out of task 121; the last of task 119's derived windows.
**The owner authorised the host-output change on 2026-12-31**, which is why this exists as its own
task rather than as part of 121.

A **capture task**: no source change is asked for. Evidence plan stated before work starts, as the
rules require.

## Run exactly this, and nothing else

```
bash scripts/ux/run-mandatory-combinations.sh <evidence-root> --only 3
```

**`--only 3`.** Combinations 1 and 4 were run clean at the floor yesterday and 2 is untouched;
re-running them would spend three runs to learn nothing. This is the only part of task 119's derived
windows still unexercised.

## The evidence plan

**The question:** does the application hold together at **200% scale, Guided, at the floor's
nested-logical size** — 1040×700 at scale 2.4 — which is the accessibility case the whole
combination exists for. Only a real-UI run can answer it; the six default frames are the captures.

**The number that must be checked, and why it is the point.** The segment asks the host for a
**2080×1400 host-logical** container (floor × 2.4 ÷ the host's own scale 1.2), which is 2496×1680
physical. Passing the floor's size straight through was tried in the 880 days and produced a
measured nested-logical of **half** what was asked — a real harness bug, caught only because
`RESULTS.md` measured the window and disagreed with the request. So: **report the measured
nested-logical and confirm it is 1040×700**, not the request. If it is not, that is the anomaly;
stop and report it.

**What to look at in the frames:** clipping at 200%, text overlapping its container, any control
pushed out of the window, and the Guided disclosure still reachable. Seen-and-said, not asserted —
nothing here is a test.

## The host output, which is the part that is not a rig detail

The segment switches the output's mode, runs, then restores it. I read that path before writing
this, so you do not have to take it on trust: the restore **verifies**, warns with a manual
recovery command if it cannot, is armed as `trap restore_host_mode EXIT` before the run, and the
trap is cleared with `trap - EXIT` after the explicit restore — so it survives a death inside the
segment and does not fire twice.

**What it does not survive** is the shell being killed outright or the terminal going away, which
would leave the owner's display in the tall mode. Two things are therefore required of the
write-up, and they are cheap:

1. **Quote the original mode and the restore command verbatim**, from the line the script logs
   before switching (`host output <name>: current mode <WxH@rate>, scale <s>`). If the display is
   left wrong, the owner should not have to read a log on a screen that is in the wrong mode to
   find the way back.
2. **State that the restore verified**, in those words, quoting the check rather than summarising
   it. A restore that only *ran* is not a restore that *took*.

If the mode switch itself dies, nothing was changed or captured and the script says so — report
that and stop; do not retry into a half-switched display.

## Repeats and aborts

As ever: a second attempt is allowed, **a third needs me**, with what changed in between. An abort
is a result — report it with the death's own words. **A failed restore is reportable immediately,
ahead of everything else in the write-up**, because it is the owner's screen and not an evidence
question.

## What I will check when it comes back

The measured nested-logical against 1040×700; the host mode before, during and after, with the
restore's own verification quoted; the frames against the four things named above; and that
combinations 1, 2 and 4 were not re-run. No gate is owed unless the tree changed, and nothing
should.
