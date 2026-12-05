# Dev-team task 052 — an operation is as wide as the mapping that commits it

**Issued:** 2026-12-05
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-05
**Design:** [MK-028](../../done/MK-028-routes-workbench.md) — the RESPOND card
and the rule's WHEN fields; [MK-045](../../done/MK-045-undo-redo.md) for the
history entry each edit pushes. Third task in this directory on the same
boundary, after 049 and 050.
**Closes:** **D-51 (S2)**
**Found by:** the dev team, in task 050 §6, probing the audit the task asked
for. Confirmed at review, **and widened at issue**: the register entry named
the respond group; a probe while writing this task found **the rule-match group
does the same thing**. Both halves, both groups, measured below.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does a rejection stand after the group commits? | **L1/L2a** | the four-step sequence on **both** groups; the problem must be gone and `has_pending_drafts` false |
| Does an undo leave a sibling field stale? | **L2a** | the same sequences; after the undo every field of the group must show what is stored |
| Is any other operation keyed finer than its mapping? | **L1** | §5's table, walked and reported — **not asserted** |
| Do task 046's banner labels still split URL path from method? | L1 | `banner_labels.rs`, unchanged and still asserting all 16 variants |
| Capture rig? | — | **no.** Nothing moves: a banner's presence and a field's text |

**Every case must fail before the fix.** Six tasks running.

## 1. What is wrong — both groups, measured

Two mappings commit several fields at once: `map_response` (mode, text, file
path, status, delay) and `map_rule_match` (URL path, its operator, method).
**Both are keyed per field in `TransientOperation` and re-rendered per field on
the history path.** Neither granularity matches the mapping's.

### The respond group, from task 050 §6

```
delay "12x"          -> rejected (key: Delay)
status "404"         -> still rejected (key moves to Status), draft "404", stored "201 Created"
delay "12"           -> COMMITS. clears Delay's key. problem STILL UP, pending false
one undo             -> stored "201 Created", draft still "404"
```

### The rule-match group, probed while writing this task

```
method "PATCH"       -> rejected (key: Method)
url path "/y"        -> still rejected (key moves to UrlPath)
method "GET"         -> COMMITS. clears Method's key. problem STILL UP, pending false
one undo             -> stored path "/api/orders", draft path still "/y"
```

Two defects in each, and they are opposite in direction:

- **(a) a rejection that stands over a correct state.** `clear_operation_problem`
  matches on the operation key; the commit cleared the key of the field that
  happened to be edited last, while the standing problem was keyed to a
  different field of the same group. The application says *"rejected"* with
  **nothing pending and the value correctly stored.**
- **(b) an undo that leaves a field lying.** The entry carries the whole group
  but `sync_history_drafts` re-renders the one field the entry is labelled
  with, so a sibling draft keeps text the workspace does not hold — and Save
  would write the stored value under it.

## 2. The rule, and why (a) is not a near miss

> **An operation is as wide as the mapping that commits it.**

For (a) this is not a preference: **a successful group commit is proof that no
field of that group is rejected.** The commit only happens when
`map_response` — or `map_rule_match` — returns `Ok`, and that call reads every
field of the group. So after a success there is no field of the group whose
text fails to map, and any standing rejection about one of them is false by
construction. Per-field keying was never right; it took a four-step sequence to
make it visible.

For (b) the mirror holds: an undo restores the whole group, so the whole
group's draft must follow it. **Task 048 set the precedent** —
`sync_per_rule_draft` clears the typed text *and* the message when a history
entry restores a stored number, for exactly this reason. Do the same, group-wide.

## 3. The fix is mostly a deletion, and task 050 is why

`sync_rule_match_draft` and `sync_respond_draft` each take a `field`. **After
task 050 removed the typing-path callers, each has exactly one caller left —
`sync_history_drafts`** (`app.rs:3050`, `:3053`) — and that caller is the one
that should never have passed a field.

So the parameter can go, and with it the defect: a re-render that cannot be
narrowed cannot leave a sibling stale. **Prefer making (b) impossible to
making it correct.** The same applies to the two `TransientOperation`
variants: drop their `field` and the type stops anyone keying a group edit to
one of its fields.

Both history syncs must also **clear the group's problem**, as
`sync_per_rule_draft` does: after an undo the rejected text is gone, so the
rejection must go with it.

## 4. What must not change

- **`HistoryEntry::RuleMatch` keeps its `field`.** `banner_key`
  (`app.rs:371`) splits *"URL path changed"* from *"Method changed"* on it —
  task 046, closing D-28 — and `banner_labels.rs` asserts all 16 variants with
  no wildcard. **Do not collapse the two labels.** The field stays in the
  *entry*; what changes is that nothing reads it to decide what to re-render.
- **`HistoryEntry::Respond`'s field is already unused by the label** (one key,
  `UndoResponseChanged`). Leaving it is fine; removing it is churn. Your call,
  and say which.
