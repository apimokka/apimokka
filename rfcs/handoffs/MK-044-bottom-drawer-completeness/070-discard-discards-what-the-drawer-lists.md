# Task 070 — Discard discards what the drawer lists (D-24's scope half)

**RFC:** MK-044, with MK-053 and MK-045. **Written:** 2026-12-19, architect.
**Cycle:** C8, first of the register queue. **Decided by me, not escalated.**

The register has carried this as *"a product decision for the owner"* since
2026-11-03. The owner's standing instruction is that we resolve what we can
between us, so here is the decision: **the button discards what the list above
it says.** A control under a list of two kinds of change that reverts one kind
is the same defect as a field that is collected and dropped, and we have spent
this cycle removing those.

## Why this is now cheap, which is why it is now decided

`MemoryWorkspace` **already keeps the saved state**: `saved_root: RootBaseline`
and `saved_rule_sets: Vec<SavedRuleSet>` (`memory.rs:26-27`), maintained by
`mark_saved` on every save (`:547-560`). Nothing new has to be recorded; the
baseline for a faithful revert exists and is already what `dirty_files`
compares against.

## Do

1. **A revert on the port.** `WorkspacePort` gains one operation — name it for
   what it does to unsaved work, not "discard" — that restores canonical state
   from `saved_root` and `saved_rule_sets` and returns a fresh snapshot. It is
   the inverse of `save` in scope: **exactly the files `dirty_files()` lists.**
2. **Identities survive it.** `SavedRule` holds content and **not the rule's
   `NodeId`** (`memory.rs:88-101`). Add it. A rule that existed at the last save
   must come back as *the same rule*, or MK-053's stable condition identities
   and every selection pointing at one break. Specifically: a rule **added**
   since the save disappears; a rule **deleted** since the save returns **with
   its original id**; an **edited** rule keeps its id and gets its saved
   content.
3. **Selection is clamped afterwards, not guessed.** If the selected rule or
   rule set no longer exists, the selection clears — the existing
   `clamp_selection` discipline, not a new rule.
4. **The undo history is cleared by a revert, and that is deliberate.** Every
   entry before it describes a change that no longer exists; keeping them would
   let `Undo` re-apply a ghost. The confirmation dialog is what makes this
   honest, and it is already wired (slice 9, `83b5ffc`).
5. **`discard_all_changes` calls it**, and keeps its existing fallback-draft
   revert. One action, both kinds of change, in one place.

## Do not

- Do not touch the dialog's words. *"Discard unsaved changes? Edits will be
  lost."* becomes **true** with this task; it needed no rewrite, only a button
  that means it.
- Do not add a per-file discard, a "discard this rule set" affordance, or an
  undo of the discard. One would need a history entry carrying a whole
  snapshot, which `HistoryEntry` is not, and the confirmation is the disclosure
  instead.
- Do not make the port's revert write anything, or change `fallback_saved`'s
  shape.

## Evidence I will check

1. Gate exit 0; CI green on six legs; the six default frames unmoved
   (`45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`).
2. **The case the register was opened on:** a dirty rule set listed in the
   drawer — slice 8's capture shows `main.toml` — is gone from the list after
   Discard, and `save_diff_total` is zero. A test, not a screenshot.
3. One test per identity case: added rule disappears; deleted rule returns with
   **the same `NodeId`**; edited rule keeps its id; root settings return.
4. A test that `Undo` after a revert does nothing rather than resurrecting a
   ghost.
5. Mutations: revert the fallback drafts only (the defect itself); revert
   without restoring ids; leave the history in place. Three reds.

## If something here is wrong

The id change in §2 is the part I am least sure of — if `SavedRule` cannot carry
a `NodeId` without disturbing something I have not seen, **stop and report**
rather than reverting content without identity. A revert that silently
renumbers rules would be a worse defect than the one it fixes.
