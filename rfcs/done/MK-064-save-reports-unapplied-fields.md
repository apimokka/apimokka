# RFC MK-064 — Save reports the fields it did not apply

**Status.** Implemented (Unreleased)
**Implemented 2026-12-05** by dev-team task 054 (`68f77c6`), with **§5
completed by [MK-065](./MK-065-the-rejection-speaks-the-users-language.md)**
on 2026-12-13 — §5's interim was decided at task 054's review and never
built, and MK-065's tasks 056 and 057 replaced the clause outright rather
than applying it. Moved `accepted/` → `done/` on 2026-12-13. Its *"scheduled
after M6"* line is superseded by what happened: it was built before the
sessions.
**Tracks.** What Save does, and says, when a field's draft does not parse.
**Touches.** `app/global_save.rs`, `app/workspace_session.rs`,
`shell/bottom_drawer.rs`, the banner in `shell/view.rs`, `crates/i18n`.
**Follows.** MK-039 (the feedback banner), MK-045 (its priority order),
[MK-063](./MK-063-fallback-save-in-history.md) (the fallback save as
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

> **An unapplied field** is a draft whose mapped value disagrees with what is
> stored — including a draft whose text maps to nothing at all — so the value
> the user is looking at is not the value that was saved.

**Amended 2026-12-05, in task 050's review.** This read *"a draft whose text
does not map"* when the RFC was accepted. Failure to map is the **narrower**
condition and it misses a real case: after an undo of a grouped respond edit,
the status field can show `404` over a stored `201 Created` — and `404` maps
perfectly well (**D-51**). Keying on disagreement catches it, catches D-50, and
**dissolves a limitation of §3 that would otherwise have had to be confessed**:
the respond fields map as one group, so *failure to map* is group-wide and
cannot name which field, where *disagreement* is per field —
`draft.payload.respond.status` against `canonical.respond().status()` is a
comparison that exists today. The trigger widens; the owner's decision, the
sentence in §5 and the standing line's shape are untouched.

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
enums already in the tree — `RuleMatchDraftField`, `PerRuleNumber`,
`WorkspaceRootKey`, and the header and body condition indices — are the
vocabulary; this RFC does not invent a parallel one.

**Amended 2026-12-05, after task 052.** This paragraph named
`RespondDraftField` as well. **That enum is gone**: task 052 closed D-51 by
making the respond operation one key per rule, because `map_response` commits
the five fields together, and nothing then read the enum — keeping it would
have meant an `allow(dead_code)` and an invitation to re-key the operation to
it. So this RFC does introduce a respond field identity, and the distinction
that task established is the reason it may:

> **The operation key is as wide as the mapping that commits it. The report
> identity is as narrow as the field.**

Two granularities, two purposes. The key decides whose rejection a commit
clears, and keying it per field is what produced D-51. The identity decides
what a report can name, and the *Granularity* paragraph below requires it be
per field precisely where the mapping is shared. **An implementation of this
RFC must not key a `TransientOperation` to the identity it introduces.**

**Granularity.** Because the condition is disagreement rather than failure to
map, every field in the list below is comparable **on its own**, even where the
mapping that commits it is shared. The respond fields are the case that proves
it: `map_response` maps mode, text, file path, status and delay as one group,
so one bad delay blocks the other four — but each of the four can still be
compared with its own canonical value and named. Do not report a group where a
field can be named.

**Field set.** Every draft that can disagree with what is stored: the root settings (listener
IP, listener port), the rule match (URL path, method), the respond fields
(status, delay, inline text, file path), each header condition, each body
condition, and the per-rule weight and priority. Fallback files are covered by
MK-063 and are **not** in this list: their content does not parse, so it cannot
fail to.

## 4. Where the user learns it

### 4a. The drawer — the detail

`last_save_report_lines` gains one labelled line in the shape of the lines
already there:

```
Not applied: listener port — the field does not hold a number
```

One entry per unapplied field, each naming the field as the screen names it
and the reason as the rejection already words it. When there are none, the
line is **absent**, not *"none"* — the drawer's `SaveNone` is for an empty list
that was asked for, and this list is not asked for.

### 4b. The banner — the announcement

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

### 4c. The field says so itself — the part that makes the announcement safe to miss

**Revision, 2026-12-05, on the owner's question: is a report safe enough if the
user misses it?** As §4a and §4b stood, no. The path to silence is short and a
user walks it reflexively:

- the merged statement appears in the **error** banner, whose ✕ sends
  `DismissProblem` → `clear_transient_problem()`, which **discards** the
  problem rather than hiding it. **One click and both the save report and the
  rejection are gone for good**;
- or it appears in the **notice**, whose ✕ clears it, the rejection returns
  because it is still true, and a second ✕ discards that. **Two clicks.**

And underneath either path lies the asymmetry that makes this worse than an
ordinary missed message: **the announcement is transient and the misstatement
is permanent.** The field goes on showing `70000` for the rest of the session.
Every later glance at that screen asserts a port the file does not hold, with
nothing to contradict it.

**The taxonomy we already have decides this.** Task 047 settled that a banner
carries *transient statements*, and that a thing **still true** keeps its place
because it describes something still the case. An unapplied field is a thing
still true. **So it does not belong in a dismissible banner at all** — the
banner is the announcement; the field is the record.

**Requirement.** A field whose draft does not map carries its own standing
line, derived from §3's predicate, **not dismissible**, text and not colour
alone (D-36):

```
Not applied. The saved value is 7000.
```

**It names the stored value.** That is the fact the user actually needs and the
one thing nothing in this application shows today: once a field diverges from
the store, the store becomes invisible. *"Rejected"* tells the user their
typing was refused; *"the saved value is 7000"* tells them what is true.

**The precedent is in the tree**, and it is the right shape already:
`screens/routes/rule_editor.rs:709` draws an inline warning under a body path
that starts with `$.` — per field, derived from state, persistent while true,
appended with `.extend(Option)`. Two constraints come with it:

- **Append below the field, never insert above it.** A conditional child above
  a focused `text_input` rebuilds it and the next keystroke is lost — D-37 and
  D-40, paid for twice. Appending leaves the earlier children's indices alone;
  `.extend(Option)` is also the treatment task 047 blessed, since it adds no
  child at all when there is nothing to say.
- **Use a theme token.** The existing warning hard-codes
  `Color::from_rgb(0.85, 0.45, 0.0)`. Do not copy that.

With the standing line present, the banner may be missed, dismissed, or
outranked and the user still cannot look at the field without being told. That
is what makes *report* sound rather than hopeful — and it is why this section,
not §4b, is the one that answers the owner's question.

### 4d. What is *not* changed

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
| The field's standing line (§4c) | Not applied. The saved value is 7000. | 未適用。保存されている値は 7000 です。 |

The reason clause is **the rejection's own wording**, not a second phrasing of
it, so the user reads the same sentence they already saw.

**Amended 2026-12-05, after task 054 — the rejection has no wording.**
`FieldErrorKind`'s `Display` is `write!(f, "{self:?}")`, so the rejection's own
words are `root_value: ValueOutOfRange`, not *"the field does not hold a
number"*. This section was written from what the sentence ought to be rather
than from what the rejection says; **the architect's error, and §9 was right
that only the implementation could settle it.** The same identifier is already
on screen today — inline in Expert mode — which is now **D-52 (S3)**.

**Corrected 2026-12-07: the interim below was decided and never built, and
the architect twice described the tree as though it had been.** `unapplied_reason`
returns `Unapplied.reason` — the rejection rendered with `to_string()` — before
it ever reaches the stored-value clause, so the banner and the drawer row have
been showing `root_value: ValueOutOfRange` all along, in Guided as well as
Expert and in both locales. No interim is applied now:
[MK-065](./MK-065-the-rejection-speaks-the-users-language.md) task 056 is next
and replaces the clause with the sentence. The paragraph below is kept as
written so the error is legible, not tidied away.

**Interim, decided at review: the banner withholds the clause.** `{reason}` is
dropped from the banner sentence and the reason stays in the drawer, because a
Rust identifier in the most prominent sentence after a save is not a content
choice MK-036 permits, and in Japanese it would be a Japanese sentence with an
untranslated identifier in it. The field line is unaffected: it names the
**stored value**, which was always the half that carries §4c.

**The settled form is the owner's**, and it is one edit rather than two: a
sentence per `FieldErrorKind` variant, in both locales, fills this clause and
closes D-52 together. MK-036 binds: every
locale moves together, and the field names are the nouns the screen uses.

**Superseded 2026-12-06 by [MK-065](./MK-065-the-rejection-speaks-the-users-language.md).**
Two things were wrong with the paragraph above. The sentences are **not mostly
the owner's**: MK-036's validation-message register already specifies four of
them almost verbatim, so MK-065 §4 drafts the set in both locales rather than
tabling it. And a sentence per *variant* is the wrong shape — `root_value` is
one field string for fourteen settings, so the same `ValueOutOfRange` means
*"not an IP address"* for the host and *"outside 1–65535"* for the port. MK-065
§3 selects by `(identity, kind)` instead, on task 052's rule. This clause is
filled by **MK-065 task 056**, from the same table that fills the rejection
banner's own detail — which keeps the promise this section made: the user reads
the same sentence they already saw. The interim stands until then.

## 6. Non-goals

- **Refusing the save.** Decided against by the owner, 2026-12-05.
- **A fifth `GlobalSaveCompletion`.** `completion()` stays about files.
- **Changing what is stored**, or when a draft commits — D-46, D-49, D-47.
- **Coalescing typed undo entries** — D-48, MK-045's question.
- **A "go to field" action in the drawer.** The field is named; the user can
  navigate. *Less is more*; if the sessions show the name is not enough, it
  becomes its own item.
- **Multi-level undo**, still deferred beyond this roadmap.
- **A validation-display redesign.** §4c adds one line to the fields that can
  diverge, in the shape already drawn at `rule_editor.rs:709`. It does not
  unify the strip, the banner and the inline hints — MK-039 and MK-028 own
  those, and that is a larger question than this one.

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
5a. **The standing line is on the field and cannot be dismissed**, names the
   stored value, and survives dismissing every banner twice, a screen change
   and a reselection — proved by a case that walks exactly that path.
5b. **It is appended below the field**, and typing into that field with the
   line present loses no character — the D-37 case, re-run here.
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
3. **Nothing further is asked about safety.** §4c answers the owner's question
   of 2026-12-05 by moving the lasting half of the report off the banner and
   onto the field.

## 9. Acceptance — 2026-12-05

**Accepted by the project owner on 2026-12-05**, with §4c's revision in it, on
the same day the *report, not refuse* decision was made and the safety question
asked.

**The two questions in §8 are accepted as tabled.** The wording in §5 — three
sentences, both locales — and the plural banner carrying a **count** rather
than a list stand as proposed. **They come back with the implementation**, not
before it: §5's reason clause is the rejection's own wording, so it cannot be
settled until the implementation shows which rejection each field raises, and
MK-036 binds every locale to move together when it is. If a sentence reads
wrongly on screen, it is changed then, as content, not re-opened as design.

**What acceptance does not authorize.** This RFC is scheduled **after M6**:
D-50 is S2 and M6's gate is no unresolved S1. The implementation is authorized
in order, not in position — and it has one dependency that is not a schedule
item but a fact: **§3's single predicate must be the one the leave prompt uses.**
If an implementation grows a second definition of *"this field does not map"*,
it has failed §7.6 whatever else it passes.
