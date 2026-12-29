# Task 107 — a heading that stopped describing its contents

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 106.
Review: `.git-exclude/reviewed/2026-12-29-task106-review.md` §3.

**Docs only. No GUI run, no application change, no test, no gate** (docs-only, per the CPU
and heat rule — `git diff --check` and the rig self-test are still owed, since the self-test
pins some README text).

You asked whether the key-repeat material wants its own section. It does, and the finding is
a level up: **`## What a wait can and cannot see (task 090)` runs from about line 272 to
line 468 — nearly 200 lines — and holds five topics, four of which are there only because
that is where the last person put theirs.** A reader looking for the shield, or for what the
manifest's lines are worth, has no reason to look under a heading about waits.

This is specified as an edit, not a decision. **Move text; do not rewrite it.** If a
paragraph needs new words to stand under its new heading, that is fine; if you find yourself
re-arguing something, stop — that is a change of content and it is not this task.

## The split

| Lines today | Becomes |
|---|---|
| 272-358 | stays under `## What a wait can and cannot see (task 090)` — the thing the heading names |
| 359-371 | `## The window the rig runs in (tasks 092, 101)` |
| 372-414 | `## Key repeat, and what the manifest's line is worth (task 103, D-96; task 106)` |
| 415-422 | `## key-stress.sh is a diagnostic, not an entry point (task 097)` |
| 423-467 | `## The pointer, and the shield that holds it (tasks 099, 100; D-90, D-91)` |

Heading wording is yours; the grouping is not. Keep them in that order — it is the order the
rig does things in, and it keeps the waits first, where a newcomer meets them.

Two things to carry with the move:

- **The stray sentence from task 106's split.** *"Whether Tab should filter `repeat` in the
  product is a design question and is not the rig's."* ended up as the last sentence of the
  standard-of-evidence paragraph. It belongs with the **mechanism** paragraph (372-401), not
  with the evidence one. Put it back.
- That same line runs to **110 characters** against the file's ~85-character wrap. Re-wrap
  it while you are there.

## Check the move did not break anything

`rig-selftest.sh` and `manifest-selftest.sh` both pin README strings in places. Run both and
report 0 WRONG. If a case pins a sentence by text and the move changes nothing but the
sentence's position, the case should still pass — **if one fails, do not loosen the case to
make it pass**; tell me, because a case that was pinning a line's position rather than its
content is worth knowing about.

Also check the document's own internal references: anything that says "see the section on…"
or names a heading has to still resolve. A docs-only commit that leaves a dangling
cross-reference is the kind of thing nothing catches.

## Not in this task

- Any change of content, any new claim, any restructuring beyond the five-way split above.
  **If the split suggests that something in those 200 lines is wrong or redundant, say so in
  the review request and leave it in place.**
- The `d103a` bimodal press→release gaps: open under D-82, **no run, no investigation**.
- `global_key_message_on` keeps `repeat` for Tab (ruled, task 103).
- D-98's fix: MK-028, with D-90.

## Decision

None needed. **This is the last rig item I have.** After it the queue is empty, and that is
the correct state — C3/M6 waits on the owner's recruitment, and the register's unscheduled
defects wait on the owner wanting a cycle. Do not look for more; if you want work, say so
and I will schedule from the register rather than invent it.
