# Dev-team task 049 — the number the field writes over

**Issued:** 2026-12-05
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-05
**Design:** [MK-028](../../done/MK-028-routes-workbench.md) — the BODY card's
per-row table. **Read its *Per row* table before starting**: the Value column
is specified as *"JSON editor / string / **number** / hidden depending on
operator"*, and `number` is not `integer`.
**Closes:** **D-46 (S1)**
**Found by:** the dev team, in task 048 §4, going past the letter of the audit
onto acceptance 5 — typed into every editor and Settings field one character
at a time, probed, and reported rather than fixed. Confirmed at review by an
independent runtime probe.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Can a decimal be typed into each numeric operator? | **L2a, headless** | `0.5`, `1.05`, `2.00`, `-2.5`, `1.5e2`, typed **one character at a time**, on all five operators; the field keeps the text and the stored number is the typed number |
| Is the stored value the typed value? | **L2a** | `0.5` must store `0.5`, not `0.0` |
| Are the other operator categories unchanged? | **L2a** | string, `EqualTyped`, `ArrayContains`, `EqualInteger`, `ArrayLengthEqual`/`AtLeast`, `Exists`/`Absent` |
| Is the header path unchanged? | **L2a** | `X-Env` still shows `x-env` — see §4 |
| Does changing the operator still re-project the value? | **L2a** | §5's first bullet |
| Do undo and redo still show the restored value? | L2a | `sync_body_history_item` untouched |
| Does a committed decimal leave no pending draft? | L1 | `has_pending_drafts()` false after the commit |
| Capture rig? | — | **no.** See below |

**No capture-rig run.** Nothing moves: this is what a field holds and what the
workspace stores. Task 046 answered the renderer question for a held slot in
decoded pixels, and task 048 needed no pair for the same reason.

**Every case must fail before the fix.** Four tasks running where that rule
found something: D-37's twelve, D-40's thirteenth, task 047's first filler,
and task 048's six.

## 1. What is wrong

Measured, typing one character at a time, on `GreaterThan`:

```
typed "0.5"  -> field shows "0.5.0", stored Number(0.0)
typed "1.05" -> field shows "1.05.0", stored Number(1.0)
```

The mechanism is one line of re-projection. `update_body_draft`
(`app/drafts.rs:651`) commits on **every keystroke that parses**, and then
calls `sync_body_draft_condition` (`:810`), which overwrites the draft's
condition — **the text under the caret** — with the canonical projection.
`project_body_condition` (`model/src/workspace_port/mapping.rs:439`) renders a
number with `serde_json::Number::to_string()`, so `5` comes back as `5.0`.

Typing `5` therefore **lengthens the field by two characters** the user did not
type, and the next character lands somewhere else. For `EqualInteger`,
`ArrayLengthEqual` and `ArrayLengthAtLeast` the same arm renders `5` as `5`,
text-identical, which is why only the five `BodyOpCategory::Number` operators
are defective.

**Why this is S1, and the same S1 as D-43.** The application **stores a number
the user did not type and shows it as theirs**. `0.5` stored as `0.0` inverts a
`GreaterThan`, and this mockup is the specification for the product. It is
wider than D-43: five of eighteen operators, and every value with a fractional
part.

**It breaks two written contracts.** MK-028's Value column says `number`. And
the model layer specifies and tests decimals the GUI cannot enter —
`map_body_condition` parses these operators through `serde_json` and `as_f64`
(`mapping.rs:149`), and `workspace_port`'s own round-trip test feeds them
**`2.5`, `-2.5` and `1.5e2`** (`memory_tests.rs:164`). The port is right. The
editor cannot reach it.

## 2. The fact that makes this small — do not re-derive it

**Nothing depends on the draft text equalling the canonical rendering.**
`rule_draft_is_pending` (`app/workspace_session.rs:358`, its body loop at `:415`) compares
`map_body_condition(&payload.path, payload.op, &payload.value)` against the
canonical condition — **the mapped value, not the text**. Verified at review.

So the re-projection is not holding up the dirty logic, the pending-draft
prompt, or the save path. On the body path it is **display only**. That is the
whole reason this task is not a redesign.

Task 048 already made this choice for the weight field: after a successful
commit the typed text is **not** rewritten, so `007` stays `007` and stores 7.
The same application does the opposite here. **Only one of the two can be
right, and task 048's is the one that keeps what the user typed.**

## 3. The tempting fix that does not work

Rendering the number in its shortest round-tripping form — `5.0` → `5`, so the
re-projection becomes text-identical — looks like a two-line fix. **It is not
enough, and the task will not be accepted with it.**

A trailing zero breaks it again. Typing `2.00`, character by character: `2.0`
parses, projects back as `2`, the field loses the character the user typed, and
the final `0` lands against `2` to give **20**. Any input whose canonical form
differs from the typed text by one character has the same shape, and trailing
zeros guarantee one exists.

**`2.00` typed one character at a time is a required case** (§7), precisely so
this shortcut cannot pass.

The direction the dev team proposed in the review request is the right one:
**stop rewriting a text field while it is being typed into.**

## 4. The family, and what is *not* in this task

The post-commit re-projection is a family of five, all reached from the typing
path in `app/drafts.rs`:

| Function | Reached from | Rewrite today |
|---|---|---|
| `sync_body_draft_condition` `:810` | `update_body_draft` | **defective** — §1 |
| `sync_header_draft_condition` `:542` | `update_header_draft` | `X-Env` → `x-env` |
| `sync_respond_draft` (`app.rs:2842`) | `:267`, `:282`, `:338`, `:353` | `007` → `7` |
| `sync_rule_match_draft` (`app.rs:2816`) | `:195`, `:205` | none measured |
| `sync_root_setting_draft` (`app.rs:2801`) | `:40`, `:51` | `08080` → `8` mid-typing |