- **The per-condition operations are correct and are not in scope.**
  `TransientOperation::Header`/`Body` are keyed by index because
  `map_header_condition` and `map_body_condition` map **one condition each** —
  the granularity already matches. `Root(key)` likewise: `map_root_setting`
  takes one key. `PerRule { field }` likewise, from task 048.
- **No typing-path re-render returns.** Task 050's separation stands: the
  history path re-renders, the typing path never does.

## 5. The audit — walk it, do not assert it

**Report a table of every `TransientOperation` variant against the mapping
that commits it, and say for each whether the granularity matches.** Six
variants; two are wrong today and this task fixes them. **Prove the other four
rather than reasoning about them** — a one-line probe each is enough.

This instruction exists because **task 049's handoff asserted that four
re-render sites were safe, on evidence that had only ever typed forward, and
D-49 was sitting in two of them.** The architect's error, and the reason this
section says *walk*.

While you are there: **is any other mapping in `workspace_port` group-wide?**
`map_response` and `map_rule_match` are the two this task knows about. If
there is a third, report it; do not widen.

## 6. Scope, and what not to touch

- `app.rs` (the two `TransientOperation` variants, the two syncs, the two arms
  of `sync_history_drafts`), `app/drafts.rs` (the operation construction),
  `app/headless_typing.rs`. Nothing else.
- **No pin change, no snora, no dependency work.**
- **No model change.** Decomposing `map_response` so each field maps alone is
  **not** the fix and is probably impossible: MK-028's own mutex hint says
  *"Inline text and a served file cannot both be set on one rule"*, so those
  fields constrain each other by design. The group is correct; only the keying
  is wrong.
- **Not in this task:** MK-063 and MK-064's implementations, D-50, D-47, D-48,
  D-44, D-45, D-38, D-42, D-24, D-35.
- **No new i18n key**, and no change to any existing string.

## 7. Two carried line items

Both recorded in task 051's review as due when `headless_derived.rs` is next
open. Named here instead of hoped for; either may be **declined with a
reason**, neither may be silently skipped.

1. **The `>= 90` floor is the file's weakest assertion.** Every input carries
   an id and there are 28, so assert **the set of distinct ids equals a
   recorded list**: a new `text_input` must then be added to the list, as the
   exceptions lists already require, and a lost one fails. It will not catch a
   new *surface* — say so where you write it.
2. **The header comment states a two-way division** (screen vs store) where
   task 051's review found three: the derived matrix guards the *mechanism* and
   the screen, the caret edit guards *caret stability*, and the hand-written
   cases guard D-49's *shape* and the store. Without that line the next reader
   will assume the caret edit covers D-49, which on the current fixtures it
   does not.

## 8. Known risks

- **Collapsing task 046's two labels** while removing a `field`. §4's first
  bullet; `banner_labels.rs` is the guard and it must stay green.
- **Fixing (a) by clearing every problem on any success.** That would silence
  a rejection about a *different* rule or a different domain. The clear is
  group-wide, not application-wide: same rule, same group.
- **Re-narrowing the history re-render later** because a test is easier to
  write that way. §3 asks for the parameter to be gone for this reason.
- **Reaching into the model.** §6.
- **Widening on §5's last question.** Report a third group-wide mapping; do
  not fix it here.

## 9. Required evidence

`.git-exclude/release-evidence/<date>-task052-granularity/`:

- both four-step sequences **failing on the tree before the fix** and passing
  after, both outputs kept, each showing the problem gone, `has_pending_drafts`
  false, and every field of the group agreeing with the store after the undo;
- a case proving the clear is **group-wide and not wider** — a rejection on
  another rule or another domain survives;
- `banner_labels.rs` green, and the URL-path and method labels still distinct;
- §5's table, walked, with the one-line probe behind each row;
- §7's two items, each done or declined with a reason;
- the gate's real exit code.

## 10. Acceptance criteria

1. **D-51 closed on both groups.** After a group commit no rejection stands
   and nothing is pending; after an undo every field of the group shows what is
   stored.
2. Neither history sync takes a field, and neither `TransientOperation`
   variant carries one — the defect is structurally gone, not patched.
3. Both history syncs clear the group's problem, and the clear is group-wide
   and no wider, proved by a case.
4. Task 046's labels still split URL path from method; `banner_labels.rs`
   unchanged and green.
5. §5's table is reported for all six variants, each row walked.
6. §7's two items are each done or declined with a reason.
7. Gate green; no pin, dependency, model or i18n change; nothing in §6's
   exclusion list touched.

## 11. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default. Headless throughout.
- The derived matrix added ~4 s to the suite in task 051. **Watch the total**;
  if these cases push it past ~12 s, say so with the figure.
- The full gate runs once, with its real exit code read directly, not through
  a pipe. If the exit code is lost, **run it again.**

## 12. Required review-request content

The evidence plan and its results; both failing-then-passing sequences; what
the two syncs and the two operation variants look like now; the group-wide-but-
no-wider case; §5's table and its probes; §7's two items; gate status; review
focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
