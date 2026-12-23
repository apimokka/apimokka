# Task 088 — a window nobody has to look at

**RFC:** MK-056. **Written:** 2026-12-23, architect. **Cycle:** C8, **after
task 087.** Decision: `.git-exclude/reviewed/2026-12-23-host-window-decision.md`.

The owner finds the rig's floating host window intrusive. Tiling it would make
our frame size a function of their desktop, which is the property task 086 was
written to restore. **So the window keeps its size and stops being in front of
them**: floated and sized as now, then moved to a workspace of its own.

## Do

1. In `ux_host_float_and_resize`, after the size is read back and asserted,
   move the host window to a workspace of its own with
   `niri msg action move-window-to-workspace --window-id <id> --focus false
   <reference>`. **`--focus false` is not optional** — the owner's focus and
   current workspace must not move. Choose the reference so that it does not
   reorder or renumber workspaces the owner is using; say in the review which
   reference you chose and why it is safe.
2. **Prove the nested compositor still paints when it is not visible.** A
   Wayland surface that nobody is looking at can stop receiving frame callbacks
   and stop drawing, and a screenshot of it would then be **stale, not failed**
   — a PNG that looks exactly like evidence. Prove it by capturing **two frames
   of a state that changed in between**, on the hidden workspace, and showing
   the second differs. A single successful screenshot proves nothing here.
3. Re-take the six defaults and compare: `45ed5170 / c2693e94 / bc761195 /
   411fd2c7 / f214cfc2 / b0687a33`. Byte-identical, or stop and report.
4. If item 2 fails, **stop**. Do not fall back to tiling, and do not reach for
   a window rule — that decision comes back to me.

## Do not

- Do not touch task 086's read-back or `UX_EXPECT_PNG`. They are what would
  catch a move that changed the geometry quietly, which is precisely the risk
  this task introduces.
- Do not change the owner's niri configuration, add a window rule, or create a
  named output. A runtime `niri msg action` on a window we created is within
  bounds; their config file is not.
- Do not re-baseline anything. If a frame moves, that is the finding.

## Evidence I will check

- The six MD5s.
- **The two-frame proof from item 2**, with the state that changed named.
- One line on what the owner would see while a capture runs — ideally nothing.
