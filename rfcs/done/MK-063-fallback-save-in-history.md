# RFC MK-063 — The fallback save joins the history

**Status.** Implemented (Unreleased)
**Implemented 2026-12-05** by dev-team task 053 (`134ce47`), accepted the
same day (`48aeb9e`). Moved `accepted/` → `done/` on 2026-12-13: it had been
built for a week, and R2's GO criterion requires the index to agree with the
tree. Its *"lands after M6"* scheduling line is superseded by what happened —
the queue reordered and it was built before the sessions.
**Tracks.** One step back from committing a fallback `.json` file: the
`HistoryEntry` it has never had, and the banner that already exists.
**Touches.** `app.rs` (`HistoryEntry`, the save path, `banner_key`),
`shell/view.rs` (nothing new — the banner is reused), i18n (one or two keys,
every locale), `screens/routes/fallback_editor.rs` (the footer sentence only).
**Refines.** [MK-038](../done/MK-038-fallback-editor-lifecycle.md) (the
two-buffer lifecycle) and [MK-045](../done/MK-045-undo-redo.md) (the history
and its banner).
**Renumbered 2026-12-04, before acceptance.** Issued as MK-061 in `6897f68`;
**MK-061 and MK-062 were already reserved** in ROADMAP's cycle table — for C6
(publication readiness) and C7 (snora adoption beyond 0.42), both drafted
later by design. Those reservations hold; this RFC took the next free number.
**Does not supersede either.** MK-038's non-goal on **undo stacks inside the
buffer stands**; this RFC does not touch it.

## Context — why this exists, and what decided it

Task 044's L2c subject — the first unprimed driver this programme has had —
was asked to edit a fallback file, save it, and undo the save. It found
**Revert greyed and `Ctrl+Z` inert**, and recovered only because it had copied
the original text before typing.

The architect's first reading was that the subject had met MK-038's deferred
undo stacks. The project owner asked for that to be checked against their
written philosophy before it was recorded. **The check changed the answer**,
and the finding is recorded as an amendment in MK-038 (2026-12-04):

> This application already has a **one-step undo affordance**: the MK-039
> feedback banner, raised from a `HistoryEntry`, offered after every other
> committing edit. Rules auto-save *and* get an entry. **The fallback save is
> the only committing action in the application with no entry at all.**

So the subject met an **exception**, not a missing feature. The gesture it
reached for is the one this application teaches everywhere else.

**Decided by the project owner, 2026-12-04: yes.** The fallback save gets a
history entry, and full undo stacks stay deferred. This RFC is the design that
decision requires, and it is `Proposed` because the decision settled the
*principle*; the shape below is not yet accepted.

**"Less is more" is the argument for this, not against it.** The change
**removes an exception** instead of adding a concept: no new control, no new
surface, no new vocabulary, and one more `HistoryEntry` variant in a mechanism
that already carries sixteen.

## What one step back means

MK-038's model is two buffers per file: `saved` (the baseline, "on disk") and
`draft` (what the editor holds). Save is `saved ← draft`.

**Undo reverses the commit and nothing else:**

```
saved  ← the content this save overwrote        (restored)
draft  ← unchanged                              (the user's typing is kept)
```

The file therefore returns to its previous content **and becomes Dirty again,
holding exactly what the user had typed**. Nothing the user wrote is lost, and
no new state is needed: MK-038 derives dirtiness (`normalize(draft) !=
normalize(saved)`), so restoring `saved` alone brings back the sidebar dot and
the top-bar count by itself.

The alternative — restoring both buffers — would undo the *typing* as well as
the save, which is a larger and more destructive step than the user asked for.
It is rejected.

**The status code travels with the content.** MK-038 commits
`status_saved ← status_draft` in the same save ("Belongs to the same commit"),
so undo restores both or neither.

**Redo re-commits the content this entry recorded, not whatever the draft
holds at the time.** Fallback typing creates no history entry, so a draft
edited between undo and redo would otherwise make redo write something the
user never saved. The entry carries the content; redo is exact.

## What a save actually commits, which the entry must match

`App::save_workspace_and_fallbacks_with` is not one write:

- the per-file **Save** button commits one file;
- the top bar's **Save all** runs the workspace port first and only then
  commits every dirty fallback draft, in canonical byte order;
- a fallback write can **fail part-way**, leaving `written_keys` written and
  `remaining_keys` not.

