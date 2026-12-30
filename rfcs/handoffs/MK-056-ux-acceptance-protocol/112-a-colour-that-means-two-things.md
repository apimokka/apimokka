# Task 112 — a colour that means two things

**RFC:** MK-028 (the colour rules), carried here because MK-056's handoffs are where this
cycle's work lives. **Written:** 2026-12-30, architect. **Cycle:** C8, after 111.
Register: **D-90** and **D-98**, both *a colour that means two things*, both unscheduled until
the owner asked for them.

**This one carries compiled code.** Full gate owed (`scripts/check-release-gates.sh`), and
**its CI must be a real six-leg green** — the supersession argument I have used for the last
seven docs pushes does not apply to a tree that changes `crates/`. If a macOS leg starves,
re-run it rather than reasoning about it.

**No GUI run.** Neither part moves a baseline: the Dashboard is not among the six, and hover is
kept out of every frame by the shield. The evidence is the theme's own tests and the headless
pin.

---

## Part 1 — D-90: one constructor, and no `primary` on a `pick_list`

Settings' Language `pick_list` takes iced's stock style, whose `Hovered` border is
`primary.strong`, so a mouse resting on it paints the region cursor's colour on a control the
region cursor is not on — measured in the task 092 frames as 312 pixels going `(206,206,206)` →
`(4,0,180)`.

**Two things I checked before writing this, because both the register and the code are wrong
about the count:**

- There are **five** `pick_list` call sites, not four: `screens/settings.rs:167`,
  `screens/routes/rule_set_config.rs:113` (Strategy), and `screens/routes/rule_editor.rs:557,
  690, 802`. **None has `.style(…)`.** D-90's row says "all four", which is mine to correct and
  I have.
- `theme.rs:777` says *"the only four `pick_list`s this app has (`Region::is_value_cycler`)"* —
  and `is_value_cycler` itself lists **five** arms, `RuleSetConfig(Strategy)` included. The
  comment is stale against the very function it cites. Fix the comment while you are there.
- Two of the five (`690`, `802`) are per-row builders, so the number of hoverable `pick_list`
  instances on screen is not four or five but **one per header rule and one per body rule**.

**The fix is a constructor, not five `.style(…)` calls.** All five sites already repeat
`.handle(theme::cycler_handle())`; fold that and the new style into one helper in `widgets`, and
have all five use it. Then a sixth `pick_list` without the style becomes a deliberate act rather
than an oversight — which is the actual failure here, twice over (five sites, zero styles).

**The style rule, which is mine and not yours to re-open:**

- A `pick_list`'s own border takes **no shade of `primary` in any status**. `primary` is the
  region cursor's, and on a `pick_list` the region cursor is drawn the way the buttons draw it.
- **Enumerate every `Status` variant explicitly.** No `_ =>` arm: a status added by a future iced
  must break the build rather than fall through to the stock style, which is exactly how this
  defect arrived.
- Hover still has to be visible to a mouse user. Carry it with **width at the resting colour** —
  D-36's device for the text input, and the rule the theme's own test already accepts
  (`colour >= 3:1` **or** `width >= +1px`). If you can make a case for something else, make it in
  the request; what you may not do is introduce a colour that is not already measured for this
  pairing.

**Tests** (in `theme/tests.rs`, beside the existing ones): for every preset and every status, the
border is no shade of `primary`; hover is distinguishable from resting by the existing
`by_colour || by_width` rule, using the existing `ratio` helper; and the roles you do not touch
still equal `pick_list::default`, the same assertion `text_input_style_starts_from_iced_default`
makes.

**A structural pin is worth more than a style test here**, because a style test cannot see a call
site that never calls the style. Consider asserting, from a test, that no file under
`screens/` contains `pick_list(` — the constructor being the only place it appears. Your call on
whether that is a test or a lint; say which you chose.

**The open question this part has to close** (D-90's row has carried it since task 099): **whether
the command palette's rows paint any hover at all is unknown** — a shield A/B on that state showed
no change and nobody established why. `screens/command_palette.rs` is where to read. Answer it in
the request; it is a read, not a run.

---

## Part 2 — D-98: establish that the two can disagree, *then* fix it

D-98 says the Dashboard's search stop draws no cursor of its own, so the frame is identical
whether `focused_region` is `Some(DashboardSearch)`, `None`, or a region outside the Dashboard.
That is pinned by `the_search_frame_cannot_tell_the_region_cursor_from_none` (task 102), whose own
message says it must be **inverted, not deleted**, when the defect is fixed.

**Before any of that: the row states the fix as settled, and that was me assuming something I did
not check.** The whole defect rests on native widget focus and `focused_region` being able to
*disagree* in the product. They are kept in step on region transitions —
`focus_release_decision(prev, next)` focuses on entering a text-field region and unfocuses on
leaving one (`app/region_cursor.rs:966-1004` tests it both ways). So **the first deliverable is an
answer, not a patch**:

> Can the product reach a state where `focused_region == Some(DashboardSearch)` and the field does
> **not** have native focus, or where it has native focus and the region cursor is elsewhere?

My candidate, to confirm or refute rather than to accept: **a click on empty Dashboard space.**
iced releases a `text_input`'s focus when a press lands outside it, and a click on nothing
produces no `RegionClicked`, so `focused_region` would stay `DashboardSearch` with the ring gone —
the cursor is on the search stop and nothing on screen says so. Check it at
`iced_widget::text_input`'s own source, the way D-18 was checked, and name the message (or the
absence of one).

**If they can disagree — the fix, and why it cannot be a colour.** The focused `text_input`'s ring
is **already `primary.strong`** (`theme.rs:826`), so hue cannot carry "the region cursor is here"
on top of "this widget has focus": both would be `primary`. Carry it with **width** — resting 1 px,
focused 2 px (D-36), region cursor **3 px** — keeping the stock colour, with **no wrapper, no
padding and no layout change**, so nothing moves. Measure it against the project's own rule
(`by_colour || by_width`) in all four presets and state the numbers.

Note for the record, and **do not fix it here**: `theme.rs:852-856` justifies spending
`primary.strong` on a focus ring with *"Text inputs take no region cursor"*. That premise is false
for every text input that is a region — the Dashboard search, Settings' fields, the editor's
fields, Trace's filter. Correct the sentence; the general case is a separate row I will write
from your answer.

**If they cannot disagree**, then D-98 is not a product defect: say so with the reason, change no
pixels, and turn the pin into a property test that asserts the equivalence it depends on. I would
rather close a row as "not a defect, and here is why" than ship a fix for a state nobody can
reach.

**A hard constraint either way:** `theme::text_input_style` has **25 call sites and a dozen tests**
on its current `(&Theme, Status)` signature. **Do not change it.** A sibling function, or a closure
at the Dashboard call site, and nothing else moves.

---

## Not in this task

- The general "a focused text input cannot say whether the region cursor is on it" case (Part 2's
  note) — I will register it from your answer.
- D-91, D-96, D-99: closed. D-82: instrumented, and its carried run is the owner's.
- Any new colour token, any contrast re-measurement of tokens already measured, any baseline.

## Report

The real `git diff --stat`, the gate's exit code, the six-leg CI result, and — in your own words —
**whether Part 2 turned out to be a defect or not, and what convinced you.**

## Decision

None needed from the owner; they have already asked for this work. If Part 2's answer is "they
cannot disagree", stop at the answer and send it: that is a result, not a failure to deliver.
