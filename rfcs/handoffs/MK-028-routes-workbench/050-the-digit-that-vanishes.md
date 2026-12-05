# Dev-team task 050 — the digit that vanishes, and the predicate that compares text

**Issued:** 2026-12-05
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-05
**Design:** [MK-028](../../done/MK-028-routes-workbench.md) — the RESPOND
card's *"Delay | Number input in milliseconds; optional"* — and
[MK-030](../../done/MK-030-settings.md) for the listener port. Filed here
rather than split between them because **the mechanism is one**, and task 049
in this directory is its other half.
**Closes:** **D-49 (S1)**
**Found by:** the dev team, in task 049 §6, walking the question the task set
rather than the file list it gave. **The handoff's §4 table said these syncs
were safe. It was wrong**, and the review says so; the probe behind it had only
ever typed forward into an emptied field. Confirmed at review by an
independent probe.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does replacing a digit in the middle keep the rest? | **L2a, headless** | delay `100`, `1000`, `105` and port `8080`: Home, Delete, one digit — the field and the store must both hold the five-hundred-ish number the user meant |
| Is the whole class closed, not two instances? | **L2a** | one case per field these three syncs cover: status, inline text, file path, URL path, method, listener IP |
| Does the leave prompt still settle? | **L1** | §3 — the predicate, after a committed edit, on **every** draft kind |
| Do undo and redo still re-render? | **L2a** | the history path keeps its sync |
| Does an invalid draft still survive an unrelated undo? | L1 | `undo_and_redo_preserve_unrelated_invalid_rule_and_root_drafts`, unchanged |
| Capture rig? | — | **no.** Nothing moves; this is what a field holds and what the store holds |

**Every case must fail before the fix.** Five tasks running where that rule
found something, the last of them §3's shortcut failing 15 of 25.

## 1. What is wrong

Measured, replacing the first digit — click, `Home`, `Delete`, type:

```
delay  100  + '5'  ->  field "50",   stored 50      (500 meant)
delay  1000 + '5'  ->  field "50",   stored 50      (5000 meant)
delay  105  + '5'  ->  field "55",   stored 55      (505 meant)
port   8080 + '4'  ->  field "480",  stored 480     (4080 meant)
port   3000 + '4'  ->  field "4000", stored 4000    (correct — see below)
```

`sync_respond_draft` (`app.rs:2842`, the `Delay` arm) and
`sync_root_setting_draft` (`:2801`, the `ListenerPort` arm) write the
**canonical number as a string** back into the draft after every keystroke that
parses. `100` with its first digit deleted is `00`, which parses as 0 and
renders as `0` — **one character shorter than the text it replaces**. The caret
no longer sits where the user left it, and the next digit lands against the
wrong text.

`3000` survives only by accident: `0` is rejected as a listener port, so
nothing is committed and nothing is re-rendered.

**Why this is S1, and plainer than D-46 was.** A character the user **did not
delete disappears**, and the field and the store then agree on the wrong
number — so nothing on screen contradicts it. `8080` → `4080` is an ordinary
edit: change the port, keep the rest. A participant changing a port or a delay
in an L3 session will do exactly this.

## 2. The rule, and the class

From task 049's review, and it is the sentence this task is built on:

> **A post-commit re-render is safe only when it is length-preserving and
> caret-stable.**

That is why the header-name lowercasing is harmless — `X-Env` → `x-env` is the
same length, so nothing moves — and why a number formatted from a parsed value
is not. Of the nine fields the three remaining typing-path syncs cover, only
**delay** and **listener port** are formatted from a parsed value today.

**Fix the class, not the two instances.** On the typing path, none of
`sync_respond_draft`, `sync_root_setting_draft` or `sync_rule_match_draft`
re-renders. The others are identity today and would become the same defect the
day a mapping stops being identity — which is how D-46 and D-49 both arrived.
Their call sites are `app/drafts.rs:40`, `:51`, `:195`, `:205`, `:267`, `:282`,
`:338`, `:353`.

**The history path keeps its re-render**, at `app.rs:3051`, `:3054` and
`:3057`. There it is restoring a stored value rather than following a caret,
which is correct and is what task 048 added `sync_per_rule_draft` for.

## 3. The coupling you must fix with it — measured, not argued

**Do not just delete the calls.** `WorkspaceSession::has_pending_drafts`
(`app/workspace_session.rs:347`) compares the **root drafts as text**:

```rust
if self.root_drafts.listener_ip != self.root_settings.listener_ip
    || self.root_drafts.listener_port != self.root_settings.listener_port.to_string()
```

Measured with the root sync removed and nothing else changed:

```
field "08080", canonical 8080, pending true
```

**A permanent leave prompt with nothing wrong to fix** — the opposite defect,
and quieter than the one being fixed.

**The remedy is the one already in this file twice.** `rule_draft_is_pending`
compares the **mapped** value for the rule match (`map_rule_match`), the
respond fields (`map_response`), and each header and body condition. The root
settings are the odd one out. Compare `map_root_setting` of the draft text
against the canonical value, and the predicate becomes uniform: **what it
means, not how it was typed.**

