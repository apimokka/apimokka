# RFC MK-038 — Fallback file editor: workflow and data lifecycle

**Status.** Implemented (v0.9.4)
**Tracks.** Viewing, editing, saving, and reverting fallback `.json` files (file-system routing) on the Routes screen.
**Touches.** `App` state, Routes centre panel, sidebar dirty markers, top-bar save chip, confirm dialog.
**Refines.** MK-028 (Routes workbench), MK-035 (state models).

## Summary

v0.6.2 introduced a fallback file editor that proved the surface but had the
wrong data lifecycle: a single mutable string per file, keystroke-incremented
dirty counters, a single-line input widget, and no way back. This RFC defines
the correct model: a **two-buffer (saved/draft) lifecycle per file** with
explicit save, confirmed revert, and live JSON validity feedback.

## Why explicit save (not auto-save)

Rule edits auto-save (MK-035) because each structured field edit is atomic and
always valid. Free-text JSON is different: while typing, the buffer passes
through invalid states. apimock-rs reads fallback files from disk per request,
so persisting transient states would have the running server serving broken
JSON mid-edit. Therefore:

| Surface | Save policy | Rationale |
|---|---|---|
| Rule editor fields | Auto-save (debounced) | Atomic, always-valid edits |
| Fallback file content | **Explicit save** | Transient invalid states while typing |
| Fallback status code | Explicit (saved with the file) | Belongs to the same commit |

JSON validity **warns but never blocks** saving — serving intentionally
malformed JSON is a legitimate test case for client error handling.

## Data model

Per file, keyed by file path:

```
saved:  String                  // baseline — what is "on disk"
draft:  text_editor::Content    // live editor buffer (created on first open)
status_saved / status_draft: String

dirty(path)      := normalize(draft.text()) != normalize(saved)
json_valid(path) := serde_json::from_str(draft.text()).is_ok()
```

`normalize` trims a trailing newline so widget round-trips don't create
phantom dirtiness. Dirtiness is always derived, never counted.

## Lifecycle state machine (per file)

```
            select file (first time)
[Untracked] ───────────────────────► [Clean]    draft ← saved
[Clean]   ── edit ─────────────────► [Dirty]
[Dirty]   ── edit ─────────────────► [Dirty]
[Dirty]   ── Save ─────────────────► [Clean]    saved ← draft
[Dirty]   ── Revert (via confirm) ─► [Clean]    draft ← saved
[Dirty]   ── switch file ──────────► [Dirty]    draft persists; sidebar shows ●
[Dirty]   ── close workspace ──────► confirm (existing DiscardChanges flow)
```

Drafts are per-file and survive switching files: the user can edit
`users.json`, peek at `health.json`, and return without losing work. The
sidebar shows a dirty dot (●) on every file whose draft differs from saved.

## User workflow

1. **View.** Click a file in the sidebar. The editor shows the draft (equal to
   saved on first open). Header: filename, `Serves: GET /users` pill,
   explanation line. Footer: validity badge + state hint.
2. **Edit.** Type in the multi-line editor. The file becomes Dirty
   immediately: sidebar dot appears, top-bar chip increments, Save and Revert
   enable, validity badge updates live (`✓ Valid JSON` / `⚠ Invalid JSON`).
3. **Save.** Per-file Save button, or the global top-bar Save (commits all
   dirty drafts). After save the footer reads "Saved — changes take effect on
   the next request." No server reload is required: apimock-rs reads fallback
   files per request.
4. **Revert.** Ghost button next to Save; destructive, so it routes through
   the standard confirm dialog (MK-034). On confirm, draft ← saved.

## Global integration

- Top-bar `Unsaved (N)` = dirty rule files + dirty fallback files, recomputed
  after every relevant message.
- Global Save commits all dirty fallback drafts (rules already auto-save).
- `Format JSON` pretty-prints the draft in place (an edit, not a save).

## Widget requirements

- `iced::widget::text_editor` with `Content` stored in `App`
  (`HashMap<String, Content>`); `Content` is stateful and not `Clone`.
- Monospace font at `size::MONO`; editor fills available height.
- `text_editor::Action` is `Clone + Debug`, so it can ride in `Message`.

## Acceptance criteria

- Editing never mutates `saved`; only Save does.
- Dirty state is derived; switching files preserves drafts and dots.
- Revert requires confirmation and restores the saved baseline exactly.
- Validity badge updates live and never blocks save.
- Top-bar chip counts rule + file dirtiness without double counting or
  keystroke inflation.
- Zero errors, zero warnings.

## Out of scope

- Multi-level undo within the buffer (the text_editor widget provides its own
  in-session editing; full undo stacks are deferred — see ROADMAP,
  *Deferred beyond this roadmap*, and the 2026-12-04 amendment below).
- Creating/renaming/deleting files (separate RFC, `+ Add file` stays stubbed).
- Disk I/O (mockup keeps "disk" in memory as `saved`).

