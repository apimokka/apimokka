# Task 119 — a window the application refuses, in the test that measures everything

**RFC:** MK-056 / MK-027. **Written:** 2026-12-31, architect. **Cycle:** C8, after 118.
Register: **D-77** (S3, widened on this brief), plus task 118's README nit.
Authorised by the owner, 2026-12-31. **This is the last row scheduled before M6.**

`crates/` changes here, so the full gate and a real six-leg read are owed. Both are reliable now.

---

## What the row says, and what I found when I went to write the brief

D-77 says `headless_matrix.rs:98-99` takes its small size as **880×700** while `MIN_SIZE` is
**1040×700** (`main.rs:49`, raised 2026-12-21 by `774ae74`), so the widest-reaching layout test
measures a geometry the application refuses and never exercises the real floor. That is true, the
two further sites have moved to `:420` and `:495-496`, and the literal is in **more places than the
row knew**:

| where | what it says | state |
|---|---|---|
| `headless_matrix.rs:99` | `SIZES = [(880.0, 700.0), (1280.0, 800.0)]` | **wrong** — below the floor |
| `headless_matrix.rs:420`, `:495-496` | `Size::new(880.0, 700.0)` | **wrong**, same literal |
| `headless_matrix.rs:33`, `:98` | comments calling 880×700 "decision 7's smallest mandated window" | **false now** |
| `top_bar_name_tests.rs:2` | *"enforced floor (`MIN_SIZE`, 880 px wide)"* | **false** — and `:24` of the same file derives `FLOOR` from `crate::MIN_SIZE.width` correctly. The code is right and its own doc contradicts it |
| `scripts/ux/run-mandatory-combinations.sh:5`, `:15`, `:62-64` | **M6's mandatory combinations 1 and 4, at 880×700**, described as "the smallest supported window" | **wrong**, and this is the one that matters |
| `scripts/ux/run-configuration.sh:62` | a comment calling `--width 880 --height 700` "(the floor)" | **false** |
| `scripts/ux/README.md:276-278`, `:578` | the documented command line, and *"the mandated 880x700 — the same keyboard path a participant has"* | **false** |
| `headless_reach.rs:43-44` | `[(1040.0, 700.0), (1280.0, 720.0)]` | **right**, as a hand-typed literal that happens to agree |

**Nothing wrong has been recorded yet, and the next run would be the first.** Every capture at
880×700 on disk is from 2026-11-07/08, before the floor rose; there is none after it. But the run
this programme is already committed to — D-82's carried **`combo1-japanese-880x700`** — asks for
exactly that window. Fixing this now costs a task; fixing it after that run costs the run.

---

## What to do

**1. Derive, do not retype.** `crate::MIN_SIZE` is already reachable and already used that way
(`top_bar_name_tests.rs:24`). The matrix's small size must come from it, not from a literal, so a
fourth occurrence cannot appear the next time the floor moves. `headless_reach.rs:43-44` is correct
today **by coincidence** and should be derived too, for the same reason — that one is a cleanup, so
keep it to the derivation and change no number.

**2. Every moved number is to be read, not re-recorded.** This is the whole of the row's warning
and the only part that can go wrong quietly. Raising the small size moves whatever the matrix
measures there. For each assertion whose expected value changes, say **what the new number means**,
not merely that it is the new output — and if any assertion's *character* changes (something that
was tight at 880 now has room, so the test stops exercising what it was written for), say so and
leave the row pointing at the fact rather than silently passing. An expectation updated to match
the code is not a test.

**3. The Japanese cells are the ones to watch.** CJK labels are wider; a cell that fitted at 880
and a cell that fits at 1040 are not the same evidence. If a Japanese cell's margin changes
direction, that is a finding, not a diff.

**4. The rig and its documentation move with it**, because they are what the sittings will run:
`run-mandatory-combinations.sh`'s combinations 1 and 4, `run-configuration.sh:62`'s comment, and
the README's two places. **The carried run's name changes with its size** — `combo1-japanese-…`
cannot keep `880x700` in it. Do not rename or move any existing evidence directory: they are
records of runs that really happened at 880, before the floor.

**5. The two false sentences** (`top_bar_name_tests.rs:2`, and the matrix's own comments at `:33`
and `:98`) are corrected in the same commit.

**One question, to answer and not to act on:** the matrix's roomy size is 1280×**800** and
`headless_reach`'s is 1280×**720**. Say whether that difference is deliberate. Do not unify them in
this task.

## No capture run

No baseline is touched and no run is asked for. The acceptance is the source change, the read
numbers, and the gate.

---

## Part 2 — task 118's nit

`scripts/ux/README.md` has **no prerequisites list**, and task 118 made Pillow *mandatory* for
`walkthrough.sh` (`serve` refuses without it). The requirement is recorded only inside the
`steps.tsv` section. Start the list, with Pillow beside `niri`, `jq` and `wtype`, where somebody
preparing a facilitator's machine would look.

## What I will check when it comes back

Each moved assertion against its stated meaning, the Japanese cells in particular; that the small
size is derived from `MIN_SIZE` and that I cannot reintroduce a literal without a row going red;
the rig's two scripts and the README; both false sentences; and that no existing evidence directory
was renamed. Gate exit 0 and a six-leg read.
