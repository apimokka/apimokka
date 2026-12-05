# Dev-team task 054 — the field that says what is stored

**Issued:** 2026-12-05
**Issued by:** programme architect
**Design:** [MK-064](../../accepted/MK-064-save-reports-unapplied-fields.md),
accepted and **implementation authorized 2026-12-05**. Refines
[MK-032](../../done/MK-032-bottom-drawer.md) (the drawer),
[MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md) and
[MK-045](../../done/MK-045-undo-redo.md) (the banner), and MK-036 (wording).
**Closes:** **D-50 (S2)** and the **remaining half of D-44 (S3)**.

---

## 0. Why this is running now

MK-064 schedules itself *after M6* and says why: D-50 is S2 and M6's gate is
no unresolved S1. The same section says **"the implementation is authorized in
order, not in position"** — and in dependency order it is now next. After
tasks 052 and 053 there is no open S1, no open S2 in the editor, and M6 waits
on participant recruitment, which is the owner's and which no dev-team work
shortens.

Its one real dependency is satisfied rather than assumed: **§3's single
predicate exists.** Task 050 built `rule_draft_is_pending` and
`root_draft_is_pending` as one keyed comparison of mapped values, and task 052
settled how a key relates to the mapping that commits it. You are extending a
predicate, not writing a second one.

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does the save still write everything, with `completion()` unchanged? | **L1** | a save with one unapplied field, against the same save with none |
| Does the drawer name each field, in both locales, and vanish when there are none? | **L2a** | the drawer's lines, read |
| Is the merged banner sentence actually **seen** over a standing rejection? | **L2a** | `active_banner` on a tree with the rejection up |
| Does the rejection return when the save outcome goes? | **L2a** | dismiss the outcome; the rejection is still true |
| Is a standing **undo** banner left alone? | **L2a** | different subjects |
| **Does the standing field line survive two dismissals, a screen change and a reselection?** | **L2a** | 5a's walk, exactly as written |
| **Does typing into that field lose a character?** | **L2b** | **the `Live` harness**, not `Simulator` — see §4 |
| One predicate, one definition | **L1** | the leave prompt and the report read the same list |
| Capture rig? | — | **only if** you make a layout claim. One pair if so, and say why |

**Every case must fail before its fix** (§7.7). Eight tasks running.

## 1. What to build, in the order that keeps it reviewable

1. **The predicate yields identities.** §3: the same predicate the leave
   prompt uses returns *which* fields disagree, not only *whether* any do. The
   leave prompt then asks whether the list is empty. **One definition** — if a
   second appears, §7.6 has failed whatever else passes.
2. **The identity vocabulary.** §3 as amended after task 052:
   `RuleMatchDraftField`, `PerRuleNumber`, `WorkspaceRootKey`, the header and
   body condition indices — **and a respond field identity this RFC
   introduces**, because task 052 deleted `RespondDraftField` when the respond
   operation became one key per rule.
   **Do not key a `TransientOperation` to it.** The operation key is as wide as
   the mapping that commits it; the report identity is as narrow as the field.
   Re-keying would reopen D-51.
3. **The drawer line** (§4a), one per unapplied field, absent when there are
   none. `last_save_report_lines` is in `shell/bottom_drawer.rs:509`.
4. **The banner** (§4b): one statement per subject, the save outcome replacing
   a rejection about the same field and **not** replacing an undo banner.
5. **The standing field line** (§4c) — the part that makes the rest safe to
   miss, and the part to get right.

## 2. The field line is the acceptance, not the decoration

§4c exists because the owner asked whether a report can be missed, and the
answer was no until the field itself carried the fact. Two properties are
load-bearing:

- **It names the stored value**, not the failure. *"Rejected"* says the typing
  was refused; *"the saved value is 7000"* says what is true — and once a field
  diverges from the store, **nothing in this application shows the store
  today.**
- **It cannot be dismissed**, because it is a thing still true. Task 047
  settled that a banner carries transient statements and that what is still
  true keeps its place. The announcement is transient; the misstatement is
  permanent.

The precedent is `screens/routes/rule_editor.rs:709`, the inline JSONPath
warning: per field, derived from state, appended with `.extend(Option)`.
**Copy its shape and not its colour** — it hard-codes
`Color::from_rgb(0.85, 0.45, 0.0)` at `rule_editor.rs:712`; use a theme token.

## 3. The trap that has been paid for twice

**Append below the field. Never insert above it.**

iced keys widget state by position in the widget tree, so a conditional child
added *above* a focused `text_input` rebuilds it and the next keystroke is
lost. That is **D-37 and D-40**, found twice, and this task adds exactly the
kind of child that caused them. `.extend(Option)` adds no child at all when
there is nothing to say, which is also what task 047 blessed.

**And one more, from task 053's review:** the fix for a disappearing banner is
sometimes a permanent slot (`shell/view.rs` fills it with `Space::new()`), but
`Space::new()` is Shrink/Shrink and is kept, while a `Fixed(0.0)` child is
**void and dropped** by `Column::push`. If you reach for a placeholder, know
which you have.