**The entry covers exactly the files that save actually wrote** — one for a
per-file save, `written_keys` for a global one, and only `written_keys` when a
partial failure stopped the rest. One entry per save, never one per file, so
one step back reverses one user action.

**What "written" means here (D-63, 2026-12-20).** The fallback editor is
app-side in this application: the workspace port has no fallback `EditIntent`
and the file view carries no body, so a fallback file's content **and** status
live only in the session's four fallback maps, treated symmetrically (draft,
saved, dirty, commit with `status_before`, discard, the save leg). A save
commits to the session's saved state, not to a file; nothing about this entry
is asymmetric between content and status. R2 must carry both together — see
[MK-053](./MK-053-integration-boundary-and-workspace-adapter.md) §7.

**The workspace half is out of scope.** Rule edits auto-save and already carry
their own entries, and the save-diff drawer is their surface (MK-032). Undoing
a global save must restore the fallback files it wrote and **must not claim to
undo the workspace save**, which is why the label matters (below).

```rust
FallbackSave {
    /// One per file this save actually wrote, in the order written.
    files: Vec<FallbackCommit>,
}

struct FallbackCommit {
    path: String,
    content_before: String,
    status_before: String,
    content_after: String,   // what redo re-commits
    status_after: String,
}
```

## The label, and the one thing the user is owed

The banner names the edit it will undo (D-28, task 046). The shape rule now in
`en.rs` is verb-first past tense for structural actions, noun-first for
in-place edits, and a save is structural. **Proposed, not decided** — content
judgement goes to the owner (MK-036):

| Case | English | 日本語 |
|---|---|---|
| One file | Saved `users.json` | `users.json` を保存しました |
| Several | Saved 3 files | 3 件のファイルを保存しました |

The second form is what keeps a global save honest: it says *files*, so it
does not imply the rule changes come back too.

**The footer sentence changes either way.** MK-038's *"Saved — changes take
effect on the next request."* is where the user learns what a save did; with
this RFC it is also where they learn a way back exists for one step. The
wording is the owner's call; the requirement is that the two statements agree.

## Revert and Undo are disjoint in meaning, not in availability

MK-038's **Revert** discards a draft (`draft ← saved`, confirmed, destructive).
This RFC's **Undo** reverses a commit. After this RFC, a Clean file offers Undo
through the banner and Revert stays disabled — which is correct, and is the
first time that greyed control has told the truth.

**Amended 2026-12-05, task 053 — this section said they *never apply to the
same state*, and that was reasoned from a false premise.** The premise was *a
file with a draft to discard is Dirty, a just-saved file is Clean*; it ignores
that **a Clean file can be typed into while its save entry is still on the
stack.** The dev team measured it: save, then type, and Revert is live while
the banner still offers Undo.

**Decided: the behaviour stands, and this criterion changes.** Both may be
live, and that is correct, because:

1. **Dismissing the banner on the first keystroke would remove the recovery
   path exactly when it is most wanted.** Task 044's unprimed subject typed,
   saved, and then wanted back; a user who types after saving is the likeliest
   person in the application to need that Undo.
2. **The two are different actions and both honest.** Revert discards the
   typing; Undo reverses the commit and **keeps** it. Simultaneous
   availability is therefore not ambiguity.
3. Their statements have **different subjects** — the banner names the last
   committed action, the footer names the file's current state — so
   [MK-064](./MK-064-save-reports-unapplied-fields.md) §4b's *one statement
   per subject* is satisfied.

A fourth reason was considered and **dropped as wrong**: that dismissing the
banner on a keystroke would eat it, D-37's class. It would not —
`shell/view.rs` keeps the banner's place permanent, filling the slot with
`Space::new()`, which is D-37's own fix.

This is also the answer to the honest-minimum fallback recorded in MK-038: it
is no longer needed, because the thing it was going to apologise for exists.

## The external-edit case, answered rather than assumed

MK-038's amendment named this as the condition of a yes: *"the file may have
changed **outside** the application since the save. Undoing onto a file
someone else has edited would be destructive."* It is the ground the archived
[MK-016](../archive/MK-016-history-external-edit-safety.md) was named for.

**It does not block this RFC, for a reason that must be recorded rather than
waved through:**

1. **In the mockup the case cannot arise.** MK-038's *"Disk I/O (mockup keeps
   'disk' in memory as `saved`)"* non-goal means there is no file to change
   underneath us. This RFC inherits that non-goal unchanged.
