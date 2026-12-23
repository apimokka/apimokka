# Task 089 — an overlay belongs to its screen (D-75, D-85, D-84)

**RFC:** MK-039, with MK-023 (the region cursor owns Enter). **Written:**
2026-12-23, architect. **Cycle:** C8. **After task 088.**

**You found the cause, named the fix and did not make it. Now make it — but
not as the two-line version you named.** `GoDashboard` and `GoWizard` each
forgetting one flag is the symptom of something your own sweep found: *every*
overlay flag outlives the screen it belongs to, and only `workspace_menu_open`
is ever cleared, by one message. Two more clears would leave the third and
fourth waiting, and the fifth overlay anyone adds would inherit the defect by
default.

## The invariant

**An overlay belongs to the screen it was opened over.** When `view` leaves
`AppView::Workspace`, no workspace-scoped overlay is still open. One place, one
rule, and a test that reads the rule rather than the list.

## Do

1. **Establish reachability first**, because it decides what your tests may
   claim, not whether to fix. You marked it unverified: can a person have the
   drawer, Test Rule or the palette open *while* leaving the workspace? Answer
   each with yes-and-here-is-the-path or no-and-here-is-why. **A flag that is
   unreachable today is still cleared** — the invariant is cheap and the next
   overlay is not hypothetical — but its test must say "unreachable today,
   invariant anyway" instead of implying a user-facing fix.
2. **Clear them in one place**, where the view leaves `Workspace`. Not four
   clears at four call sites; if a fifth message can leave the workspace, it
   must get this for free.
3. **Write the invariant as a test over all overlays**, so a new overlay that
   does not honour it fails without anyone remembering to add a case. If the
   overlay set cannot be enumerated in a test, say so — that is a finding about
   the model, and it is worth more than this fix.
4. **Remove the two `#[ignore]`s.** Both tests must go green by the fix and not
   by an edit to the test.
5. **D-84, authorised with the rule already decided: activation ignores
   `repeat: true`; navigation keeps it.** Holding a key to press a button
   repeatedly is not an idiom — repeat is for text and for moving — so Enter
   and Space take the first event only, while arrows and Tab continue to
   repeat. This is the one change to `global_key_message`'s Enter arm I am
   authorising, and only for this rule. Keep your 200-repeat test green; add
   one that a held Return raises the confirm dialog **once**.

## Do not

- Do not touch `topmost_overlay`'s ranking or the palette's Enter special case.
  Their reasoning is in MK-023's and task 034's comments, and nothing you found
  implicates them: three of your four dismissals were clean.
- Do not change the rig's Escape workaround in this task. It has been covering
  a stale flag; it comes out when the fix is reviewed, not alongside it.

## Evidence I will check

- **Three reachability answers**, each with its path or its reason.
- The invariant test, and what it does when an overlay is added without
  honouring it — show me that, by adding one in a mutation.
- The two `#[ignore]`s gone, green by the fix.
- A held Return raising the dialog once, measured the way you measured the
  blink: live, with a real hold, not a loop of synthetic messages.

## One note on your own mutation, because it is the lesson of the week again

M2 survived first time because the test asserted "the theme changed" and the
theme **cycles through four states** — so two steps also changed it. The
assertion was true of the wrong thing. That is the same shape as the six I
listed in task 087's preamble, in its smallest form: **an assertion that a
wrong implementation can also satisfy is not a test.** You caught it yourself
and tightened it to exactly one step. Worth saying out loud because it is the
cheapest version of the mistake and therefore the easiest to repeat.
