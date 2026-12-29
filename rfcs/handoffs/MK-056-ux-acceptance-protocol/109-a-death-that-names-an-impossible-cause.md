# Task 109 — a death that names an impossible cause

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 108.
Review: `.git-exclude/reviewed/2026-12-29-task108-review.md` §4 and §5.

**No GUI run, no application change.** `scripts/ux/lib.sh`, `scripts/ux/rig-selftest.sh` and
one phrase of `scripts/ux/README.md`. **Run `rig-selftest.sh` (0 WRONG) and
`manifest-selftest.sh`; the cargo gate is not owed** — nothing under `crates/` or `Cargo.*`
changes, and neither workflow lints shell, so a full gate would spend eight cores to tell you
nothing. `git diff --check` as always.

Task 108 is accepted in full. This is your own finding plus one phrase of mine.

## 1. The death message (your finding, §5 of the review)

`lib.sh:992`, the "never held still" death, ends:

> … Something keeps redrawing, or a key is repeating. Captured nothing (checkpoint removed).

A key cannot repeat on any path the rig can start — `ux_start_nested_compositor` refuses a
config without `repeat-rate 0`, and `UX_NESTED_KEY_REPEAT_KDL` is a plain assignment with no
env escape. So the message hands whoever is debugging a flake a cause that **cannot** be the
cause, next to the one that can. That is worse than naming nothing: the first thing they will
do is go and check key repeat, find it off, and have learned nothing.

**Drop the repeating-key clause.** What replaces it is a judgement call and it is yours, under
two constraints:

- **Short.** This is read by a person whose run has just died. One clause, not a paragraph, and
  no task numbers in it.
- **Only causes that can occur.** A redraw is the honest one and it is already there. If you
  name a second, it has to be something that can actually happen on a current path (an animated
  element, the software renderer's ghosts, a focused text field without Pillow — the last one
  already has its own death, so check before you name it).

Naming nothing beyond the redraw is an acceptable answer. Do not add a pointer to the README
to make up for the shorter message.

## 2. The self-test row

`rig-selftest.sh:502` labels the row *"…and says it kept changing (a repeating key, a redraw)"*
while the assertion checks only the string `never held still`. Make the label honest.

**Do not pin the new cause clause.** The assertion checks the part that tells the two deaths
apart, which is what a self-test is for; pinning advisory prose makes the message hard to
improve and tests the wording rather than the behaviour. If you disagree, say so rather than
adding the pin — I would rather argue about it than have it appear.

While you are in there: `lib.sh:990`, the other death (*"Either the key was lost or the
application did not respond"*), names two causes that **are** both still possible. Leave it.

## 3. One phrase of mine in README item 4

*"**The general path has no key-up signal, and that is the claim worth keeping.**"* The second
half is my brief talking to you, not the README talking to its reader — nobody reading the file
knows a claim was discarded, or which. My wording and my fault; cut it back to the statement
itself. Nothing else in item 4 changes, and nothing else in the file does.

## 4. Not in this task

- Anything else about D-82, the `d103a` bimodal gaps, or key repeat as a mechanism.
- Re-wrapping lines 44, 78, 262 or 315.
- D-98's fix (MK-028, with D-90).
- Hunting for a third finding. If one walks into you while you are editing these three places,
  report it; do not go looking.

## 5. Report

Give the real `git diff --stat` numbers — task 108's report said +36/−23 against a commit that
was +40/−28. Nothing rode along that time (I checked word by word), so it cost nothing, but a
number in a report is a claim like any other.

## Decision

None needed. **After this the queue is empty** — C3/M6 waits on the owner's recruitment, the
register's unscheduled defects wait on the owner wanting a cycle. If you want work rather than
waiting, say so and I will schedule from the register.
