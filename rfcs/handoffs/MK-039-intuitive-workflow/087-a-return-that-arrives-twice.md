# Task 087 — a Return that arrives twice (D-75)

**RFC:** MK-039, with MK-023 (the region cursor owns Enter). **Written:**
2026-12-23, architect. **Cycle:** C8, first of the behaviour rows.

**This is an investigation. Do not fix anything until item 1 is answered**, and
if the answer makes the fix obvious, say so and stop anyway — I would rather
decide the fix from what you found than read it in a diff.

## The preamble I promised, because it has now happened six times

Task 067's application id, 080's pin fill, 081's M5, 084's `view_with_budget`,
077's P12, 086's layer 2. **Every one was the same shape: the function was
right, and nothing exercised the caller.** Each time the test held what the
caller should have produced, so the caller could be deleted or made wrong
without a red light.

For this task that shape has a specific form: **a test that sends
`Message::EnterPressed` is not a test that presses Return.** The dev team
already checked headlessly that `ConfirmProceed` does not open the workspace
menu, and that check is sound — which is exactly why the defect is somewhere
between the key and the message, where no test currently looks.

## What is known

Pressing Proceed **with Return** on the confirm dialog leaves the workspace menu
**already open** on the new workspace. Found at task 083 while building the
long-name rig path; worked around (take the menu frame first, then Escape) and
correctly not chased. The relevant path:

- `app.rs:5145` — `Key::Named(Named::Enter)` → `Message::EnterPressed`.
- `app.rs:1006` — `EnterPressed` activates the region cursor's current stop,
  with a documented special case for the palette.
- `regions.rs:1873` — `(Region::ConfirmDialog, Cursor::Index(1))` →
  `Message::ConfirmProceed`.

## Do

1. **Count, before you theorise.** Instrument the application so one physical
   Return is attributable, and answer the single question that splits the
   defect in two:
   - **one press produces two `EnterPressed` messages** → it is the input
     layer, and the region system is innocent; or
   - **one `EnterPressed` produces two effects** → the dialog's dismissal and
     the next screen's activation are both reading the same message.

   These need different fixes, and no amount of reading the reducer tells you
   which one it is.

2. **Settle whether a person meets it, and do not answer this from the rig.**
   The row says "say whether a *user* meets it or only the rig's synthetic
   key", and I now think the honest hypothesis is that a person does: **key
   repeat**. A Return held a fraction of a second too long repeats, and if the
   dialog closes between the first and the second, the second lands on whatever
   the new screen put under the cursor. `wtype` would then be reproducing a
   human behaviour, not inventing one. **Test a held Return explicitly**, not
   only a tapped one. If it reproduces on a hold, the defect is a user's and
   S2 stands; if it reproduces only on a synthetic key no hold can imitate,
   say that and the grade comes down.

3. **Check the generalisation before you report.** The confirm dialog is one
   dismissal among several. Does the same double-arrival happen on **Test
   Rule's** default action, on the palette's Return, and on Escape-then-Return?
   One of these is a defect; three of these is a design fault in how overlays
   hand the keyboard back, and I need to know which I am looking at **before**
   I decide the fix.

4. **Write the test that would have caught it** — one that presses, rather than
   one that sends a message. If our harness cannot press a key at all, that is
   itself the finding, and it is a bigger one than D-75.

## Do not

- Do not change the region tables, `topmost_overlay`'s ranking, or the Enter
  special case for the palette. Those are MK-023's and task 034's, with their
  reasoning in comments; if the fix touches them, that is a conversation first.
- Do not work around it in the rig. The rig's Escape is already a workaround
  and it stays until the real cause is known.

## Evidence I will check

- **The count**, from item 1, as a number and how you got it.
- **The held-key result**, stated as a yes or a no about a person.
- The generalisation sweep: four dismissals, four answers.
- Whatever you can say about why the headless check passed while the real
  application does not — that gap is the reusable lesson, more than the fix.