**Only the first is in scope.** The others rewrite to text that is identical or
that converges on the right value — task 048's probe measured `08080` ending
as port **8080** and `007` ending as delay **7** — so they are surprising
mid-typing and not defective. **Do not change them, and do not change the
header path**: `X-Env` → `x-env` is canonical behaviour, ruled **not a defect**
in task 047's review, and a fix that silently takes it away has broken
something that worked.

If the shape you choose naturally covers one of the other four, **say so in the
review request with the before and after** — do not take the opportunity.

**The in-tree pattern for a field-aware sync is already here**:
`RespondDraftField` and `RuleMatchDraftField` parameterise their syncs by which
field was edited, so the sync does one field's work and leaves the others
alone. The body sync takes no such parameter. That is the gap, and whether to
close it that way is yours.

## 5. What must not change

- **Changing the operator must still re-project the value.** `BodySetOp` goes
  through the same `update_body_draft`, and a value's representation can
  legitimately need re-rendering for a new operator. A fix that suppresses the
  re-projection unconditionally breaks this; a case must hold it.
- **Undo and redo.** `sync_body_history_item` (`app.rs:2996`) re-projects on
  the history path, where re-projecting is correct — it is restoring a stored
  value, not following a caret. Task 048 added `sync_per_rule_draft` for
  exactly that reason. Leave the history syncs alone.
- **`EqualTyped` canonical JSON.** `{"a": 1}` → `{"a":1}` and `1e3` → `1000`
  are normalisations of the same value; whatever happens to them, the **stored
  value must not change**. Record what the field shows before and after.
- **The pending and dirty logic.** §2 says the text is not load-bearing there;
  prove it rather than assume it — `has_pending_drafts()` must be false after a
  decimal is typed and committed.
- **Empty and `Exists`/`Absent`** keep their meanings. An empty numeric value
  is the existing rejection, not a new one.

## 6. The class, and the fourth asking

Task 048's audit answered *"which inputs bind straight to a parsed value"* —
two, both fixed. This task's audit is the next question down: **after this
lands, is there any field where the value the workspace stores differs from the
text the user typed?** Walk it from the five syncs in §4's table, not by eye.

**And answer the question three tasks have now failed to close:** is *"typed
input is never lost"* true of this application, or where is it still not? Say
precisely. It has moved three times; a fourth is a finding, not a failure.

## 7. Required evidence

`.git-exclude/release-evidence/<date>-task049-numeric-body/`:

- every case **failing on the tree before the fix** and passing after, both
  outputs kept — the five operators × `0.5`, `1.05`, **`2.00`**, `-2.5`,
  `1.5e2`, each typed one character at a time;
- the unchanged-category cases, including the header path still showing
  `x-env`;
- the operator-change case (§5, first bullet);
- undo and redo of a body condition showing the restored value;
- `has_pending_drafts()` after a committed decimal;
- the §6 audit, walked from the table;
- the gate's real exit code.

## 8. Acceptance criteria

1. **D-46 closed.** Each of the five numeric operators accepts a decimal typed
   as a user types it, keeps the text, and stores exactly that number. `0.5`
   stores `0.5`.
2. **`2.00` typed one character at a time stores `2.0`** and the field holds
   `2.00`.
3. Every other operator category stores what it stores today, and the header
   path is untouched.
4. Changing the operator still re-projects; undo and redo still show the
   restored value.
5. The §6 audit is reported, and the *"typed input is never lost"* question is
   answered precisely either way.
6. Gate green; no pin, dependency or i18n change; nothing in §4's "not in
   scope" list or §9's exclusion list touched.

## 9. Scope, and what not to touch

- `app/drafts.rs`, `app/workspace_session.rs` if the sync needs a field, the
  BODY card in `screens/routes/rule_editor.rs` if the view must pass one,
  `app/headless_matrix.rs`. `model/src/workspace_port/mapping.rs` **only** if
  §3's shortcut is not what you build and a projection change is still needed —
  say why in the review request.
- **No pin change, no snora, no dependency work.**
- **Not in this task:** D-47 (the wizard's port, S2), D-48 (coalescing typed
  undo entries, S3 — MK-045's question), D-44, D-45, D-38, D-42, D-24, D-35.
- **No new i18n key.** Prefer the existing `FieldErrorKind::InvalidNumber`.

## 10. Known risks

- **§3's shortcut.** It passes a careless test. `2.00` is the guard.
- **Suppressing the re-projection unconditionally** would break the
  operator-change case in §5. One case holds it.
- **Taking the header lowercasing away as a side effect.** It is not a defect
  and it is not yours to remove here. Assert it.
- **Reaching into the model to fix a view problem.** `project_body_condition`
  is the canonical projection and other callers rely on it; a change there is a
  change to everything that renders a condition. Treat it as a last resort and
  justify it.

## 11. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default.
- Headless throughout.
- The full gate runs once, with its real exit code read directly, not through
  a pipe. If the exit code is lost, **run it again.**

## 12. Required review-request content

The evidence plan and its results; the failing-then-passing output per operator
and per value; where the suppression lives and why; the unchanged-category and
header assertions; the operator-change and undo/redo cases; the §6 audit and
the answer to the *"typed input is never lost"* question; gate status; review
focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
