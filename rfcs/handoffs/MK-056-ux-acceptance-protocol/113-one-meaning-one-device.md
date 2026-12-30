# Task 113 — one meaning, one device

**RFC:** MK-023 (the region cursor is the keyboard model's, not the colour system's), carried
here because MK-056's handoffs are where this cycle's work lives. **Written:** 2026-12-30,
architect. **Cycle:** C8, after 112.
Register: **D-101** (part 1, the free half) and the register's own integrity (part 2).
Authorised by the owner, 2026-12-30, after they asked task 112's device to be reviewed against
the project's philosophy — *"finally clean, safe and secure, and robust and sophisticated
design"*, and *"APIs and UI/UX for users not to be confused by or misunderstand"*.

**This one carries compiled code.** Full gate owed (`scripts/check-release-gates.sh`), and **its
CI must be a real six-leg green** — a tree that changes `crates/` gets no supersession argument.
If a macOS leg starves, re-run it rather than reasoning about it.

**No GUI run, and no baseline moves.** Checked, not assumed: the six default frames are the mode
picker, Routes, Settings, the editor, the Test Rule dialog and the save-diff drawer
(`scripts/ux/run-configuration.sh:79-88`) — **no Dashboard frame is among them**. That is the
whole reason this half is free, and it is the fact my last brief got wrong.

---

## What task 112 got right, and what I got wrong

Task 112's answer stands: native focus and `focused_region` **can** disagree, in both
directions, and you proved it on the real widget tree with a control. Everything built on that
answer stays — the pointer harness, the inverted pin, the two new state tests, all of D-90.

**The device is wrong, and the constraint that chose it was mine.** I wrote *"no wrapper, no
padding, no layout change, so no baseline moves"* into D-98's row and carried it into your
brief. The row's own parenthetical already said the Dashboard is not among the six and I did not
act on it. A wrapper was available the whole time; you built exactly what I asked for.

Two things make the border the wrong carrier, and both come from the owner's rules rather than
from taste:

- **One meaning must have one device.** `theme::cursor_style` — a detached 2 px `primary.base`
  ring at a `space::S1` gap — is the region cursor at **32 call sites in 19 files**, including
  the Dashboard's own Create button, workspace rows and pin toggles. A user who learns the ring
  on three Dashboard stops cannot read a fourth stop that says the same thing with one extra
  pixel of its own border. That is *users confused by or misunderstanding*, exactly.
- **A state indicator must be readable from a single frame.** A ring reads absolutely: a control
  either has one or it does not. A border width reads only against the other state, and the user
  never has the other state in front of them — there is one search field, not two side by side.
  This is stricter than MK-028's *colour ≥ 3:1 **or** width ≥ +1 px*, which is what let the +1 px
  case through, and it is now the rule in D-101's row. Focus survives it for a reason worth
  keeping in mind while you work: a focused field also shows a **caret**, which is absolute, so
  hue was never focus's only carrier. The region cursor on a text field had no second cue at all.

---

## Part 1 — the Dashboard search takes the ring

Same shape as the Create button eight lines above it, and as `cursor_wrap` in `settings.rs:19`
and `rule_editor.rs:25`: **the padding is unconditional and only the style switches**, so nothing
moves between states.

- Wrap the field: `container(<the mouse_area>).padding(space::S1).style(if has_cursor {
  theme::cursor_style } else { |_: &iced::Theme| container::Style::default() })`, with
  `has_cursor = app.focused_region == Some(Region::DashboardSearch)`.
- **The wrapper needs `.width(Length::Fill)`.** The field is `width(Length::Fill)` inside a
  column; a container that defaults to shrink would silently stop the search field filling the
  page. This is the one thing here that can go wrong invisibly — pin the field's width, not only
  its bounds-equality.
- **`mouse_area` stays innermost** (`container(mouse_area(text_input(…)))`, not the reverse).
  This task changes what is drawn, not what is clickable: the 4 px gap must not become part of
  the region's hit area. `a_click_on_the_field_itself_keeps_the_two_together` must stay green
  untouched. Whether a near-miss click *should* focus the field is a separate question and not
  yours to answer here; say so if you think it is worth a row.
- **Retire `theme::text_input_cursor_style` and `TEXT_INPUT_CURSOR_WIDTH`**, and with them the
  three theme tests that exist only for them (`without_the_cursor_…`,
  `the_cursor_changes_the_border_width_and_nothing_else`,
  `the_region_cursor_on_a_text_input_is_distinguishable_in_all_presets`) and
  `text_input_statuses()` if nothing else uses it. **Deleting a test is normally the wrong move
  and here it is the right one**, because the thing they pin is gone, not because they are
  inconvenient — say in the report which tests went and why, and do not quietly widen that to
  anything else.
