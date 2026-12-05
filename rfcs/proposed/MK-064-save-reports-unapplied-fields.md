# RFC MK-064 — Save reports the fields it did not apply

**Status.** Proposed
**Tracks.** What Save does, and says, when a field's draft does not parse.
**Touches.** `app/global_save.rs`, `app/workspace_session.rs`,
`shell/bottom_drawer.rs`, the banner in `shell/view.rs`, `crates/i18n`.
**Follows.** MK-039 (the feedback banner), MK-045 (its priority order),
[MK-063](../accepted/MK-063-fallback-save-in-history.md) (the fallback save as
a history entry). **Answers** the owner's decision of 2026-12-05 on **D-50**:
*report, do not refuse.* **Absorbs the remaining half of D-44.**

## 1. Context — what the owner decided, and what it does not yet say

Probed on the tree: type `70000` into the listener port. The field keeps
`70000`, a rejection is raised, and the workspace holds **7000** — the last
prefix that parsed. Save then writes **7000**, and composes *"Saved — changes
take effect on the next request."*, which the user does not see, because the
problem banner outranks the notice. Dismiss that banner first and **nothing**
says the file and the field disagree.

The same holds for the respond delay (`12x` saves 12), a numeric body value
(`1.5.` saves 1.5), and the weight and priority fields MK-043 gained in task
048.

The owner decided **report**. Refusing was considered and rejected: one bad
character in one field would block every unrelated edit, and MK-063 already
settled that this application reports partial outcomes honestly rather than
refusing them.

**What "report" does not yet say** is what is reported, where, in what words,
and — the part that decides whether reporting works at all — **whether the
report can be seen**. That is this RFC.

## 2. The thing being named: an unapplied field

A draft that does not map is **not a save failure.** Every file the save was
asked to write is written, faithfully, and the canonical workspace is exactly
what it was before Save. What is wrong is narrower and has no name in the code
today:

> **An unapplied field** is a draft whose text does not map to a canonical
> value, so the value the user is looking at is not the value that was saved.

Three properties follow, and they are why this is not `Partial`:

- it is known **before** the save begins, not discovered during it;
- it is about a **field**, not a file;
- the save's own outcome is unaffected — `completion()` stays a statement about
  files, and this RFC does not add a fifth value to it.

## 3. One predicate, two consumers

**The application already knows.** `WorkspaceSession::has_pending_drafts`
returns true in exactly this state — it is what makes leaving the workspace ask
first — and `rule_draft_is_pending` reaches it by mapping each draft and
comparing the mapped value.

It answers *"is anything pending"*. This RFC needs *"what"*.

**Requirement.** The predicate yields the field identities, and both consumers
read the same list: the leave prompt (which only needs to know whether it is
empty) and the save report (which names them). One source of truth, already
tested, with one caller today and two after this.

A field identity must carry enough to be named on screen without the view
guessing: which screen, which rule if any, and which field. The draft-field
enums already in the tree — `RespondDraftField`, `RuleMatchDraftField`,
`PerRuleNumber`, `WorkspaceRootKey`, and the header and body condition indices
— are the vocabulary; this RFC does not invent a parallel one.

**Field set.** Every draft that can fail to map: the root settings (listener
IP, listener port), the rule match (URL path, method), the respond fields
(status, delay, inline text, file path), each header condition, each body
condition, and the per-rule weight and priority. Fallback files are covered by
MK-063 and are **not** in this list: their content does not parse, so it cannot
fail to.

## 4. Where the user learns it

### 4a. The drawer — the record

`last_save_report_lines` gains one labelled line in the shape of the lines
already there:

```
Not applied: listener port — the field does not hold a number
```

One entry per unapplied field, each naming the field as the screen names it
and the reason as the rejection already words it. When there are none, the
line is **absent**, not *"none"* — the drawer's `SaveNone` is for an empty list
that was asked for, and this list is not asked for.

### 4b. The banner — the part that decides whether reporting works

A drawer the user does not open reports nothing. So the save's outcome must
reach the banner, and today it cannot: the rejection outranks it.

