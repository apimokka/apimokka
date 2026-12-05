# Dev-team task 053 — the save that can be stepped back

**Issued:** 2026-12-05
**Issued by:** programme architect
**Design:** [MK-063](../../accepted/MK-063-fallback-save-in-history.md),
accepted and **implementation authorized 2026-12-04**. Refines
[MK-038](../../done/MK-038-fallback-editor-lifecycle.md) (the two-buffer
lifecycle) and [MK-045](../../done/MK-045-undo-redo.md) (the history and its
banner).
**Closes:** nothing in the register. It **removes an exception**: the fallback
save is the only committing action in the application with no history entry,
which is what task 044's unprimed subject walked into.

---

## 0. Why this is running now

MK-063's own scheduling line says it queues behind the open S1 work — task
047. **That work is done**, and after task 052 the register has no open S1 and
no open S2 in the editor. M6 now waits on participant recruitment, which is
the owner's and which no amount of dev-team work shortens. So this runs in
parallel with recruiting rather than after it.

It also runs **after** task 052 by preference, not by accident: that task
settled how `HistoryEntry` and the operation keys relate to the mappings that
commit them, and `banner_key`'s exhaustive match is now proven load-bearing by
a mutation. You are building on a mechanism whose rules were just restated.

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does one save push exactly one entry? | **L1/L2a** | a per-file save, a global save over three dirty files, and a partial failure — entry count and contents |
| Does undo restore `saved` without touching `draft`? | **L2a** | the file is Dirty again **holding the user's typing**, status restored with the content |
| Does redo re-commit the entry's content? | **L2a** | edit the draft between undo and redo; redo writes what was saved, not what is typed |
| Is dirtiness still derived? | **L1** | the sidebar dot and the top-bar count come back from restoring `saved` alone, with **no new flag** |
| Are Revert and Undo ever both live? | **L2a** | a just-saved file: Revert disabled, banner offers Undo |
| Is there exactly one statement per save? | **L2a** | §3 — measured today, and the rule below |
| `banner_key` exhaustive, every locale complete | L1 | task 046's guard, untouched and green |
| Capture rig? | — | **no.** A banner, a footer line, a dot and a count; nothing moves |

**Every case must fail before the fix.** Seven tasks running.

## 1. What to build

MK-063 specifies it; this section only fixes what the RFC left implicit.

- `HistoryEntry::FallbackSave { files: Vec<FallbackCommit> }` with
  `FallbackCommit { path, content_before, status_before, content_after,
  status_after }`, exactly as the RFC writes it.
- **One entry per save, never one per file.** A per-file Save gives one entry
  with one element; `Save all` gives **one** entry whose `files` are the keys
  it actually wrote, in canonical byte order. A partial failure records only
  `written_keys`. One step back reverses one user action.
- **Undo restores `saved` and `status_saved` only.** `draft` is untouched, so
  the user's typing survives and the file becomes Dirty again by derivation.
- **Redo re-commits the entry's `content_after`/`status_after`**, not whatever
  the draft holds — fallback typing pushes no entry, so a draft edited in
  between would otherwise make redo write something never saved.
- The banner label names the save. **The labels in MK-063's table are taken as
  accepted as tabled**; present them once more in both locales in your review
  request, with the noun each uses (§2).

## 2. The two content items that come back with the implementation

MK-063's acceptance record names both. **They are the owner's, not yours and
not mine** — put them in the review request as proposals and change nothing
until they are answered.

1. **The banner labels**, in both locales: *Saved `users.json`* / *Saved 3
   files*, and the Japanese forms. The multi-file form must say **files**, so
   that undoing a global save cannot read as undoing the rule changes too.
2. **The footer sentence.** MK-038's *"Saved — changes take effect on the next
   request."* has no replacement tabled. The requirement is that the footer
   and the banner **agree about what a save did**; the wording is MK-036's
   territory and the owner's call.

Implement against the tabled labels so the work is reviewable, and keep the
strings in one place so a wording change is one edit.

## 3. D-44, and the rule that closes its main case

**This is a registered defect, not a discovery.** **D-44 (S3)** records it
already — found and reported by the dev team in task 047, probed at review as
`notice=true, undo_stack=1, notice_drawn=false` — and its disposition is
*after MK-063, deliberately*. I re-measured it before issuing this task and it
stands: `active_banner` (`shell/view.rs:160`) is **Error > Undo > Notice**, and
a successful save sets `self.notice = Some(t(Key::FallbackSavedHint))`
(`app.rs:1003`), so the notice is suppressed whenever the undo stack is
non-empty — which, after any rule edit, is always. **After this task the
entry always exists for a save that wrote a file, so that notice is
unreachable in that path.** That is the half of D-44 this task closes.

**One fact the register did not have**, and it changes the remedy:
**`FallbackSavedHint` is also the fallback editor's permanent footer line**
(`fallback_editor.rs:149`, the Clean branch of `state_hint`). So the notice is
not merely unseen — it duplicates a sentence that is already standing on
screen in the one editor where the save happened. Deleting it there loses
nothing.

**The rule, and it follows MK-064 §4b — one statement per subject:**

> A save that wrote fallback files states itself through the **undo banner**,
> which is the statement that also offers the way back. A save that wrote
> **none** keeps the existing notice: there is no entry, the undo banner has
> nothing to say about this action, and on another screen the notice is the
> only confirmation the save happened. The **footer sentence stands either
> way** — it is a statement about the file's state, not about this save.