---

> ### Amendment, 2026-12-04 — undo after save, checked against the owner's philosophy
>
> **Why this is here.** Task 044's L2c subject was asked to *"edit a fallback
> file, save it, then undo that"*. It saved, then found **Revert greyed and
> `Ctrl+Z` inert**, and recovered only because it had noted the original text
> before typing. The architect first recommended recording this as "an open
> design question". The project owner replied: *"Your recommendation is almost
> accepted. Verify carefully they match my fundamental philosophy and are kind
> to users."* This amendment is that check, and it changed the answer.
>
> **What the philosophy says** (owner's own words, project instructions):
> *"Finally clean, **safe** and secure, and robust and sophisticated design"*;
> *"APIs and UI/UX **for users not to be confused or misunderstand**"*;
> **"Less is more"**; and, for tests, *"Design specifications serve as the
> source for test design."*
>
> **What this RFC actually decided, and it was right.** The non-goals defer
> *"multi-level undo within the buffer… full undo stacks are a v2 item in
> ROADMAP"*, and the lifecycle diagram has no transition out of `Clean` back to
> the previous saved content. Deferring an undo stack is **"less is more"**
> working as intended. Nothing below asks for that stack.
>
> **Two things the check did find.**
>
> **1. The deferral points nowhere.** *"a v2 item in ROADMAP"* — **ROADMAP has
> no v2 item and no undo-stack entry at all.** The decision was made and then
> recorded only inside the non-goal that made it, so nothing would ever act on
> it. The owner's release rule — *"Verify all docs match changed requirements /
> design / specs"* — is exactly what this fails. Registered as **D-39 (S3)**.
>
> **2. The subject did not meet the deferred feature. It met an exception.**
> This application already has a **one-step undo affordance**: the MK-039
> feedback banner, raised from a `HistoryEntry`, offered after every other
> committing edit. Rules auto-save *and* get an entry. **The fallback save is
> the only committing action in the application with no entry at all**, so the
> gesture a user has learned everywhere else silently does nothing here. That
> is not a missing undo stack; it is one mechanism with one hole in it — and a
> learned gesture failing without explanation is precisely *"users confused or
> misunderstand"*.
>
> **The architect's recommendation, for the owner's decision.** Bring the
> fallback save into the existing history — one entry, the banner that already
> exists, one step back — and **leave full undo stacks deferred**. This is the
> "less is more" option, not the expansive one: it **removes an exception**
> rather than adding a concept, and it needs no new surface, no new control and
> no new vocabulary.
>
> **What must be designed before it would be safe**, and what may well be why
> this RFC stopped where it did: the file may have changed **outside** the
> application since the save. Undoing onto a file someone else has edited would
> be destructive — the opposite of the goal. That is the ground the archived
> [MK-016](../archive/MK-016-history-external-edit-safety.md) (*"local history,
> external edit reload, and non-destructive safety"*) was named for, and this
> RFC's *"Disk I/O (mockup keeps 'disk' in memory as `saved`)"* non-goal is
> what lets the mockup sidestep it. **A decision to do this must answer the
> external-edit case, not assume it away.**
>
> **If the owner decides against it, the honest minimum applies instead.** Then
> nothing may imply a way back that does not exist: a greyed **Revert** beside a
> just-saved file reads as *"undo exists, just not now"*, and the footer's
> *"Saved — changes take effect on the next request."* is where a user would be
> told that the previous content is not kept. Saying nothing is the one option
> the philosophy rules out.
>
> ---
>
> ### Decided by the project owner, 2026-12-04: **yes**
>
> The fallback save gets a history entry, and **full undo stacks stay
> deferred** — this RFC's non-goal on multi-level undo inside the buffer
> stands, and ROADMAP's *Deferred beyond this roadmap* now carries the entry
> that non-goal pointed at, which closes **D-39**.
>
> The design the decision requires is
> **[MK-063](../accepted/MK-063-fallback-save-in-history.md)**, accepted by the
> project owner the same day:
> one `HistoryEntry` per save covering exactly the files that save wrote,
> restoring content and status while **leaving the draft alone**, so the user's
> typing survives and the file simply becomes Dirty again. It answers the
> external-edit case rather than assuming it away — in the mockup it cannot
> arise (the *Disk I/O* non-goal), and in production undo-of-save is the same
> write as Save, so the requirement recorded in ROADMAP is that the protection
> cover both paths.
>
> **The honest-minimum fallback below no longer binds**, since the way back it
> was going to apologise for will exist. It stays on the record as the reasoning
> that made the question decidable.
>
> **Not blocking M6.** Either way this lands after the sessions. What does not
> wait: scenario 5's goal returns to MK-056's own *"save and then revert a
> fallback-file draft"*, because a goal must come from the design
> specification — a goal asking for a control the design does not offer tests
> the facilitator, not the interface. The facilitator records this gap as known,
> so a participant who reaches for undo is **logged, not rescued**.
