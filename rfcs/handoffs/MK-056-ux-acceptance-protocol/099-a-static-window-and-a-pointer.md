# Task 099 — a static window, and the pointer in the way (D-91, D-90)

**RFC:** MK-056. **Written:** 2026-12-28, architect. **Cycle:** C8, after 097.
Review: `.git-exclude/reviewed/2026-12-28-task098-review.md` §7.

**The owner has instructed that the GUI window stay static.** That settles a
question I had left open, and it promotes task 092's opt-in tiled path to the
required one. One thing stands in the way, and it is not the tiling.

## The problem, stated exactly

Tiled, the host puts the window where the owner's pointer may be resting. At
task 092, `02-settings` came back `0343b72d` against baseline `bc761195` in
**both** tiled runs, and the whole difference is **312 pixels: the Language
`pick_list`'s border going grey to `primary`** — iced's stock hover style
(D-90). So **the frames have an input we neither control nor record**, and the
floating baselines were correct by luck: the pointer happened to rest outside.

**Until this is solved we can have a static window or evidence comparable with
the baselines, not both.** That is the whole task.

## Leads, in the order I would try them

1. **Stop the pointer reaching the application at all.** The nested compositor
   is ours. Can it be started so that it delivers no pointer events to its
   clients — a config, a flag, a seat without a pointer? If the application
   never sees an enter or a motion, nothing hovers, **and the frame stops
   depending on where the owner's mouse is in every mode, tiled or floating.**
   This is the one I would most like to be true: it fixes the cause rather
   than the symptom, and it needs nothing from the owner.
2. **`warp-mouse-to-focus`.** I have asked the owner whether their niri config
   has it. If it does, the pointer's position is a deterministic function of
   the window's geometry and therefore controllable. **Do not read their
   config**; wait for the answer or work on lead 1.
3. **Only if both fail:** say so and stop. Do not re-baseline, and do not
   "accept" a tiled `02-settings`. An unexplained frame cannot be a reference,
   and a frame explained by *where somebody's mouse was* is worse.

## Do

1. One of the leads, or a reasoned report that neither works.
2. **If a lead works: the six defaults, tiled, byte-identical to the existing
   baselines.** That is the acceptance test, and it is also the proof the
   pointer is no longer an input. Nothing re-baselined.
3. **Then the frames owed from task 098**: 24 and 25, and tiled re-takes of 22
   and 23. The rig's step past frame 23 has never executed — expect it to be
   wrong the first time.
4. Report whether D-90 still needs its own fix once the rig is settled. **It
   does for the product** — hover painting `primary` is the region cursor's
   colour on a control the cursor is not on, in all four `pick_list`s — but
   that is a user-facing fix for MK-028, not a rig fix, and I will schedule it
   separately. **Do not change the product's hover style in this task.**

## Do not

- Do not re-baseline. If a frame moves, stop and show me the frame.
- Do not make hiding the default (D-88), and do not lengthen a wait (D-96).
- Do not read the owner's configuration files. Ask me and I will ask them.

## Note

If task 097 has not landed, expect runs to die the way task 096's did and the
tiled run in 098 did (*"Tab 8 of 13"*, frame unchanged for 15 s). **That is
D-96, not this task.** Say so and stop rather than retrying into it.
