# Task 091 — a control you cannot see (D-87)

**RFC:** MK-023, with MK-027. **Written:** 2026-12-26, architect. **Cycle:** C8,
**after task 090**, and **before the snora 0.76 bump** — the answer decides
whether that bump is a fix for us or only an upgrade.

**This is an investigation with a design question inside it. Do not build the
obvious fix.** See "the fix I do not want by default" below.

## Where it comes from

snora's 0.76.0 letter reports a fault they have just repaired in **their**
widgets: a dialog taller than its window had buttons that were **not drawn and
still Tab-reachable and Enter-pressable**, and a narrow row did the same. They
ask every team to check *"a row of your own that holds more controls than fit —
snora cannot wrap it for you."* **We instantiate none of their widgets, so their
fix does not reach us, and neither did their audit.**

**One thing I have already checked, so start past it:** `Region::order_for`
takes `&App` and nothing else — **no bounds, no window size, no layout**
(`regions.rs:1177`). The keyboard order is computed from the model alone. So
*if* a control is ever invisible while its region is in the order, the mechanism
for the fault is already present and nothing in the tree would notice. Task 084
proved **no cell is over-full at the floor** on all six CI legs, which is a
layout claim about one row; it says nothing about reachability, and nothing
about the dialogs.

## Do

1. **Find whether a reachable state hides a control whose region is still in the
   order.** Start with **the four dialogs at 1040×700** — snora's own case, and
   ours is a confirm dialog that guards discarding unsaved edits. Then the rows:
   the top bar above the floor with the widest platform metrics (D-76 says our
   numbers are Linux's), and any other row of controls that can grow.
2. **Distinguish three things**, because they need different answers: a control
   **clipped** by its parent; a control **drawn outside** the window; and a
   control that is merely **squeezed** but visible. Only the first two are the
   defect.
3. **If you find one, prove it end to end** — Tab to it, press Return, and show
   the action happened while nothing was on screen to press. That is the
   difference between "the order lists it" and "a person can confirm what they
   cannot see".
4. **If you find none, the deliverable is the test that keeps it that way**, and
   D-87 regrades to S4. Say plainly which states you searched and which you
   could not reach.

## The fix I do not want by default

**Do not make `Region::order_for` consult measured bounds.** It would couple the
region model to layout, which MK-023 deliberately kept apart, and it would make
the keyboard order depend on a measurement that D-76 says differs per platform —
so the Tab order would differ per platform too. **That is a worse defect than
the one it fixes.**

**The answer I expect to prefer is the one task 084 already used: make overflow
impossible, and assert it** — guarantee the layout fits, as the window floor now
guarantees the bar fits, and keep the order a pure function of the model. If
your findings make that untenable for the dialogs, **bring it back rather than
deciding it**: that is a design change to MK-023 and it is mine.

## Evidence I will check

- Which states you searched, and the ones you could not reach.
- For any defect found: the end-to-end proof from item 3, with a frame.
- For none found: the test, and what it would catch.
- One sentence on whether the snora 0.76 bump would have fixed anything for us,
  since that is the question this task exists to answer.

## A note on timing

Task 090 is first because this one may need frames, and until the rig waits for
a state rather than a duration we cannot fully trust the ones it takes. If an
item here needs only headless work, do it while 090 is in review rather than
waiting.
