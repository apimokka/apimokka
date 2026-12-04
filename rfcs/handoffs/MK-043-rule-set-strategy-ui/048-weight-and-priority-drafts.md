# Dev-team task 048 — the two fields that keep no text, and the number nobody typed

**Issued:** 2026-12-04
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-04
**Design:** [MK-043](../../done/MK-043-rule-set-strategy-ui.md) — the per-rule
weight and priority fields. **Read its *Rule editor — per-rule weight /
priority field* section before starting; it is the specification this defect
breaks.**
**Closes:** **D-43 (S1)**
**Found by:** the dev team, in task 047, while proving acceptance 2 — probed
one keystroke at a time and reported rather than fixed. Confirmed at review by
runtime probe.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does weight keep the value already there? | **L2a, headless** | one case per character class — letter, space, `.`, `-` — each failing before the fix |
| Can a negative priority be typed? | **L2a** | `-5` typed **one character at a time**, as a user types; the stored value must be `-5` |
| Does empty still mean the default? | L2a | MK-043: empty = weight 1, priority 0 |
| Is the user told when the text does not parse? | L2a | the transient problem is raised, and cleared when it parses again |
| Is the undo stack still one entry per *value* change? | L1 | not one per keystroke |
| Capture rig? | — | **no.** See below |

**No capture-rig run.** This is a state and content question: the field keeps
what was typed, the model stores what parsed, and the user is told when they
differ. Nothing moves on screen — and the one thing that would have moved, a
banner appearing above a focused field, is what D-37 and D-40 closed.

**Every case must fail before the fix.** That is now three tasks running where
the failing-first rule found something: D-37's twelve, D-40's thirteenth, and
task 047's first attempt at the filler.

## 1. What is wrong

`crates/app/src/app.rs:1447-1452`:

```rust
Message::RuleSetWeight(v) => {
    self.update_rule_prototype(|prototype| prototype.weight = v.parse().ok());
}
Message::RuleSetPriority(v) => {
    self.update_rule_prototype(|prototype| prototype.priority = v.parse().ok());
}
```

(and `RuleWeightChanged` / `RulePriorityChanged` at `:1438-1441`, the same
shape). The field is then **rendered from the parsed value**
(`rule_editor.rs:341`, `:360`), so the text the user typed is never stored
anywhere. Two consequences, both measured:

- **Weight:** any non-digit empties the field, **including the digits already
  there**. `3`, then `x` → nothing. Also `' '`, `.`, `-`.
- **Priority:** the `-` of a negative number does not parse, so the field
  empties; the next keystroke starts from nothing. **Typing `-5` stores `5`.**

**The second one is why this is S1.** It is not loss — it is the application
**recording a number the user did not type and showing it as theirs**. A rule
whose priority is `5` instead of `-5` routes differently, and this mockup is
the specification for the product.

**It also breaks MK-043 in writing.** That RFC's per-rule field section says:

> Range: any integer (negative allowed for deprioritised rules).

The owner's testing rule is *"design specifications serve as the source for
test design"*. This is a case where the specification was right and the code
never met it, and nothing tested the specification.

## 2. The pattern to follow is already in the tree — twice

**Do not invent a mechanism.** Two fields in this application already do
exactly the right thing, and both keep the typed text, map it, and tell the
user when it does not map:

1. **The root listener port** — `app.rs:1735`:
   `session.root_drafts.listener_port = v.clone();` **first**, then parse, then
   `present_operation_problem(…)` on the error.
2. **The respond delay** — `drafts.rs:251`, `update_response_delay_draft`:
   `draft.response_delay = value;`, then `map_response(…)`, then
   `present_operation_problem(operation, "Response edit rejected", …)` on the
   error, `clear_operation_problem` on success, and `push_undo` **only when the
   mapped value actually changed**.

Weight and priority are the odd two out. Give them the same shape.

**Where the draft lives is yours to choose, under three constraints:**

- it is **not** part of the workspace model — the prototype
  (`session.prototype.rule_extras`) is not the snapshot, and the draft is not
  the prototype;
- it **survives switching rules and coming back**, as every other draft in this
  application does (MK-038's rule for fallback files, and `root_drafts` for
  Settings);
