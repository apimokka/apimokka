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
| 053 | [`053-the-save-that-can-be-stepped-back.md`](./053-the-save-that-can-be-stepped-back.md) | The whole RFC: one `FallbackSave` entry per save (never per file), undo restoring `saved` and the status while leaving the draft alone, redo re-committing the entry's own content, and dirtiness still derived with no new flag. Closes the save case of **D-44 (S3)**, registered since task 047 and disposed *after MK-063, deliberately*: `active_banner` is Error > Undo > Notice, so the save's notice is already suppressed whenever the undo stack is non-empty, and after this change it is unreachable for a save that wrote a file. One fact the register did not carry, re-measured before issue and changing the remedy: `FallbackSavedHint` is **also** the fallback editor's permanent footer line, so the notice duplicates a sentence already on screen. The rule issued with the task: one statement per save, the undo banner when there is an entry and the notice when there is not. Also carries task 052's owed assertion. **Issued 2026-12-05.** |