- **The three headless tests from task 112 must stay green with no edit to their assertions**:
  `the_search_frame_tells_the_region_cursor_from_none`,
  `the_cursor_is_visible_on_the_search_field_even_when_native_focus_has_gone`, and
  `nothing_moves_when_the_cursor_arrives_on_the_search_field`. They were written about pixels
  differing and bounds holding still, not about which pixels, so they should survive a change of
  device untouched. **If one of them needs editing to pass, that is a finding about the test and
  I want it reported, not an edit made quietly.**
- **Something must fail if a future change gives a text input its own cursor border again.** My
  candidate: `theme.rs` exposes exactly **one** `pub fn` returning a `text_input::Style`, pinned
  by a source scan the way D-90's constructor is pinned. Take it or propose better — what I am
  asking for is that the second device cannot come back by oversight, which is the same shape as
  D-90's five-sites-zero-styles.

**Two comments to correct, and one of them has now been wrong twice.** `dashboard.rs`'s §3.1
comment has been rewritten at task 112 and is wrong again the moment this lands; `theme.rs`'s
`Status::Focused` arm now names `text_input_cursor_style` as the exception. Write both as the
**rule** — the region cursor is the ring, a widget's own border never carries it — so the next
person does not have to rewrite them a third time. A comment that states a local fact goes stale;
one that states the rule does not.

**Out of scope, deliberately, and here is the reason.** `cursor_wrap` is the same body copied
into `settings.rs`, `rule_editor.rs` and (inline) `dashboard.rs`, and the `else` arm is spelled
out at all 32 sites — the same repetition D-90 was about. Do **not** fold it into one helper
here. The 24-field conversion (below) touches most of those screens anyway, and folding it then
costs one review instead of two. Note it in your report if you find a reason I am wrong.

**What this does not touch: 24 text-field regions in six screens** (`rule_editor.rs` 11,
`wizard.rs` 4, `settings.rs` 3, `test_rule.rs` 3, `fallback_editor.rs` 2, `dotted_path.rs` 1) —
`text_input_style`'s 25 call sites exactly, counting the search field. `02-settings`,
`04-editor` and `05-testrule` all contain them, so converting those screens **moves three of the
six baselines** and needs a capture run and a re-grade. **The owner deferred that half to M6's
capture pass on 2026-12-30**, which has to re-grade those frames anyway. Leave them alone; the
register carries the inconsistency knowingly.

---

## Part 2 — a gate for the register's own table

Yesterday I broke a ROADMAP row with a `|` inside a cell, fixed that row, and did not check the
rest of the file. Checking it today found **four broken rows, two of them losing text the
renderer silently drops**, and then I walked into the same trap once more while writing the
closure — caught by the audit I had just run. A habit that fails twice in two days is a gate.

- **`scripts/check-roadmap-tables.sh`**: every table row's cell count equals its own table
  header's, over **every tracked `.md`** (`git ls-files '*.md'`), not only `ROADMAP.md`. I
  audited the whole repo today: **zero broken rows**, so it passes on arrival and inherits no
  debt. It must **strip `\|` before counting** — GFM honours the escape inside a code span, and a
  counter that does not will report a false break on `` `Region::TestRule(Close\|Run)` `` and on
  D-90's `` `Hovered \| Opened { .. }` ``, both of which are in the file now.
- **A check that cannot see its subject must not report `ok`** (task 105's rule). If the file
  list is empty, or a file cannot be read, it must die saying so — never pass by vacuity.
- **`scripts/check-roadmap-tables-self-test.sh`** beside it, as `check-rfcs` and
  `check-source-size` both have, pinning that it **can** fail: a row with an extra cell, a row
  with too few, a row whose only extra `|` is inside a code span (must **pass**), and a clean
  file. Wire both into `scripts/check-release-gates.sh` next to the other `check-*` pairs
  (lines 143-148).
- Report what the escape rule costs you: if you find a markdown construct where stripping `\|`
  is wrong, I would rather hear it than have the gate quietly disagree with GitHub.

---

## What I will check when it comes back

The six frames are not involved, so this is read-and-run: the gate at `exit=0`, a real six-leg
CI green, the three task-112 headless tests green **with their assertions unedited**, the search
field still filling the page, the deleted tests accounted for one by one, and the two comments
stating the rule rather than the week's local fact. I will re-run one mutation of my own on the
wrapper and one on the table checker, as usual.

And the commit message through `scripts/check-commit-message.sh` **before** you commit: task
112's was 424 characters and I amended it to push it. That script exists for exactly this.