2. **In production, undo-of-save is the same write as Save.** It writes known
   content over a path the application believes it owns — exactly what Save
   does, with exactly the same exposure. This RFC introduces **no new class of
   risk**; it adds one more write of a kind the product already performs.
3. **The asymmetry that is real is deliberation, not mechanism.** Save is
   typed and pressed; Undo is one click in a banner. A user can therefore
   overwrite an external change with less thought — so the protection must
   cover the undo path, not only the save path.

ROADMAP already defers *"external-edit detection and conflict handling"*
beyond this programme. **This RFC adds a requirement to that deferral: whatever
production builds must guard the undo-of-save write on the same terms as the
save write.** It is recorded there so the production project inherits it
instead of rediscovering it.

## Acceptance criteria

- A per-file save pushes exactly one `FallbackSave` entry; `Ctrl+Z` restores
  the previous content **and status**, and the file is Dirty again holding the
  user's typing.
- A global save pushes exactly one entry covering the files it wrote; a
  partial failure records only `written_keys`.
- Redo re-commits the content the entry recorded, not the current draft.
- The banner names the save, and for a multi-file save does not imply the
  workspace save is included.
- **Amended 2026-12-05:** Revert and Undo are disjoint **in meaning**. Both
  may be live for one file — a file saved and then typed into — and that is
  correct; see the section above for why the original *never both live* was
  derived from a false premise.
- The footer sentence and the banner agree about what a save did.
- Every new i18n key exists in every locale; `banner_key` keeps its exhaustive
  match with no wildcard arm (task 046).
- One headless case per criterion. Zero errors, zero warnings.

## Non-goals

- **Multi-level undo inside the fallback buffer.** MK-038 defers it; this RFC
  does not change that, and ROADMAP's *Deferred beyond this roadmap* now
  carries the entry MK-038's non-goal pointed at (D-39, 2026-12-04).
- **Undoing the workspace half of a global save.** Rules auto-save with their
  own entries.
- **Disk I/O**, inherited from MK-038.
- **External-edit detection**, deferred beyond this roadmap — with the added
  requirement above.
- Creating, renaming or deleting files.

## Accepted, 2026-12-04 — and what still comes back

The project owner accepted this design the day it was written. Two things are
**not** settled by that acceptance, and neither may be decided alone:

1. **The labels above are a proposal inside an accepted design**, which is how
   D-28's labels were handled in task 046. They are taken as accepted **as
   tabled** unless the owner says otherwise; the implementation presents them
   once more in its review request, in both locales, with the noun each one
   uses.
2. **The footer sentence has no wording yet.** MK-038's *"Saved — changes take
   effect on the next request."* must agree with whatever the banner says, and
   this RFC deliberately tabled no replacement. It comes back as a proposal
   with the implementation (MK-036 is the territory).

**Scheduling.** This lands after M6's sessions; it is not an M6 blocker. The
programme is dependency-ordered, so it queues behind the open S1 work — task
047 — rather than against a date.

**Amended 2026-12-05 — the queue is discharged and this is now running.**
Task 047 is done, and after task 052 the register has no open S1 and no open
S2 in the editor. M6 waits on participant recruitment, which is the owner's
and which no dev-team work shortens, so this runs **in parallel with
recruiting** rather than after the sessions. Issued as
[task 053](../handoffs/MK-063-fallback-save-history/053-the-save-that-can-be-stepped-back.md).

**This RFC treats the save's existing feedback as untouched, and it is not.**
The suppression is **D-44 (S3)**, registered since task 047, whose disposition
is *after MK-063, deliberately*; re-measured 2026-12-05 before the task was
issued. `active_banner` is **Error > Undo > Notice**, so the notice a
successful save raises is already suppressed whenever the undo stack is
non-empty — and, a fact the register did not carry,
`FallbackSavedHint` is **also** the fallback editor's permanent footer line,
so the notice duplicates a sentence already on screen. Once a save pushes an
entry, that notice is unreachable in the path. The rule issued with the task,
following [MK-064](./MK-064-save-reports-unapplied-fields.md) §4b's *one
statement per subject*: **a save that wrote fallback files states itself
through the undo banner; a save that wrote none keeps the notice; the footer
sentence stands either way, because it is about the file's state and not about
this save.**
