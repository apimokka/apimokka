# Task 103 — one keystroke arriving as several (D-96)

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 102.
Review: `.git-exclude/reviewed/2026-12-29-task102-review.md` — **read §4 first.**

**D-96 is solved.** Not by task 102, and not by anything I asked for: by the timing
column of the log you shipped with task 097. Your task 102 work is accepted as
delivered and is green for a good reason. This task acts on the finding.

**Part 1 is headless. Part 2 is a rig change whose proof rides on the six frames
already owed (D-95), not on a new run. Nothing here asks the owner's machine for
anything it was not already going to be asked for.**

## What was found

Every one of the five probe anomalies moves the region cursor by **−1 mod 4**. I read
that as *one step backwards* and went hunting a phantom Shift+Tab. **−1 ≡ +3 (mod 4)**,
and the clock picks the second reading:

- The run holds exactly **five** Tabs for 600 ms or more — 653, 997, 998, 999, 1000 ms —
  and has exactly **five** anomalies. They are the same five keystrokes. Every clean Tab
  holds under 600 ms; the two longest clean ones are **558** and **583 ms**.
- The log says the threshold: **`wl_keyboard#19.repeat_info(25, 600)`**.
- **winit synthesises key repeat client-side** on a calloop timer
  (`winit-0.30.13/src/platform_impl/linux/wayland/seat/keyboard/mod.rs:144-200`:
  `key_input(…, ElementState::Pressed, true)`), so **the repeats never touch the wire** —
  your "one press and one release per Tab" was correct and could not have seen this.
- `iced_winit/conversion.rs:270,301` carries the `repeat` flag, and
  `global_key_message_on` (`app.rs:5340-5349`) passes a repeated Tab straight to
  `TabPressed`. `Enter` filters `repeat` (`app.rs:5335`, task 089/D-84); Tab deliberately
  does not.
- Arithmetic: repeats = `floor((H−600)/40) + 1`. **653 ms → 2 repeats → 3 moves → +3.**
  **~997 ms → 10 → 11 moves → +3.** The fit needs a count ≡ 2 (mod 4); 2 and 10 are, 3
  and 11 are not.

The None-cursor branch, a stale capture, `RegionClicked` and a phantom modifier are all
excluded in §4 from evidence already on disk. And `lib.sh:932` — the settle wait's own
failure text — has said *"Something keeps redrawing, or a key is repeating"* since task
090. It was right.

## Part 1 — make the harness able to model the keystroke the application received

In `headless_tab_cycle.rs`. No new infrastructure; `Runtime::tap` already has the shape.

1. **`repeat` as a variable.** Let a tap send `n` presses, the first with `repeat: false`
   and the rest `repeat: true`, then one release. Pin the two recorded cases as
   characterisation tests: **3 moves from the Search stop lands on Create**, and **3 moves
   from the Pins stop lands on Workspaces** — the two destinations that started this.
   Name them for what they are: the signature of a repeated keystroke, not a defect in
   `update`.
2. **The arithmetic, as a test.** A pure helper — given a hold in ms and
   `repeat_info(rate, delay)`, how many `KeyPressed` the application sees — with the five
   recorded holds and the two longest clean ones as its table, asserting which cross the
   threshold. It is three lines of arithmetic and it is the thing the rig will gate on in
   Part 2, so it belongs in the suite rather than in a review.
3. **`modifiers` as a variable too**, since you are in `tap` anyway: a Shift+Tab from each
   stop lands one step back. That is correct behaviour and worth pinning, and it closes the
   reading I got wrong so nobody re-opens it.

Mutations as usual. For (1) the obvious one is dropping the `repeat` presses; for (2),
`>=` → `>` on the delay comparison, which the 653 ms row should catch.

**Do not change `global_key_message_on`.** Whether Tab should filter `repeat` is a product
question, not a rig question, and it is explicitly not yours in this task — see below.

## Part 2 — the rig must not be able to send a held key

Two changes, belt and braces, because either alone can be undone by accident.

1. **Disable key repeat in the nested compositor.** Every generated `_nested-niri.kdl`
   (`probe.sh`, `discover-tab-order.sh`, `hidden-paint-proof.sh`, `pointer-shield-proof.sh`,
   `key-stress.sh`, and whatever `run-configuration.sh` and `walkthrough.sh` use) gets an
   `input { keyboard { repeat-rate 0 } }` block. niri then advertises
   `repeat_info(0, …)`, winit reads `RepeatInfo::Disable` and never arms the timer.
   **This is the right default and the decision is mine, not a judgement call for you**:
   the rig sends discrete keystrokes and never intends a hold, so a rig that can produce a
   repeat is a rig that can photograph something nobody asked for. Record it where the
   pointer is recorded — the manifest should say **key repeat: disabled** on every entry
   point that disables it, and must not claim it where it is not set.
2. **Detect it anyway.** The nested compositor's own `repeat_info` is in the wire log the
   probe already reads. A keystroke whose press→release gap reaches that delay is a **void
   keystroke**: the rig must say so and stop, not capture a frame. Put it where
   `ux_app_step` can see it if that is cheap; if it is not, put it in `key-stress.sh` only
   and say in the README that the general path relies on (1).

**Proof: the six frames already owed under D-95, not a new run.** The baselines never hold
a key, so none of them can move; show that they are byte-identical to the six and you have
shown the change is inert on the evidence path at the same time as discharging a debt. If a
frame *does* move, stop and report — that is a finding, not a rebase.

## Not in this task

- **Whether Tab should filter `repeat` in the product.** Task 089 (D-84) kept repeat for
  Tab on purpose — *"Repeat exists for text and for moving"* — and that reasoning is about
  a person holding the key, which is a real idiom. Twenty-five region changes a second is
  a different question from twenty-five characters a second, and it is a design-authority
  call I will make with the designer, with MK-028 in view. Do not touch it, and do not treat
  D-96 as a product defect: **the application did what it was told.** Register it if you
  like as a question; do not answer it.
- **D-98's fix.** Still MK-028, still with D-90, now pinned by your task 102 test.

## Also, folded in because you are in these files

- From the task 101 review §4: the README should say **which pointer path** each sentence
  is about (nested-Wayland virtual pointer vs X11 `xdotool`), and the manifest's "took the
  pointer" should tighten to "the host pointer did not reach the application".
- Rename `messages_straight_to_update_and_dispatch_never_leave_the_four_stops` — it varies
  only the entry; the cycle is keys in every variant.

## Decision

None needed to start. Part 2's two changes are mine to authorise and are authorised here.
If Part 1 contradicts any of §4's arithmetic, **stop at that point and report it** — I have
been wrong once already on this defect and I would rather hear it from a test.
