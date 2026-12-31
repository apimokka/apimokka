# Task 124 — four items waiting for a carrier

**RFC:** MK-056. **Written:** 2027-01-01, architect. **Cycle:** C8, after 123.
Register: **D-111** (S3), **D-108** (S4), **D-109** (S4), **D-112** (nit, registered today).
You asked where these stand. The answer is that three of them said *"fold into whatever next touches
`<file>`"* and nothing was going to touch those files, and the fourth was never in the register at
all — **both of those are my bookkeeping, not your delivery.** So here is the carrier.

Source only. No capture run, no host-output change, nothing here needs the owner.

## 1. D-111 — the hint strings with a hole in them (do this one first; it is the only one a user sees)

`combo3-04-editor.png` showed *"… Equal, StartsWith, Contains,  ⟨wide gap⟩  EndsWith, WildCard,
NotEqual."* You found one; **there are four, in two locales**:

- `crates/i18n/src/en.rs:394` — the JSON dotted-path hint
- `crates/i18n/src/en.rs:397` — the one you saw
- `crates/i18n/src/en.rs:418` — the strategy hint
- `crates/i18n/src/ja.rs:378` — the Japanese JSON dotted-path hint

Same cause each time: a source line continued across a break without a `\`, so the indentation
became text. Fix all four. Your sentence *"the Japanese string is unaffected"* was true of `:397`'s
counterpart only.

**And add the check that does not exist:** no interface string in any locale table contains a run of
two or more spaces. A **test**, not a lint — this was found by accident, at 200%, because the gap
got big enough to notice, and the next one would need the same accident. If a deliberate run is ever
wanted, it names itself with an escape and the test says so.

**Say in the write-up how many strings the new test scans**, per locale. A test that walks an empty
table passes.

## 2. D-108 — the widget says four things and one of them is tested

`widgets::reserve_width` documents that `draw`, `update`, `operate` and `mouse_interaction` reach
only `shown`. **`operate` is genuinely pinned** — `Simulator::find` runs an `Operation`, so the
control census is covered, which is better than the report claimed. **`draw` is not**: I rewrote it
to paint the reserve over the shown caption and the whole suite stayed green (745 + 67 + 27 + 4).

Two pieces:

- a test-only child whose `draw` records being reached, so painting the reserve reddens a row;
- `overlay()` either delegates to `shown` or the doc says `shown` must not have one — today it is
  neither, and the function is `pub`, which is an invitation.

**The honest escape, and I mean it:** if `draw` cannot be driven at the headless level at a
proportionate cost, **do not build a rig for it** — narrow the doc comment to what is actually
pinned and say so. A claim no test keeps should not be written as though it were.

## 3. D-109 — the axis nothing checks

Inserting the paused note pushes the list **down**, and everything that claims the rest of the
screen stayed put measures **across**: the test's own name says
`…_moves_neither_the_filter_nor_the_buttons_nor_the_rows_across`, and task 121's pixel evidence was
the filter row's x extent and the button fill's x span. A filter bar that shifted up, or grew
taller, passes all of them. I checked y myself from the frames and it holds — but my scan is in a
review file, not in a test.

Add the `y` and `height` of the filter row and the buttons to what that test pins, across the Pause
press, in both locales. Then its name stops being a limitation.

While there: task 121's scan began near y = 300 and so missed the strip's own top border at **294**.
The box is 294 … 334, 41 px ≈ 34.9 logical, which is exactly the 42 px the first card moves. The
numbers reported were right; the strip was one line short of being bounded.

## 4. D-112 — one sentence

`headless_matrix.rs:611`, `let retired = ["8", "8", "0"].concat();`. The reason is good — a literal
`880` in this file would make the scan find itself — and nothing beside the line says so. One
sentence, naming the self-reference.

## Evidence plan

All four are unit level; none needs the real UI. The gate covers it, and the rig self-test is not
involved. State for each of D-108, D-109 and D-111 **which row goes red** if the fix is reverted, and
for D-108 say plainly if you took the escape and why.

## Not in this task

Any capture run. Combination 3 is captured and combinations 1, 2 and 4 are current; nothing in the
register wants a frame.
