# Task 092 — finish the waits, and settle the window's state (D-86, D-82, D-88)

**RFC:** MK-056. **Written:** 2026-12-27, architect. **Cycle:** C8, first.
Reviews: `.git-exclude/reviewed/2026-12-27-task090-review.md`.

**Task 090's work is right and unfinished.** The visible path reproduced all six
baselines with every fixed pause gone, which is what the task was for. This
lands it, and answers the two questions you put to me.

## Decisions you were waiting on

1. **The load line is now a warning, not a refusal.** Your evidence carried it:
   both failures you found were *under* the line, the line's rationale is what
   the waits now prevent, and it blocked an owner-approved run. Keep the load in
   every run header and quote it in review requests. **The deadline is the
   correctness guard.**
2. **A run that writes no frame does not count as a repeat.** A refusal never
   did; a deadline death with nothing written is the same. So the third Japanese
   run is not blocked.
3. **Hidden mode is opt-in and not for evidence** — a rule, not a default
   (D-88). Do not spend more time on it in this task.

## Do

1. **The third Japanese run**, with the owner's standing approval, and **D-82
   closes on three or not at all.**
2. **The live deliberate-timeout demonstration.** The self-test shows it with
   stubs; show it once for real, and keep the output.
3. **The README's two stale sentences**: item 5's "pending", and the
   "what a wait can and cannot see" section, which must carry the stale-frame
   finding and your six numbered limits. They are the most valuable paragraphs
   you wrote; put them where the next person reads them.
4. **The window's state — the owner has recommended twice that the rig use a
   static window rather than a floating one, and one empirical question decides
   what that costs.** Your report says *"height cannot be set to 720: the tile
   is the workspace's height"*. **Test that rather than assert it:** niri has
   `set-window-height` and a column may hold a window that does not fill it.
   - **If a tiled window can be held at 1280×720**, take it: the owner gets what
     they asked for, the geometry stays ours, and **the baselines do not move**.
     086's read-back must still pass unchanged.
   - **If it cannot**, stop and report the measured tile size. Do **not**
     re-baseline on your own: a tiled height is the workspace's, which conflicts
     with the owner's own GUI instruction of a fixed **1280×720**, and that
     conflict is theirs to resolve, not ours to absorb.
5. Then the **gate**, the commit **by path** (your scripts separately from task
   091's three files), and the push with CI green.

## Do not

- Do not lengthen a wait to make anything pass.
- Do not touch 086's read-back, `UX_EXPECT_PNG` or the baselines.
- Do not make hiding the default, and do not start the non-pixel signal.

## Evidence I will check

- Three Japanese runs, the ledger showing three, and the eight frames identical
  across all of them.
- The real timeout, with what it printed and that it captured nothing.
- For item 4: the measured geometry, whichever way it goes, and 086's read-back
  passing.
- The six defaults once more after any window-state change.
