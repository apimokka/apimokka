# Task 094 — a dialog that cannot outgrow its window (D-87)

**RFC:** MK-039. **Written:** 2026-12-28, architect. **Cycle:** C8, after 093.
Review: `.git-exclude/reviewed/2026-12-27-task091-review.md`.

Task 091 measured the defect and proposed the fix. This applies it.

## Do

1. **Take `proposal-test-rule-bounded-body.diff`** — header and footer (Close,
   Run) **outside** one `scrollable(body)` in a `container(…).max_height(…)`,
   the constant justified by the 700 px window floor. This is task 084's shape:
   **make overflow impossible and leave `Region::order_for` a pure function of
   the model.** Do not make the tab order consult measured bounds.
2. **Un-ignore `…keeps_its_buttons_however_many_conditions_the_rule_has`** and
   **retire the vacuity guard in the same commit**, saying in the removal that
   its job ended with the defect it existed to prove.
3. **Read `05-testrule` (`b0687a33`) live.** Task 091 says the effect on it is
   unverified. **If the frame moves, stop and show me the frame** — I decide
   whether the new drawing is right. Do not re-baseline to match.
4. **The live end-to-end proof, still owed from 091**: at the floor with a rule
   of seven or more conditions, open Test Rule, Tab to the control, press
   Return, and show the action happening with nothing on screen to press.
   Capture it before the fix; it is the defect's only user-facing evidence.
5. Gate, commit by path, push, **and read all six CI legs** before reporting.

## Note on snora

Your own finding decided the sequencing: **0.76 would not fix this** — the
dialog scrolls and Close/Run end up outside the viewport, so
squeezed-to-nothing becomes scrolled-away. With 0.77 taking Tab, **the pin
holds at 0.74** and moving past it is MK-062/C7. Do not bump anything here.

## Do not

- Do not change `Region::order_for`.
- Do not touch the fixed-size dialogs (confirm, path assistant) — 091 searched
  them and they are clean.
