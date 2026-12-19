# Task 063 — the wizard stops asking about trace (D-60)

**RFC:** MK-039. **Written:** 2026-12-19, architect. **Cycle:** C8, third task.
**Decides the hand-up in your 062 report.** You were right that the section is
now one un-settable checkbox, and right not to touch it.

## The decision, and why it is not "wire it"

Unlike queue size, this value **is** consumed: `RootSettings.trace_enabled`
seeds `PrototypeState.trace.enabled` (`workspace_session.rs:1238`), and
Settings' own trace checkbox toggles it live. Wiring the wizard's copy is
therefore possible, and I am still removing it.

**The reason is the flow.** Everything the wizard collects is available in
Settings a moment later, where that checkbox already works. First boot is the
one session goal we will ever have exactly two observations of, and a
collapsible section called *Trace* holding a single checkbox is clutter at the
worst possible moment. The cure for a wizard that asks for something it drops is
to stop asking, not to wire more.

## Do

1. **Remove the Trace section** from `screens/wizard.rs` — the `checkbox(true)`,
   the section wrapper, and its two strings (`WizardSectionTrace`,
   `WizardSectionTraceHint`, plus `WizardTraceEnable`), deleting all three keys
   from `keys.rs`, `en.rs`, `ja.rs` if nothing else reads them. **Check before
   deleting**, as you did for the fifth key in 062.
2. **`WizardField::TraceEnable`** goes with it: the variant, its id, its order
   push, its Enter arm.
3. **`section_open: [bool; 3]` becomes `[bool; 2]`.** Every index that refers to
   section 2 goes; make sure the Server section stays index 0 so task 061's
   refusal path (`section_open[0] = true`) is untouched.
4. **Censuses by the same hand:** `control_census` for `wizard.rs`, and the
   region-cursor order assertions for the wizard's walk.

## Do not

- Do not touch **Settings'** trace checkbox. It is live, its effect is
  observable, and it is the place this question belongs.
- Do not remove `RootSettings.trace_enabled` or the prototype seeding. A created
  workspace still has trace state; it simply takes the seed's value rather than
  an answer typed before the workspace existed.

## Evidence I will check

1. Gate exit 0; CI green on six legs.
2. The wizard's region walk, asserted end to end with the section gone — no gap,
   and Cancel/Create still the last stops.
3. A live-harness assertion that the wizard draws no Trace section in either
   locale and in both modes.
4. **Captures:** the default `--theme light` 1280×720 six frames must still
   reproduce `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`.
   The wizard has no frame in the rig, so the live-harness test is its evidence
   — say so in the report rather than implying a capture covers it.