So the notice assignment becomes conditional on whether this save pushed an
entry. **Do not** invent a coexistence rule, and **do not** delete the notice
outright: a workspace-only save still needs it.

**Report the count.** Say in your review request how many statements a user
sees for each of the three cases (per-file save, global save with fallbacks,
save with no dirty fallback). The answer must be **one**, plus the permanent
footer line.

**What this does and does not close.** It closes D-44's save case. D-44's
remaining half — whether a fresh notice should outrank a standing undo entry
in general — is answered on paper by MK-064 §4b and **closes only when MK-064
is also built**. Do not touch the precedence order in `active_banner`: say in
your review request that you left it alone.

## 4. The traps

- **One entry per file.** The commonest way to get this wrong, and it makes
  three undos out of one save.
- **Restoring both buffers on undo.** That undoes the *typing* as well as the
  commit — larger and more destructive than the user asked for, and MK-063
  rejects it explicitly.
- **Adding a dirty flag.** MK-038 derives dirtiness. If restoring `saved`
  alone does not bring back the dot and the count, the bug is elsewhere;
  **find it, do not add state.** Say so if you find one.
- **Letting redo read the draft.** §1.
- **A wildcard arm in `banner_key`.** Task 046's guard asserts every variant
  with no wildcard, and task 052 proved that class of guard bites. Adding a
  seventeenth variant must force the label decision, not default it.
- **Keying anything per file.** The lesson from task 052 restated: the entry is
  as wide as the action that commits it. A save commits a set of files, so the
  entry is per save and the banner names a **count**, not a file list.
- **Partial failure.** A write that fails part-way must record only what was
  written. An entry that claims an unwritten file will, on undo, write content
  over a file this save never touched.
- **The leave prompt.** Undoing a save makes files dirty again, so leaving must
  ask. It should fall out of derivation — **check it, and say which**.

## 5. Scope

- `app.rs` (`HistoryEntry`, `banner_key`, the save path, undo/redo
  application), `screens/routes/fallback_editor.rs` (the footer sentence
  only), i18n (the new keys, **every locale**), and headless tests.
- **No pin change, no snora, no dependency work. No model change.**
- **Non-goals, from MK-063:** multi-level undo inside the fallback buffer
  (D-39, deferred beyond this roadmap), undoing the workspace half of a global
  save, disk I/O, external-edit detection, and creating, renaming or deleting
  files.
- **Not in this task:** MK-064's implementation, D-50, D-47, D-48, D-44, D-45,
  D-38, D-42, D-24, D-35.

## 6. The external-edit requirement is a recording job, not code

MK-063 §*The external-edit case* concludes that production must guard the
undo-of-save write on the same terms as the save write, because a banner click
is less deliberate than a typed save. **Confirm that ROADMAP's *Deferred
beyond this roadmap* carries that requirement**, and if it does not, say so —
do not add it yourself; tell me and I will.

## 7. One carried item, required

Task 052's review left one assertion owed, and it is recorded in the register.
**Do it in this task** — it is one line in a file you are not otherwise
opening, which is exactly why it will be lost if it waits again.

In `app/workspace_session_tests/draft_persistence.rs`, the first block of
`undo_and_redo_preserve_invalid_drafts_of_other_groups_and_settings` must
assert that **no problem stands after the undo**. Then confirm it reds when
`sync_respond_draft`'s `clear_operation_problem` line is removed — **it does
not today; the whole 511-test suite stays green**, which is how the gap was
found. Report the before-and-after.

## 8. Required evidence

`.git-exclude/release-evidence/<date>-task053-fallback-save-history/`:

- the entry count for a per-file save, a global save over three dirty files,
  and a partial failure, each failing before the change;
- undo: content and status restored, **draft untouched**, file Dirty again,
  dot and count back, with the derivation shown rather than asserted;
- redo after an intervening draft edit;
- Revert disabled while Undo is offered, on the same file;
- §3's statement count for all three save cases;
- the leave prompt after an undo of a save, and which mechanism produces it;
- `banner_key` exhaustive and every locale complete;
- §7's assertion, with the mutation that proves it bites;
- the gate's real exit code.

## 9. Acceptance criteria

1. Every criterion in MK-063's own *Acceptance criteria* section, each with at
   least one headless case.
2. One entry per save in all three shapes, including partial failure.
3. Undo restores content **and** status and leaves the draft alone; redo
   re-commits the entry's content.
4. Dirtiness stays derived — **no new flag**.
5. Revert and Undo are never both live for one file.
6. §3's rule holds and the statement count is **one** in each case.
7. The two content items of §2 are presented in both locales and nothing is
   decided without the owner.
8. §7's assertion lands and is proved to bite.
9. Gate green; no pin, dependency or model change; every new i18n key in every
   locale; `banner_key` has no wildcard arm.

## 10. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default; headless throughout.
- The suite is **~8 s** after task 052. Say the figure if you push it past
  ~12 s.
- The full gate runs once, with its real exit code read directly, **not
  through a pipe**. If the exit code is lost, run it again.

## 11. Required review-request content

The evidence plan and its results; the entry shape as built; §3's statement
count for the three cases; the two content items as proposals in both locales;
§6's confirmation; §7's before-and-after; what you declined and why; gate
status; review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
