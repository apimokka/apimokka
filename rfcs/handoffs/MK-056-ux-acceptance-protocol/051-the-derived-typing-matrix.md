# Dev-team task 051 — the matrix that writes its own cases

**Issued:** 2026-12-05
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-05
**Design:** [MK-056](../../accepted/MK-056-ux-acceptance-protocol.md) — the
**L2a** level, and its correction block's *"L2a absorbs load from L2b rather
than replacing it"*. **Follows** [task 043](./043-headless-ui-level.md), which
built that level.
**Closes:** the queue item standing since task 047's review — *the derived
typing matrix, accepted in principle, queued as its own task.*
**Recommended by:** the dev team, in task 047 §6, built as temporary code and
measured before being proposed.

---

## 0. Why now, and why this is the right next task

**Correction, 2026-12-05, the same day this was issued.** This section opened
by arguing that the task was chosen because *"it is the only item on the board
that cannot disturb M6"* — a behaviour change landing mid-session would mean the
sessions measured a build we had moved past. **The owner answered that the
concern does not arise:** a testing team is temporary and serialised against
dev-team work, and *"I will manage no concurrent jobs among you and the other
teams."* So that was not a live reason, and it is struck. It stays visible
because a handoff that quietly loses its stated reason is worse than one that
records a wrong one.

**The reason that stands is the second one, and it was always the stronger.**
Four tasks have paid for this task's case list. It also happens to change no
behaviour — no message arm, no view, no model — which remains true and remains
convenient, but it is a property of the work, not an argument for its order.

**And four tasks have now paid for its case list.** Task 047's review said the
derived matrix *"would not catch D-43 — it needs particular characters"*, and
queued it behind that defect. It was right. What has happened since is that
**D-43, D-46 and D-49 were all the same invariant broken in three places**, each
needing a different keystroke:

| Defect | What it took to see it |
|---|---|
| D-37, D-40 | two characters, any characters |
| D-43 | a letter, a space, a `.`, or a `-` in a number field |
| D-46 | a decimal point, typed one character at a time |
| D-49 | **a caret edit** — replacing a digit in the middle |

A hand-written list found each of them one task late. **Derive the fields from
the tree and the keystrokes from that table, and the guard covers a field added
next year that nobody remembers to list.**

## 1. The invariant, and the one it is not

> **The derived matrix guards the screen: a text field holds what was typed.**

It does **not** guard the store. D-43, D-46 and D-49 each broke both, so the
screen invariant catches all three — but a field that keeps the text and
commits something else is invisible to it. **That half stays with the
hand-written cases**, which know which model value each field maps to. Keep
them; this goes beside them, as task 047's review directed.

Say this division in the file's own comment. The next person must not read a
green derived matrix as *"what is typed is always stored"*, which is a claim
four tasks have now failed to make.

## 2. The four shapes, each from the table above

Per input, from the caret the click leaves:

- **(a) two characters**, as today's `TYPING_CASES` does — the rebuild class;
- **(b) one character per class** — a letter, a space, `.`, `-`;
- **(c) a decimal, one character at a time** — `0.5`;
- **(d) a caret edit** — `End`, `Home`, `Delete`, one character — and a
  **leading zero** typed at the front.

**(d) only means anything where the field already holds two or more
characters**; skip it elsewhere and say so in the output rather than silently.

After each, the field must hold exactly what the sequence should have left.
Report every failure with the surface, the field's index, what was typed and
what the field holds — the shape task 048's probe output already uses, which
read well in review.

## 3. The four things the experiment said it needs

From task 047 §6, measured there — do not re-derive them:

1. **only the top layer's inputs** — 26 of the 44 non-matches were behind a
   dialog;
2. **scroll to each field** — 2 were below the wizard's fold and accept input
   once scrolled;
3. **an empty-value rule** — 12 were empty fields whose placeholder was read as
   the value; the typing landed;
4. **the D-42 fields by name** — 4 are the two Settings fields with no
   `on_input`, and listing them by name is what makes a **new** untypable field
   fail.

## 4. The exceptions list must fail closed

This is the part that decides whether the guard survives a year.

**One field legitimately transforms what is typed**: a header **name** is
lower-cased by `http::HeaderName::from_bytes` — canonical, ruled **not a
defect** in task 047's review. It goes in a named list with that reason.

**Anything else that transforms must fail the test.** Not be tolerated, not be
pattern-matched away, not be absorbed by a loosened assertion. A new
transforming field is either a defect or a decision, and the test's job is to
force someone to say which. **A list of names with reasons; no predicates, no
wildcards.**

The body value's re-render on an **operator change** is not an exception: that
is not typing, and task 049 kept it deliberately.

## 5. It must be red on history — and there are four histories to try

A guard that was never red proves nothing, and this one can be proved against
four real defects it was not written for. Revert each, run **only** the derived
matrix, and keep both outputs:

