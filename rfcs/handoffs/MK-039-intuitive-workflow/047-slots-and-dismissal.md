# Dev-team task 047 — a slot that is held, and a dismiss that dismisses

**Issued:** 2026-12-04
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-04
**Design:** [MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md)
and [MK-045](../../done/MK-045-undo-redo.md) (the feedback banner and its
controls); [MK-028](../../done/MK-028-routes-workbench.md) for the rule
editor's own column. Read MK-045's *Feedback banner* section before §3 — it
draws the control this task repairs.
**Closes:** **D-40 (S1)** and **D-41 (S2)**
**Follows:** task 046, which closed D-37 and D-28. **D-40 was found by the dev
team during that task and correctly reported rather than fixed** — it was
outside §4's file list. D-41 was found by the architect reviewing it.

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Does a field keep its characters when the validation strip leaves? | **L2a, headless** | a thirteenth typing case on a rule that shows a warning; it must fail before the fix |
| Do the dead placeholders hide another instance? | **L1, gate** | a check that fails on any zero-size placeholder, run over the tree as it is today |
| Does the ✕ dismiss the banner? | **L2a, headless** | the banner is gone after the press, ⌘Z still works, and the next edit raises it again |
| Is anything needed from the capture rig? | — | **no.** See below |

**No capture-rig run is required for this task**, and the budget says to state
why rather than run one by habit. D-40 is D-37's mechanism in a second place,
and task 046 already answered *"does the permanent-slot fix hold in the real
renderer"* in the decoded pixels of a native-Wayland pair. D-41 is a state
question — whether the banner is on screen — not a pixel one. If something in
the work turns out to be a layout claim after all, say so and run one pair.

**The thirteenth case comes first and must fail before the fix.** Task 046
proved the point twice over: D-37 was invisible to 470 tests, and the first
attempt at its fix left all twelve cases still failing. A test that never
failed proves nothing.

## 1. D-40 — the validation strip is a second cause of the same data loss

`crates/app/src/screens/routes/rule_editor.rs:435`:

```rust
let mut outer = column![];
if let Some(strip) = validation_strip {
    outer = outer.push(strip);
}
outer = outer
    .push(action_header)
    // …
```

The strip is pushed **only when the rule has issues**. The first successful
edit clears them (`refresh_validation`), the strip leaves, every sibling moves
up one place, and the editor being typed into is rebuilt — so **the second
character is dropped**. The banner is already on screen by then, so task 046's
permanent slot cannot help: this is a different conditional child.

It is reached in the mock through `error-scenarios.toml` rule 1, and it is the
worst moment for it to happen: the user is **fixing an error** when the
application silently eats what they type.

Your own probe, kept in task 046's evidence, is the specification:

```
PROBE issues Some(1) -> Some(0); wanted "xy/api/orders", field holds ["x/api/orders"]
```

The candidate change you measured and reverted is the right shape — it is what
`shell/view.rs` now does — but **write the failing case first**, then apply it.

## 2. The class, not the two instances

Task 046 found the trap by falling into it: `Space::new().height(0)` left all
twelve cases failing. The reason is wider than the comment in `view.rs` says.

```rust
// iced_core::Size::is_void
matches!(self.width, Length::Fixed(0.0)) || matches!(self.height, Length::Fixed(0.0))
```

It is an **or**, and `row!` / `column!` reach the same `push` through
`with_children` → `extend` → `fold(push)`. So **every** zero-size placeholder
in this application is silently dropped, macro or builder, width or height.
There are seven, plus a trailing one in `settings.rs`:

`shell/view.rs:355`, `shell/top_bar.rs:138`, `:153`, `:186`,
`screens/routes/sidebar.rs:294`, `screens/routes/fallback_editor.rs:68`,
`screens/routes/rule_editor.rs:277`, `screens/dotted_path.rs:163`.

**None of them is a live defect** — each was read in review, and no stateful
widget follows one in its own container; `shell/view.rs:355` is unconditional
and simply dead. **They are not left alone for that reason.** Every one of them
reads as *"this holds the slot"* and does not, which is exactly the belief that
put D-37 and D-40 in the tree.

Required:

- replace them with `Space::new()` where a slot is genuinely wanted, and
  **delete** them where nothing is (an unconditional one holds nothing);
- add a **check to `scripts/check-release-gates.sh`** that fails on a
  zero-size `Space` anywhere in `crates/`, naming the file and the reason. One
  grep, with the explanation in the message, so the next person meets the rule
  instead of the bug.

**Consider, and report on — do not assume it is wanted:** the typing matrix in
`headless_matrix.rs` is a hand-written list of twelve classes, and `probe()`
already enumerates every `text_input` in the live tree. A matrix derived from
the tree would cover a field added next year without anyone remembering to add
it, and the twelve cases cost 0.14 s, so the budget is not the objection. The
objection might be noise — inputs that cannot raise a banner, or cannot be
reached by a click in the test window. **Say what you find and recommend;
scope does not grow on your own authority or mine.**

