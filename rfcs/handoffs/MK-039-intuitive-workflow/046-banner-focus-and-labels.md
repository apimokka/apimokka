# Dev-team task 046 — the banner must not steal what is being typed, and must name the edit it undoes

**Issued:** 2026-12-04
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-04
**Design:** [MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md)
(the feedback banner) and [MK-036](../../done/MK-036-content-microcopy.md)
(the labels). Read MK-039's banner section before touching `shell/view.rs`.
**Closes:** **D-37 (S1)** and **D-28 (S2)**
**Found by:** task 044's L2c subject — the first unprimed driver this
programme has had. D-28 had been in the register since task 036's audit; what
task 044 added was a user who met it.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does a field keep focus while the banner appears? | **L2a, headless** | a new `headless_matrix.rs` case: two characters into a field whose first edit raises the banner, both must land |
| Does it hold for more than one field? | L2a | the same case for every field class the mechanism predicts (§2) |
| Does the banner name the edit it will undo? | **L1, unit** | one assertion per `HistoryEntry` variant against its key |
| Is it fixed in the running application? | L2b, one capture pair | the header-name field at **true 1280×800** on the Wayland rig, typed `x-env`, before and after |
| Did the labels stay translated? | L1 | the i18n completeness test that already exists |

**The headless case comes first and must fail before the fix.** D-37 was
invisible to 470 tests and to 320 matrix cells; a fix whose test never failed
proves nothing about it.

## 1. D-37 — typed input is silently discarded

`crates/app/src/shell/view.rs:40-43`:

```rust
let body: Element<Message> = match feedback_banner(app) {
    Some(banner) => column![tab_bar, banner, screen].into(),
    None => column![tab_bar, screen].into(),
};
```

With a banner the screen is child **2**; without it, child **1**. iced keys
widget state by position in the tree, so the screen's whole subtree — the
focused `text_input`, its cursor, its selection — is rebuilt when the banner
appears. The first keystroke creates the `HistoryEntry` that raises the
banner, focus is gone before the second, and **the rest of the characters are
dropped without a word**: `x-env` left `x`.

Confirmed on native Wayland at a true 1280×800, where it is worse — the
editor also scrolls back to the top, leaving the field being typed at the
bottom edge.

**The likely fix is a permanent slot**: always build three children and let
the banner's place hold an empty element of zero height when there is nothing
to show, so `screen` never changes index. **The test decides, not the
reading** — if an empty element still perturbs layout or state, say so and
report what you found instead of forcing that shape.

**Do not** fix this by re-focusing the field after the rebuild. That restores
focus but not the cursor position or the characters already typed, and it
would hide the defect from the test rather than remove it.

## 2. The scope is wider than what was observed

Only the header-name field was driven. The mechanism predicts the same loss in
**every** field whose first edit raises a banner that was not already up. Walk
the `HistoryEntry` constructors and cover, at minimum, one field per class:
rule match/path, a header name and value, a body path and value, a respond
field, and a root setting. Where a class cannot raise a banner from a first
keystroke, say which and why — that is a result, not an omission.

## 3. D-28 — the banner names an edit that did not happen

`crates/app/src/app.rs:362-388`, `HistoryEntry::banner_key`, maps ten variants
that are not a move to `UndoRuleMoved` ("Moved rule") and maps `RuleMatch` and
`Respond` to `UndoUrlPathEdited` ("URL path changed"). The register has
carried this since task 036. **Task 044 supplied the consequence**: the
subject **refused to press Undo**, because the banner described an edit it had
not made. A user declining a correct action because the interface stated a
falsehood is why this moved S3 → S2.

- **Only five `Undo*` keys exist** — `UndoRuleAdded`, `UndoRuleDeleted`,
  `UndoRuleMoved`, `UndoSettingChanged`, `UndoUrlPathEdited` — for twelve
  variants. New keys are needed, in **every locale together** (MK-036).
- **This is content judgement, not a mechanical remap**, which is why task 036
  reported it rather than fixing it. Propose the wording in the review request
  and name the user-facing noun each label uses; do not invent a twelfth
  concept where two variants honestly share one sentence.
- **Less is more** applies to the labels too: a user needs to know *what* will
  come back, not which internal variant produced it.
- Add **one unit assertion per variant** so a thirteenth variant cannot be
  added without choosing its label.

## 4. Scope, and what not to touch

- `shell/view.rs`, `app.rs`'s `banner_key`, the i18n keys and their locales,
  `headless_matrix.rs`, and one capture pair. Nothing else.
- **No pin change, no snora, no dependency work.** C7 is not open.
- **D-38 is not in this task** (the `en.rs` space runs and the `⌘K` chord). It
  is S3 and sits after M6 with D-24 and D-35.
- Do not take the opportunity to redesign the banner. MK-039 owns it; this
  task removes a defect inside it.

## 5. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default; no sustained all-core run.
- The headless case is the cheap level and is where most of this is proved —
  3 s against a capture rig.
- **One** capture pair, on Wayland at true 1280×800. Read the session table's
  **measured logical size and scale** before the first action: task 044's six
  scenarios ran 20 % oversized because only pixel sizes were checked.
- Documentation-only commits do not run the full gate; this one is not
  documentation-only, so it does.

## 6. Required evidence

`.git-exclude/release-evidence/<date>-task046-banner/`:

- the headless case **failing on the tree before the fix** and passing after,
  both outputs kept;
- the per-variant label assertions;
- the capture pair with a passing manifest, and the measured logical geometry
  quoted from the session table;
- the gate's real exit code, read directly and not through a pipe.

## 7. Acceptance criteria

1. D-37 closed: every character typed into a field whose first edit raises the
   banner lands, proved by a test that failed before the fix, for every field
   class in §2.
2. D-28 closed: every `HistoryEntry` variant announces an edit that happened,
   one assertion each, every locale complete.
3. No field loses its cursor position or selection when the banner appears,
   not merely its focus.
4. One Wayland capture pair at true 1280×800, geometry quoted from the measured
   logical fields.
5. Gate green; no pin or dependency change; D-38 untouched.

## 8. Known risks

- **A fix that re-focuses instead of not losing focus** passes a careless test
  and loses the user's characters anyway. §1's prohibition is the guard.
- **The label work is judgement and will come back for review.** Propose, do
  not decide alone; MK-036 is the territory and the owner's standard is *"for
  users not to be confused or misunderstand"*.
- **The scroll-to-top seen on Wayland may be a second defect** behind the same
  rebuild. If the focus fix does not remove it, open it rather than fold it in.

## 9. Required review-request content

The evidence plan and its results; the failing-then-passing headless output;
the field classes covered and any class that cannot raise a banner, with its
reason; the proposed labels with their reasoning; the capture pair with its
measured geometry; gate status; review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