- the field renders **the draft** when there is one, and the stored value
  otherwise, so a rule that has never been typed into still shows its number.

## 3. What must not change

- **One history entry per value change, never one per keystroke.** The stack is
  25 deep (MK-045) and the banner names the top of it. `update_rule_prototype`
  already pushes only `if before != after`; keep that, and keep it comparing the
  **parsed** values.
- **The banner labels from task 046.** `banner_key` distinguishes weight from
  priority by `before.weight != after.weight`. That branch stays exact only
  while each call site mutates one field; do not collapse the two messages.
- **Empty keeps its meaning** — MK-043: empty weight is 1, empty priority is 0.
  An empty field is not an error and must raise no problem.
- The per-rule field appears only for `WeightedRandom` and `Priority`, and in
  Guided mode only when the "more" toggle is open. Do not change when it
  appears.

## 4. The class, not the two instances

Task 047's sweep found 15 placeholder sites where eight had been read by eye.
Do the same here before calling it done: **audit every `text_input` whose
`on_input` binds straight to a parsed value with no draft**, and report what
you find. Two are known. If there is a third, **report it — do not widen this
task to fix it** unless it is the same two lines.

The derived typing matrix from task 047 §6 would **not** have caught this
(it needs particular characters), which is why it is queued behind this task
rather than in front of it. Nothing in this task depends on it.

## 5. Scope, and what not to touch

- `app.rs` (the four message arms), `app/drafts.rs`, the per-rule field in
  `screens/routes/rule_editor.rs`, `app/headless_matrix.rs`. Nothing else.
- **No pin change, no snora, no dependency work.**
- **Not in this task:** D-44 (the undrawn "Saved" notice — held deliberately
  until MK-063), D-45 (MK-045's missing redo banner), D-38, D-42, D-24, D-35.
- **No new i18n key unless the invalid-value message needs one**, in which case
  every locale moves together (MK-036) and the wording is **proposed in the
  review request, not decided alone**. Prefer an existing `FieldErrorKind`
  message over a new string.

## 6. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default.
- Headless throughout; the typing cases cost fractions of a second.
- The full gate runs once, with its real exit code read directly, not through a
  pipe. If the exit code is lost, **run it again** — that was the right call in
  task 047 and it stays the rule.

## 7. Required evidence

`.git-exclude/release-evidence/<date>-task048-weight-priority/`:

- every case **failing on the tree before the fix** and passing after, both
  outputs kept — one per character class for weight, and `-5` typed one
  character at a time for priority;
- the empty-field cases, showing the MK-043 defaults unchanged;
- the undo-stack depth after typing a multi-character number, proving one entry
  rather than one per keystroke;
- the audit result from §4;
- the gate's real exit code.

## 8. Acceptance criteria

1. **D-43 closed.** Weight keeps what is typed and never loses the value
   already there; priority accepts `-5` typed as a user types it and stores
   `-5`.
2. The user is told when the text does not parse, by the mechanism the port and
   delay fields already use, and the message clears when it parses again.
3. Empty still means MK-043's default, and raises nothing.
4. One history entry per value change; task 046's weight/priority labels still
   hold.
5. **With this closed, *"typed input is never lost"* is true of the
   application** — or you say precisely where it still is not.
6. Gate green; no pin or dependency change; nothing in §5's exclusion list
   touched.

## 9. Known risks

- **A fix that validates by rejecting the keystroke** — refusing to store `x`
  so the character never appears — passes a careless test and is the same
  defect wearing a different coat: the user types and the application silently
  decides otherwise. The field must keep what was typed.
- **An entry per keystroke** would fill the undo stack with text edits and make
  the banner meaningless. §3's first bullet is the guard.
- **A draft that does not survive switching rules** would lose work in a way
  the current code does not; every other draft in this application survives it.
- **Scope creep through §4's audit.** Report a third instance; do not fix it
  here unless it is the same two lines.

## 10. Required review-request content

The evidence plan and its results; the failing-then-passing output per
character class; where the draft lives and why; the §4 audit; any proposed
message wording, in both locales; the undo-stack evidence; gate status; review
focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
