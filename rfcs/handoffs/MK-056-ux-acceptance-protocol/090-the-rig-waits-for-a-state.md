# Task 090 — the rig waits for a state, not for a duration (D-86, D-82)

**RFC:** MK-056. **Written:** 2026-12-26, architect. **Cycle:** C8, **first**,
ahead of D-87 and the snora 0.76 bump. Both defects are one task because they
are one assumption.

**Three findings, one cause.** D-82: the rig drops keys typing Japanese into the
palette, at **different steps each time** — three runs to get one frame, one of
them an approval you had to ask the owner for. Task 087: under load the rig lost
a key **release**, and the application then received 25 Hz repeats with nobody
holding anything. Task 088: hidden, the compositor paints **slower**, and the six
defaults aborted twice — once producing **the Create-workspace wizard where
Routes belongs**.

**None of those is a different bug. `sleep 0.3` is not a synchronisation**, and
every capture this programme has taken rests on it, M6's evidence included.

## Do

1. **Replace the fixed pauses with waits on observable state.** After an action,
   wait until the application *is* in the state the next step needs — not until
   a duration has passed. What counts as observable is yours to choose and to
   defend: a frame that differs from the last, a window title, a checkpoint the
   rig already takes. **Say in the review what you chose and what it cannot
   see**, because a wait on the wrong signal is a sleep with extra steps.
2. **Every wait needs a deadline and a loud death.** A wait that times out must
   say which state it was waiting for and what it saw instead, and **capture
   nothing** — the shape task 086 established. A rig that hangs is better than a
   rig that proceeds, and both are worse than one that says why it stopped.
3. **Press and release must be a state too.** Task 087's stuck repeat came from
   a lost release. If the rig cannot observe that a key is up, say so; that is a
   finding about `wtype` and it changes what we can claim about every key-driven
   capture.
4. **The acceptance test is task 088's hidden window.** Turn `UX_HOST_HIDE=1`
   and reproduce the six defaults — `45ed5170 / c2693e94 / bc761195 / 411fd2c7 /
   f214cfc2 / b0687a33`. Hidden is the hardest timing in the programme and it
   failed twice; **if the six come back byte-identical hidden, the pauses are
   really gone.** If they do not, the waits are not yet waits, and that is the
   result — do not add a longer pause to pass this item.
5. **Then the Japanese palette, three times.** D-82's set took three runs and an
   owner approval. Run the Japanese capture **three times in a row** and show it
   reaching the same frame each time. If it does, D-82 closes; if a run still
   drops a key, we have narrowed it from "the rig is flaky" to "this signal is
   not observable", which is worth more than a green run.

## Do not

- **Do not raise a pause to make an item pass.** If the answer needs more time,
  the answer needs a different signal.
- Do not change `ux_host_float_and_resize`'s read-back, `UX_EXPECT_PNG`, or the
  machine guard. They are task 072's and 086's and they are not implicated.
- Do not re-baseline. A frame that moves is the finding.
- Do not make hiding the default in this task. That is a separate decision and
  it follows the evidence, not the other way round.

## Evidence I will check

- **The six MD5s with `UX_HOST_HIDE=1`**, which is the whole point.
- **Three consecutive Japanese runs**, with the ledger showing three.
- A deliberate timeout, shown deliberately: what it prints and that it captured
  nothing.
- One honest paragraph on what your chosen signal cannot observe.

## Why this is first

M6's sittings are the critical path and their evidence runs through this rig.
Every pixel claim we have made since task 051 rests on pauses that we now know
can silently produce a frame of the wrong screen. **That is not a defect about
hiding; it is a defect about believing our own captures.**