## 4. The keystroke case must use the `Live` harness

§7.5b asks that typing into the field with the line present lose no character.
**`iced_test::Simulator` cannot answer that question** — it does not rebuild
the way the runtime does. `headless_typing.rs`'s `Live` harness holds a real
`UserInterface` with a persisted `user_interface::Cache` and reproduces the
rebuild; it is what caught D-37 and D-40 and what task 051's matrix is built
on. Use it, and say in your review request which harness each keystroke case
ran on.

Consider whether this field line belongs in **task 051's derived matrix** — it
is a new thing that appears next to inputs across surfaces, and the matrix's
own comment says it cannot see a new surface. If you add it there, the
recorded-id list is the mechanism; if you do not, say why not.

## 5. The three content items, and none of them are yours

MK-064 §8 tables two; §5 is the third. **Put all three in the review request
as proposals, in both locales, and change nothing until they are answered.**

1. **§5's wording**, all four rows, both locales.
2. **The plural banner** — a count, or the names? MK-064 recommends the count:
   naming three fields makes a paragraph of a strip. Implement the count and
   present both.
3. **The drawer label** *Not applied* / *未適用*.

Implement against the tabled wording so the work is reviewable, and keep every
string in the locale tables only, so a change is one edit per locale. Task
053's `banner_text` is the precedent for a template that takes a value.

## 6. One carried item, required

Task 053's review left one, and it is in the register under **D-44**.

`Message::Save | SaveAll` decides whether to set the notice by **inferring**
that an entry was pushed:

```rust
&& self.undo_stack().len() > undo_before
```

`push_undo` drops the front entry at `UNDO_STACK_DEPTH`, so **at the cap the
length never grows and the inference is wrong**. Measured at 50 entries deep,
with a save over three dirty files:

```
stack_len 50; top_is_fallback_save true; notice_set TRUE
after one dismiss: banner "notice"
```

The notice is set beside the entry, the banner hides it, and **✕ reveals it** —
D-44's own second half. **The save path knows whether it pushed an entry;
make it say so** instead of reading the stack. Add the case at the cap: this
is a defect a test at depth 3 cannot see.

## 7. Scope

- `app.rs` (the save report, the banner statement, the notice fix of §6),
  `app/workspace_session.rs` (the predicate yielding identities),
  `screens/routes/*` and `screens/settings*` (the standing line wherever a
  reportable field lives), the drawer, i18n (**every locale**), and headless
  tests.
- **No pin change, no snora, no dependency work. No model change** — §4d: that
  a prefix was committed at all is D-46's and D-49's mechanism, not this
  RFC's.
- **Non-goals, from MK-064 §6**, and in particular: do **not** change the
  unsaved count, and do **not** change what is stored.
- **Not in this task:** D-47, D-48, D-45, D-38, D-42, D-24, D-35.

## 8. Known risks

- **A second definition of the predicate.** §7.6, and the one thing that fails
  the task outright.
- **Inserting the line above the field.** §3.
- **Keying an operation to the new identity.** §1.2 — it reopens D-51.
- **Colour alone.** D-36: the line is text, and the token is the theme's.
- **Replacing the undo banner.** §7.5 — different subjects.
- **Reporting a group where a field can be named.** MK-064's *Granularity*
  paragraph; task 052's review states the rule it rests on.
- **A capture run nobody asked for.** Headless unless you make a layout claim.

## 9. Required evidence

`.git-exclude/release-evidence/<date>-task054-unapplied-fields/`:

- every case of §7.1–§7.6 failing before its fix and passing after;
- **5a's walk**, in full: two dismissals, a screen change, a reselection, the
  line still there and still naming the stored value;
- **5b's keystroke case, on the `Live` harness**, named as such;
- the leave prompt and the report shown reading one list, with the single
  definition pointed at;
- the three content items as proposals, both locales;
- §6's case at the cap, failing first;
- the gate's real exit code.

## 10. Acceptance criteria

Every criterion in MK-064 §7, each with at least one headless case, plus:

1. §6's carried item, with a case at the cap.
2. No second predicate; the leave prompt and the report read one list.
3. No `TransientOperation` keyed to the new field identity.
4. The standing line is appended below, non-dismissible, text, themed.
5. The keystroke case ran on `Live`, and you say so.
6. The three content items are presented and nothing is decided without the
   owner.
7. Gate green; no pin, dependency or model change; every new key in every
   locale.

## 11. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default. Headless unless §9 says
  otherwise.
- The suite is **~9.7 s** after task 053, against a ~12 s ceiling. **This task
  is likely to cross it.** If it does, say the figure and propose where to buy
  it back — task 051's review named the lever: the derived matrix's surface
  list, 121 instances over 28 ids, not the shapes.
- The full gate runs once, exit code read directly, **never through a pipe**.
  If the exit code is lost, run it again.

## 12. Required review-request content

The evidence plan and its results; the predicate's single definition and both
its consumers; where the standing line is drawn and which harness proved the
keystroke; 5a's walk; §6's before-and-after at the cap; the three content items
in both locales; the suite figure; what you declined and why; gate status;
review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
