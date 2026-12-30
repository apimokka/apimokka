# Task 114 — a fill that changes its mind

**RFC:** MK-023 for part 2's reading, MK-054 for part 1 (the gates), carried here with the rest of
the cycle. **Written:** 2026-12-30, architect. **Cycle:** C8, after 113.
Register: **D-102** (part 1) and **D-100** (part 2, which I have ruled on rather than asking you
to).

**Two small parts, deliberately.** Part 1 is one self-test row and an honest statement about what
the others cover. Part 2 is a ruling to carry out, a limitation to write where a reader meets it,
and a pin so the limitation cannot go stale silently — **no style change, and the picker's menu is
not restyled.** Compiled code changes in part 2 (a test), so the **full gate** is owed and **CI must
be a real six-leg green**.

---

## Part 1 — D-102: pin the death the brief named

`scripts/check-roadmap-tables.sh` dies on an empty file list, which is the task-105 rule the last
brief asked for by name, and your report states it as delivered. It **is** delivered — run with no
arguments from a directory that is not a git repository it exits 2 with the reason, which I
verified. It is not **pinned**: I deleted the line and `check-roadmap-tables-self-test.sh` stayed
entirely green, while the other two deaths are each pinned twice.

- Add the row. The path is reachable with no new machinery: run the checker **with no arguments**
  from a directory that is not a git repository (or an empty one), and assert **exit 2 and the
  reason**, the way the unreadable-file rows already do.
- **Then say what is left.** Your report also claims a missing `git` is a death. If a self-test can
  reach that (an emptied `PATH`, say) pin it; **if it cannot, write that in the script's header as
  an unpinned claim** rather than leaving the report as the only place it is asserted. A death
  nothing exercises is a death nothing keeps.
- While you are there, check the same question of the two pinned deaths that I did not: their
  rows assert the exit code **and** the message, which is right — confirm nothing else in that
  file asserts only a code.

This is the whole of part 1. Do not widen it.

---

## Part 2 — D-100: the ruling, and why there is no style fix

**My row's premise was wrong, and I am correcting it before you act on it.** I filed D-100 as *"a
filled row in an open list is the list's own selection idiom"*, at S4 with a ruling owed. It is
not the selection idiom. Read upstream:

- `pick_list.rs:466-471` — on open, `hovered_option` is seeded with **the index of the currently
  selected value**.
- `overlay/menu.rs:433-449` — every `CursorMoved` inside the list **reassigns** it to the row under
  the pointer.
- `overlay/menu.rs:533` — the fill is drawn for `hovered_option == Some(i)`.

So the `primary.strong` fill means **three things, one appearance, in every single use**:

1. *this is the current value*, on the frame the list opens — the pointer is still over the
   control, because the menu is drawn below it, so no motion inside has happened yet;
2. *this is what you would pick*, from the first pointer motion inside the list onward;
3. *this is the last row your pointer happened to cross* — `CursorMoved` only reassigns while
   `cursor.position_in(layout.bounds())` is `Some`, and there is **no `CursorLeft` arm**
   (`overlay/menu.rs:412-455`, whose `match` ends in `_ => {}`), so when the pointer leaves the
   list the fill **stays where it was**.

I checked (3) rather than leaving it as a question for you, and it is the one that does damage:
state 3 is pixel-identical to state 1. A user who sweeps the pointer down the Strategy list and
out of it is left looking at a list that says *"Weighted is the current strategy"* when the
strategy is `FirstMatch`. **That is the application making a false statement about its own
configuration**, not merely failing to show which option is active. The control behind the list
still carries the true value, and closing the list takes one click, so nothing is lost or
mis-saved — but a user is not obliged to look twice.

**It cannot be fixed through this API, and that is the finding.** `iced::overlay::menu::Style`
has **six** fields and exactly one highlighted pair (`selected_text_color`,
`selected_background`); there is no per-option styling and `hovered_option` is iced's own state,
unreachable from here. A `menu_style` can change what the one highlight *looks like*; it cannot
make the current value and the prospective choice two different things. So:

- **No restyle.** `primary` stays out of the picker's own **border** (D-90, done) and the menu's
  stock fill stays as it is. A second appearance that still cannot separate the two meanings would
  be motion without a fix, and I will not trade a known stock behaviour for an invented one that
  is no clearer.
- **Write the limitation where a reader meets it**, not only in the register: in
  `widgets::cycler_pick_list`'s doc comment, in a short paragraph — **all three** meanings of the
  fill, that states 1 and 3 look the same, that the current value is read from the control itself
  while the list is open, and that the menu is **mouse-only** (`overlay/menu.rs` handles mouse and
  touch and no key events, the same fact D-19's handle is about). Write it as what is true of
  **this iced**, with the file and line, so the next reader can check it rather than trust it.
- **Pin it so it cannot go stale.** The thing that would make those sentences false is upstream
  growing a way to mark the current option. Destructure `iced::overlay::menu::Style`
  exhaustively — all six fields, **no `..`** — so a seventh field stops the build and sends
  somebody back to this comment. Same device as the no-`_`-arm match in `cycler_pick_list_style`,
  and it is the only kind of test that can guard a sentence about an upstream limit.
- **The severity goes up, not down.** I filed D-100 at S4 with a ruling owed; state 3 makes it
  **S3** — a shipped surface that misreports the application's own configuration. The disposition
  is unchanged all the same, because it is **forced**: there is nothing to fix locally. S3 here
  means *held open as a limitation with no local fix*, not *work waiting to be scheduled*. Say so
  if you find a state where the control's own value is **not** readable while its menu is open;
  that would make it worse than a limitation and I would reopen it.
- **Carry the requirement, do not hack it.** *"A picker whose open list marks which option is
  current"* belongs in **MK-062/C7**, against snora 0.74's controls, not in a local workaround. One
  sentence in the register's C7 reasoning is enough; I will write it when I update the row.

---

## What I will check when it comes back

Part 1: that deleting the empty-list guard now turns the self-test red, and that the header's
claims and the self-test's rows say the same thing. Part 2: the destructuring really does fail the
build when a field is added (I will add one), the comment states what the fill means in both
phases, and nothing in `theme.rs` or `widgets` acquired a menu style. Plus the gate, a real six-leg
CI green, and the commit message through `scripts/check-commit-message.sh` before you commit.

**State 3 is persistent, and I checked that too rather than leaving it to you.** The menu's
`RedrawRequested` arm (`overlay/menu.rs:480-486`) only records `state.is_hovered` so it can
request a redraw when the pointer enters or leaves; it never touches `hovered_option`, and
`is_hovered` is **never read by `draw`** — its only four appearances in the file are its
declaration, its initialiser and those two lines. So the stale fill survives every redraw for as
long as the list stays open.

**What nobody has: a picture.** The picker's open menu appears in no frame we have ever captured —
the six defaults never open one, and `Status::Opened` was styled at task 112 without a run. So
everything in this part is read from source and pinned by a compile-time check, which is the
right level for it, but **do not write a sentence about how it looks.** If it ever needs grading
by eye it is a capture request, and that is the owner's to authorise.
