# Task 078 — the fallback editor is app-side, and the port cannot say so (D-63)

**RFCs:** MK-063, with MK-053 (the integration boundary).
**Written:** 2026-12-20, architect. **Cycle:** C8.
**Read the register row first: I withdrew the defect it describes, and it was
mine.** No behaviour changes in this task. It is the D-54 treatment — write the
boundary down where a reader meets it — and nothing else.

## What I got wrong, so you do not inherit it

D-63 said a fallback file's **status** "reaches nothing that outlives the
session", implying its **content** does. It does not. I checked the whole path
before withdrawing:

- `FileNodeView` carries `name`, `path`, `kind`, `route_hint` — **no body**.
- `EditIntent` has `AddRuleSet`, `RemoveRuleSet`, `AddRule`, `UpdateRule`,
  `DeleteRule`, `MoveRule`, `UpdateRespond`, `UpdateRootSetting`, and the three
  header-condition variants. **Not one fallback variant.** The port cannot
  express a fallback edit at all, of either kind.
- The app treats content and status **symmetrically** throughout: draft, saved,
  `is_fallback_dirty`, `fallback_commit` (including `status_before` for undo),
  `discard_all_changes` (which restores both), and the global save's own
  fallback leg with its written and remaining keys.

So "saved" here means what it means everywhere else in this application:
committed to the session's saved state. That is the boundary, not a bug in one
control.

## Do

1. **A doc comment on the four maps** (`fallback_saved`, `fallback_drafts`,
   `fallback_status_saved`, `fallback_status_draft`) saying they are the
   session's storage for a surface the port cannot express, naming **D-63** so
   the register and the code agree, and saying content and status are
   deliberately symmetric.
2. **A line in MK-053** where the boundary is described: the fallback editor is
   app-side in this application, and R2 must carry **both** — `EditIntent`
   variants for a fallback file's body and status, and a body on the file view
   — **together or not at all**. A status that outlives the content it
   describes would be worse than neither.
3. **A line in MK-063**, where a reader of the fallback save history will be.

## Do not

- Do not add `EditIntent` variants, a body to `FileNodeView`, or any field to
  `WorkspaceSnapshot`. That is R2's work and it needs file I/O to mean anything.
- Do not change the maps, the dirty rule, the commit, the discard, the save leg,
  or any wording the user sees.
- Do not remove the status control.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green. **No test should need to change.** If
   one does, stop and tell me — it means I misread the symmetry.
2. The three comments, read by hand.
3. No frame need be captured: nothing visible changes. Say so in the request
   rather than running the rig.

## One question back, if you see it differently

You audited this surface in task 064 and raised it. If you think there **is** an
asymmetry I have missed — somewhere the content survives a transition the status
does not — say so with the call site, and I will reinstate the defect under its
own number. I would rather be corrected twice than leave a false withdrawal in
the register.