**One definition only.** [MK-064](../../accepted/MK-064-save-reports-unapplied-fields.md)
§3 is accepted and will later have this same predicate yield the *identities*
of the fields that do not map, so the leave prompt and the save report read one
list. **Do not add a second notion of "this field does not map"** — that RFC's
acceptance 6 forbids it, and this task is the one that sets the shape it will
extend.

## 4. An existing test asserts the behaviour that must change

`app/workspace_session_tests/draft_persistence.rs:140`,
`semantic_noop_projects_the_accepted_root_value_without_history_or_dirty_change`.
It types `0` before the current port and asserts at **line 150** that the draft
comes back as `3000`. That assertion encodes the leading-zero strip as
intended, and it is the only test that does.

**Change that one assertion; keep the other four and keep the test.** Its name
says what it protects — a semantic no-op creates no history and no dirt — and
the four assertions on `undo_stack`, `dirty_count`, `runtime_pending` and
`unsaved_hint` are that protection. Replace the first with the two facts that
are now true: the field **keeps `03000`**, and the workspace is **not pending**,
because `03000` and `3000` mean the same number.

Say in the review request that you changed it and why. **A changed assertion is
a changed specification**; it is not a test repair.

## 5. Also in this task: the split of `headless_matrix.rs`

**Authorized** — 1467 lines, raised twice. A **pure move** and nothing else:

- the same test names and the same test count before and after, nothing
  renamed, nothing rewritten, no case added or removed in the same commit;
- the typing matrix and the cases that extend it stay together;
- evidence is the two test lists, identical, and the count.

If the move and the fix cannot be kept legible in one commit, make it two
commits in this task. **Do not fold any behaviour change into the move.**

## 6. The audit, and the fifth asking

Task 049's audit asked *"where does the store differ from the screen"* and
found this. **Re-run it on the fixed tree** and report the table again — it
should now read *nowhere*, except the header-name lowercasing, which is by
design, and **D-47**, the wizard's port, which is out of scope.

**And answer the question four tasks have failed to close:** is *"typed input is
never lost"* true of this application? A qualified yes is an answer — name what
remains and why it is not loss. What is already known and deliberately outside
this task: **D-50**, where a committed prefix is written by Save, answered by
MK-064 after M6; **D-47**; and **D-48**, the granularity of typed undo entries.

## 7. Scope, and what not to touch

- `app.rs` (the three syncs' typing-path call sites), `app/drafts.rs`,
  `app/workspace_session.rs` (the predicate), `app/headless_matrix.rs`,
  `app/workspace_session_tests/draft_persistence.rs` (§4's one assertion).
- **No pin change, no snora, no dependency work.**
- **Not in this task:** D-47, D-48, D-50 and MK-064's implementation, D-44,
  D-45, D-38, D-42, D-24, D-35.
- **No new i18n key.**
- **Do not touch the header path.** `X-Env` → `x-env` is canonical and ruled
  not a defect in task 047's review. Assert it, do not change it.

## 8. Known risks

- **Deleting the sync calls and stopping there.** §3 is the guard, and it is
  measured: the leave prompt would stick for the rest of the session.
- **A second pending-predicate.** §3's last paragraph, and MK-064 §7.6.
- **Deleting the test in §4** instead of correcting one assertion, which would
  take four protections with it.
- **Fixing only delay and port.** §2: the class, not the instances.
- **Folding behaviour into §5's move.** Then neither half can be reviewed.

## 9. Required evidence

`.git-exclude/release-evidence/<date>-task050-vanishing-digit/`:

- every case **failing on the tree before the fix** and passing after, both
  outputs kept — the four caret-edit cases, and one per field in §2's class;
- the predicate after a committed edit on each draft kind, showing **not**
  pending;
- undo and redo still re-rendering;
- §4's test passing with its corrected assertion, and the other four intact;
- §5's two test lists, identical;
- §6's audit table and the answer to the *"typed input is never lost"*
  question;
- the gate's real exit code.

## 10. Acceptance criteria

1. **D-49 closed.** Replacing a digit in the middle of a delay or a port keeps
   every other digit, in the field and in the store. `8080` → `4080`.
2. No typing-path sync re-renders; the three history-path syncs still do.
3. **The leave prompt settles** after every committed edit, on every draft
   kind, and there is exactly **one** definition of a draft that does not map.
4. §4's assertion is corrected, its test kept, and the change declared.
5. §5's move is pure, proved by the two identical test lists.
6. §6's audit is reported and the *"typed input is never lost"* question is
   answered precisely.
7. Gate green; no pin, dependency or i18n change; nothing in §7's exclusion
   list touched.

## 11. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default.
- Headless throughout.
- The full gate runs once, with its real exit code read directly, not through a
  pipe. If the exit code is lost, **run it again.**

## 12. Required review-request content

The evidence plan and its results; the failing-then-passing output; what §3's
predicate now compares; the §4 assertion change, stated as a specification
change; §5's two test lists; §6's audit and the answer; gate status; review
focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
