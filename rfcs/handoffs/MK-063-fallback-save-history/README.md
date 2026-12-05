# Handoffs — MK-063, the fallback save joins the history

[MK-063](../../accepted/MK-063-fallback-save-in-history.md) was accepted and
its implementation authorized on 2026-12-04, the day it was written. It
**removes an exception** rather than adding a concept: the fallback save is
the only committing action in the application with no `HistoryEntry`, which is
what task 044's unprimed L2c subject walked into when it found Revert greyed
and `Ctrl+Z` inert.

Two content items are deliberately unsettled by that acceptance — the banner
labels (taken as accepted *as tabled*) and the footer sentence (no wording
tabled at all) — and both come back with the implementation, in both locales,
for the owner.

| Task | Handoff | Covers |
|---:|---|---|
| 053 | [`053-the-save-that-can-be-stepped-back.md`](./053-the-save-that-can-be-stepped-back.md) | The whole RFC: one `FallbackSave` entry per save (never per file), undo restoring `saved` and the status while leaving the draft alone, redo re-committing the entry's own content, and dirtiness still derived with no new flag. Closes the save case of **D-44 (S3)**, registered since task 047 and disposed *after MK-063, deliberately*: `active_banner` is Error > Undo > Notice, so the save's notice is already suppressed whenever the undo stack is non-empty, and after this change it is unreachable for a save that wrote a file. One fact the register did not carry, re-measured before issue and changing the remedy: `FallbackSavedHint` is **also** the fallback editor's permanent footer line, so the notice duplicates a sentence already on screen. The rule issued with the task: one statement per save, the undo banner when there is an entry and the notice when there is not. Also carries task 052's owed assertion. **Complete** — `134ce47`, accepted 2026-12-05: built as MK-063 specifies, 522 tests green, and the seventeenth `banner_key` variant forced its own label rather than defaulting it. Four of five mutations I ran beyond theirs bite; the fifth is on a path no dispatcher can reach. **Two amendments to the RFC at review** — *Revert and Undo are never both live* was derived from a false premise, and the footer sentence stays as it is — and **one required item carried**: the one-statement rule holds below the undo-stack cap and fails at it, because the save infers from the stack growing and `push_undo` drops the front entry at 50. |