## 3. D-41 — the ✕ does nothing, so the banner never leaves

`shell/view.rs`'s `active_banner` returns `Undo` whenever `undo_stack` is
non-empty. The ✕ sends `Message::DismissNotice`, which clears `self.notice`
only, and the stack is popped by **Undo alone**. Confirmed at runtime in
review:

```
banner visible before dismiss=true, after dismiss=true, stack=1
```

Two consequences, and the second is the one a user lives with: the control is
**inert**, and from the first edit of a session the strip stays on screen for
the rest of it — *"Header changed · Undo"*, long after that stopped being what
the user last did.

**This is a gap, not a design decision.** MK-045 draws the `[✕]` on the undo
banner, and `app.rs:663` already records the intent exactly:

> dismissing the banner clears the transient notice text only. The undo_stack
> is NOT cleared — ⌘Z still works after the user dismisses the "Deleted rule"
> banner.

The implementation does the second half and not the first. Implement the
first, without breaking the second.

- A dismissed flag, **cleared on the next push to the undo stack**, so the next
  edit raises the banner again. Dismiss hides; it never discards.
- **⌘Z must keep working after a dismiss.** That is the half already built and
  the half the comment promises; a test must hold it.
- The ✕ is shared by all three banners (error, undo, notice) and the error
  banner has its own `DismissProblem`. **Walk all three, and the redo banner
  too.** Each must be dismissible by its own state, and dismissing one must not
  silence another that is still true. Where the three disagree about what
  dismissal means, say so in the review request rather than choosing silently.
- **Do not redesign the banner.** No auto-dismiss timer, no new control, no
  move to an overlay. MK-039 owns its appearance; this task makes an existing
  control do what it already claims.

## 4. Scope, and what not to touch

- `screens/routes/rule_editor.rs`, `shell/view.rs`, `app.rs`, the eight
  placeholder sites, `headless_matrix.rs`, `scripts/check-release-gates.sh`.
  Nothing else.
- **No pin change, no snora, no dependency work.** C7 is not open.
- **D-42 is not in this task** — the two Settings fields that cannot be typed
  into. It is S3 and sits after M6 with D-24, D-35, D-38 and D-39.
- **D-38 is not in this task** either.
- No i18n work unless D-41's fix needs a string, in which case every locale
  moves together (MK-036) and the wording is proposed, not decided alone.

## 5. The budget still binds

- `CARGO_BUILD_JOBS` stays at the gate's default; no sustained all-core run.
- Everything here is provable headless, in seconds. **No capture rig** — see
  the evidence plan for the reason, which is a decision, not an omission.
- This is not a documentation-only commit, so the full gate runs — once, with
  its real exit code read directly and not through a pipe.

## 6. Required evidence

`.git-exclude/release-evidence/<date>-task047-slots/`:

- the thirteenth typing case **failing on the tree before the fix** and passing
  after, both outputs kept;
- the new gate check **failing on the tree as it is today** (before the
  placeholders are changed) and passing after — a check that was never red
  proves nothing either;
- the dismissal tests, including ⌘Z still working after a dismiss and the next
  edit raising the banner again;
- the gate's real exit code.

## 7. Acceptance criteria

1. **D-40 closed:** every character typed into a field lands when the
   validation strip leaves, proved by a case that failed before the fix.
2. **With D-37 closed in task 046, *"typed input is never lost"* is now true
   of the application** — or you say precisely where it still is not.
3. **D-41 closed:** the ✕ removes the banner; ⌘Z still works afterwards; the
   next edit raises it again; all three banner kinds behave consistently.
4. No zero-size placeholder remains, and the gate fails if one returns.
5. Gate green; no pin or dependency change; D-38 and D-42 untouched.

## 8. Known risks

- **Fixing the strip by making it always visible** would trade a data-loss
  defect for permanent noise on a clean rule. The slot is held by something
  that lays out 0×0, not by an empty box with height.
- **A dismissed flag that is never cleared** would hide the banner for the rest
  of the session — the opposite defect, and harder to see. The test that the
  next edit raises it again is the guard.
- **Dismissal that discards.** Clearing the undo stack to make the banner go
  away would pass a careless test and take the user's way back. §3's second
  bullet is the guard.
- **Scope creep through the placeholder sweep.** Eight sites, mechanical. If
  one of them turns out to be a live defect, **stop and report it** rather than
  fixing a ninth thing inside this task.

## 9. Required review-request content

The evidence plan and its results; the failing-then-passing output for both the
thirteenth case and the new gate check; what the placeholder sweep changed and
what it deleted; your finding and recommendation on the derived typing matrix
(§2); how all three banners now treat dismissal and any disagreement between
them; gate status; review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*) you may push work you authored once it is reviewed and approved.
Check `git log origin/mockup-v0-01..HEAD` first and say what a push would
carry. Commit messages: digest plus optional body within 400 characters.
