# Task 111 — an explanation that answers the wrong death

**RFC:** MK-056. **Written:** 2026-12-30, architect. **Cycle:** C8, after 110.
Review: `.git-exclude/reviewed/2026-12-30-task110-review.md` §2 and §3.

**No GUI run. No application change. No cargo gate** (nothing under `crates/` or `Cargo.*`).
`scripts/ux/{lib.sh,app-nav.sh,manifest.sh,walkthrough.sh,rig-selftest.sh,README.md}`.
`git diff --check`, both self-tests 0 WRONG.

Task 110 is accepted and pushed. Its mutation evidence is the best of this cycle and M5 — the
no-log branch that was not caught until you added a row for it — is exactly the practice working.
This fixes one defect in it that your own suite could not see.

## 1. The explanation speaks at five deaths and is written for one

`UX_DIE_EXPLAIN` is armed before `ux_wtype_text` and cleared after the wait. Inside that region
`ux_die` is reachable from five places, not one:

| Death | What it means | Is the conclusion right? |
|---|---|---|
| `the frame never left …` | the character did not appear | **yes — this is the one** |
| `the frame changed but never held still …` | the frame *did* change | no: *"did not show it"* contradicts the death |
| `waiting for …: the capture returned no hash` | the screenshot pipeline failed | no: says nothing about the key |
| `screenshot-window failed for window N` (in `ux_capture`) | same | no |
| `capture never settled: …` (in `ux_capture`) | same | no |

Demonstrated on the real `ux_app_type_text` and the real `ux_await_frame`, with a capture stubbed
to return no hash:

```
[ux] ERROR: waiting for character 1 of 1 ('X') of "X" to appear in the field: the capture returned no hash
[ux] The application's wire log holds no key press since this character was sent: the application
     never received it. The loss is upstream of it (wtype or the nested compositor).
```

A screenshot failed and the rig sent its reader to go and audit `wtype`.

**What the fix has to achieve, with the mechanism yours:**

- The **count** may be printed at any death in the region — it is a measurement and it is true.
- The **conclusion** (*never received* / *received and did not show*) may be printed **only** under
  the death it is written for, *the frame never left*. Under any other death, say what was counted
  and stop; do not reword the conclusion into a hedge.
- My suggestion, not a requirement: `ux_die` already has the message in `$1` — pass it to the hook
  and let `_ux_typing_explain` decide. If you choose something else, say why in the request.

**Keep what task 110 got right:** the hook still runs once, its failure is still ignored, and
`ux_die` still ends the run. **M4 of your own table (`ux_die` no longer exits) must stay a ~50-row
failure.** If the fix needs a wait to fail without dying, stop and tell me.

## 2. The fixture has to model the real call site

`typing_death` stubs `ux_await_frame` with `ux_die "waiting for: character 1 of 1"` — a message
the real `ux_await_frame` cannot emit. That is why 294 rows could not catch §1: the suite proves
the explanation fires on *a* death, never on *the* death. Use the real wording for the
dropped-character case, and add at least one row for a death in the region that is **not** that
one: the count appears, the conclusion does not.

## 3. Three small ones

- **A named-but-missing explain function is silent.** `declare -F "$explain"` prints nothing when it
  fails, so a typo loses the explanation with no sign. One line to stderr. **Not** a second death.
- **`manifest.sh`'s header:** no `#` separator between the `--timing` paragraph and `# --key-repeat`,
  so they run together; and the prose puts timing before key-repeat while the usage block lists it
  after. Make them agree.
- **`walkthrough.sh` reads `"$TIMING_BEGIN"` unguarded** under `set -u`: a session started before
  task 110 and stopped after it dies with *unbound variable*. Make it die saying what is missing,
  or treat it as "not recorded by this entry point" — your call, but not a silent zero.

## 4. The README sentence

*"A typing death says where the character was lost, when it can."* After §1 that is true of one
death rather than of the typing path in general. One clause, and keep the checked/derived split
the paragraph already has.

## 5. Carried, not for this task

**The next Japanese capture run (`combo1-japanese-880x700`) sets `UX_APP_WAYLAND_DEBUG=1` and
`UX_APP_STDERR`, and reports its elapsed time beside `d103a`'s.** You were right to raise it: Part 2
is dormant unless someone turns the log on, and the rig deliberately does not. My ruling is in the
review §4 — it is a rig run and not an M6 sitting, so the observer risk D-82's row names is confined
to a run we can repeat, and task 110's own timing makes the cost measurable on that same run. **Do
not run it as part of this task**, and do not turn the log on by default anywhere.

## 6. Not in this task

- Any run, any capture, any attempt to reproduce D-82.
- The `d103a` bimodal gaps; D-98 and D-90 (MK-028, and they need a design call from me).

## Decision

None needed from the owner.