**The rule this RFC adds, and it is a rule rather than a priority row:**

> **One statement per subject. The newest statement that subsumes an older one
> replaces it.**

The rejection banner's subject is *the listener port field*. The save outcome's
subject **includes** that field and says more about it — that the file was
written without it. So the save outcome replaces the rejection. The sentence
becomes one statement, not two competing ones:

> *Saved. The listener port was not applied — the field does not hold a
> number.*

**This is not a priority inversion**, and it does not disturb what MK-045 and
task 047 settled:

- An **undo** banner describes something still true, and *"Saved"* does not
  subsume *"there is something to undo"* — different subjects, so the undo
  banner keeps its place. **That is D-44's remaining half, answered**: a fresh
  notice does **not** outrank a standing banner in general; it replaces one only
  when it is about the same thing. (MK-063 dissolves D-44's original case
  separately, by making the fallback save an undo entry of its own.)
- A **rejection** that no save has spoken about keeps its place too. Only the
  save outcome that names the same field replaces it.

**When the replacement ends.** The save outcome is transient, like every
notice. When it goes, the rejection is still true — the field still does not
hold a number — so it returns. A dismissal of the save outcome is not a
dismissal of the rejection: they are one statement on screen and two facts
underneath, and only the newer one was dismissed.

### 4c. What is *not* changed

- **The unsaved count.** The canonical was written faithfully, so the count
  drops, and that is correct. The disagreement is between the draft and the
  canonical, which is what §3's predicate tracks and what the leave prompt
  already acts on.
- **What is stored.** That a prefix was committed at all is D-46's and D-49's
  mechanism, not this RFC's. This RFC describes a workspace that already holds
  a prefix and must say so. If a later task stops committing prefixes, this
  report gets quieter and stays correct.

## 5. Wording, for the owner

Proposed, both locales, as one key per half so the field name and the reason
compose:

| Where | English | Japanese |
|---|---|---|
| Banner, one field | Saved. The listener port was not applied — the field does not hold a number. | 保存しました。リスナーポートは適用されていません — 数値ではありません。 |
| Banner, more than one | Saved. 2 fields were not applied. | 保存しました。2 件のフィールドが適用されていません。 |
| Drawer label | Not applied | 未適用 |

The reason clause is **the rejection's own wording**, not a second phrasing of
it, so the user reads the same sentence they already saw. MK-036 binds: every
locale moves together, and the field names are the nouns the screen uses.

## 6. Non-goals

- **Refusing the save.** Decided against by the owner, 2026-12-05.
- **A fifth `GlobalSaveCompletion`.** `completion()` stays about files.
- **Changing what is stored**, or when a draft commits — D-46, D-49, D-47.
- **Coalescing typed undo entries** — D-48, MK-045's question.
- **A "go to field" action in the drawer.** The field is named; the user can
  navigate. *Less is more*; if the sessions show the name is not enough, it
  becomes its own item.
- **Multi-level undo**, still deferred beyond this roadmap.

## 7. Acceptance criteria

1. Saving with an unapplied field writes every file it was asked to write, and
   `completion()` is unchanged by the unapplied field's existence.
2. The drawer names each unapplied field, by the name the screen uses, with the
   rejection's own reason, in both locales. With none, the line is absent.
3. The banner states the save **and** the unapplied field in one sentence, and
   is seen — proved on a tree where a rejection banner is standing.
4. When the save outcome goes, the standing rejection returns, because it is
   still true.
5. A standing **undo** banner is **not** replaced by a save outcome — different
   subjects.
6. The leave prompt and the save report read the **same** list, and the
   predicate has exactly one definition.
7. Every case fails on the tree before its fix. Headless throughout; no
   capture rig unless a layout claim appears, in which case one pair.

## 8. Open questions for the owner

1. **The wording in §5**, both locales.
2. **The plural banner** — is a count enough when more than one field is
   unapplied, with the names in the drawer, or should the banner name them? The
   recommendation is the count: naming three fields in a banner makes a
   paragraph of a strip.