| Revert | Expect |
|---|---|
| `rule_editor.rs` to its pre-task-047 strip shape | the warned rule's fields fail — five of them in the experiment |
| the weight/priority binding to its pre-task-048 shape | shape (b) fails on the per-rule field |
| `update_body_draft` to its pre-task-049 shape | shape (c) fails on a numeric body value |
| the respond and root syncs to their pre-task-050 call sites | shape (d) fails on the delay and the listener port |

**If any of the four does not go red, say so and say why** — that is a finding
about the guard, not a failure of the task, and it is more valuable than a
green run. Shape (b) on the weight field is the one to watch: the old binding
emptied the field, so the assertion must be *"holds what was typed"* and not
*"is non-empty"*.

## 6. The budget binds harder here than usual

The experiment was **125 inputs, 1.1–1.5 s** for one shape across 30 surfaces.
Four shapes could quadruple that, against a whole suite that runs in ~5 s
today.

- **Measure and report the cost**, before and after, for the suite and for the
  derived matrix alone.
- **If the derived matrix alone exceeds ~8 s, narrow it and say what you
  narrowed** — shape (d)'s two-character floor is the first lever, then the
  surface list, before anything is dropped.
- It runs on every `cargo test`, like task 043's matrix. If it cannot, that is
  a finding to report, not a reason to put it behind a feature flag quietly.
- `CARGO_BUILD_JOBS` stays at the gate's default. Headless throughout. No
  capture rig: nothing here is a layout claim.

## 7. Three carried line items, each independent

These have each been *"due when that file is next open"* for one or more tasks.
They are named here instead of hoped for. Any of them may be declined **with a
reason**; none may be silently skipped.

1. **`workspace_session.rs`** — `holds_unparsed_per_rule_text`'s locals are
   named `unparsed_weight` / `unparsed_priority` but hold the text whether or
   not it parses. Outstanding since task 048's review.
2. **`draft_persistence.rs:140`** — `semantic_noop_projects_the_accepted_root_value_…`
   no longer projects anything; task 050 corrected its assertion and **I told
   the dev team to keep the name**, which was wrong. Rename to
   `semantic_noop_keeps_the_typed_text_without_history_or_dirty_change`. **The
   architect's error, not the dev team's.**
3. **`RuleEditorDraft`** — `payload.respond.delay_milliseconds` is kept in step
   by nothing since task 050, and nothing reads it while a draft exists. Delete
   it. **If something does read it, stop and report** rather than working
   around it.

## 8. Scope, and what not to touch

- `app/headless_typing.rs` (or a sibling under it, if the derived matrix reads
  better apart — your call, and a pure addition either way), plus the three
  files in §7.
- **No behaviour change of any kind.** No message arm, no view, no model, no
  i18n. If the guard goes red on the current tree, **stop and report it** —
  that is a new defect, and it is not this task's to fix.
- **No pin change, no snora, no dependency work.**
- **Not in this task:** D-51, D-50 and MK-064's implementation, MK-063's
  implementation, D-47, D-48, D-44, D-45, D-38, D-42, D-24, D-35.

## 9. Known risks

- **A loosened assertion to make the 44 non-matches pass.** §3 names all four
  causes and they are all real properties of the harness. Fixing them is the
  task; tolerating them is not.
- **An exceptions predicate instead of a list.** §4. A pattern that forgives
  the header name will forgive the next transformation too.
- **Quadrupling the suite.** §6, with the levers in order.
- **Reading a green derived matrix as a store guarantee.** §1, and it must be
  written in the file.
- **Fixing a defect the guard finds.** If it goes red on the current tree,
  that is a register entry and a separate task.

## 10. Required evidence

`.git-exclude/release-evidence/<date>-task051-derived-matrix/`:

- the derived matrix green on the current tree, with the input count and the
  cost;
- **the four reverts of §5**, each with the matrix red and the field named, and
  an explicit note on any that did not go red;
- the before and after cost of the whole suite;
- what §3's four fixes do, each demonstrated on the input it was for;
- the exceptions list, and a proof that it fails closed — add a temporary
  transformation to one field and show the matrix goes red;
- §7's three items, each done or declined with a reason;
- the gate's real exit code.

## 11. Acceptance criteria

1. Every `text_input` on the top layer of every surface in the matrix is
   typed into, in all four shapes, derived from the tree and not from a list.
2. Green on the current tree, and **red on all four of §5's histories** — or a
   stated reason for any that is not.
3. The exceptions list is names and reasons, and **a new transformation fails
   the test**, proved by a temporary one.
4. The screen/store division in §1 is stated in the file, and the hand-written
   cases are kept.
5. The cost is measured and reported, and within §6's bound or narrowed with
   its reason.
6. §7's three items are each done or declined with a reason.
7. Gate green; **no behaviour change**; nothing in §8's exclusion list touched.

## 12. Required review-request content

The evidence plan and its results; the four reverts and what each proved; the
exceptions list and its fail-closed proof; the cost, before and after; what
§3's four fixes do; §7's three items; gate status; review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
