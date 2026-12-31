# Task 118 — a comparator that cannot compare must not say "seen"

**RFC:** MK-056. **Written:** 2026-12-31, architect. **Cycle:** C8, after 117.
Register: **D-106** (S2, registered on task 117's review).
Authorised by the owner, 2026-12-31. **Before the sittings, not after.**

Task 117's work is accepted and pushed. This closes the one defect it introduced, and it is
small — the shape is already decided; what it needs is care about *where* the decision goes.

---

## The defect, demonstrated rather than argued

`ux_await_effect` decides that a frame left the previous one when `_ux_alike` says they are not
alike. `_ux_alike` returns **not-alike when it cannot compare at all**: `frame-probe.py` exits 3
without Pillow, and the function warns once to the log and returns 1 (`lib.sh:983-991`). The same
two byte-identical frames, both ways:

```
with Pillow       exit=3 after 1.46 s      correct: nothing was seen in the window
without Pillow    exit=0 after 0.01 s      "the frame left the previous one"
```

`take_frame` then writes **`effect=seen`** into `steps.tsv` — a positive claim that the application
visibly reacted — while nothing was observed at all; and the stillness loop starts from a frame
captured immediately after the action, which in the slow case is the screen from *before* it. That
is strictly worse than the `sleep 1.0` it replaced, which at least gave the application a second.

`steps.tsv` is **evidence of record for a sitting**. A false positive written into it silently is
the worst thing this driver can do, which is why this is S2 and why it comes before the sittings.

A second, narrower instance of the same shape: `[[ ! -s "$previous" ]]` returns 0 at once, and the
fixture pins that as correct, so a handover directory cleared mid-session reads as `seen` too.

---

## What to change

**The comparator has three states and the code has two.** `_ux_alike` must let a caller tell
*alike*, *not alike*, and **cannot compare** apart — today the third is folded into the second.
Only *not alike* may become `seen`.

Decide where the third state is handled, and say why you chose it. Two shapes are defensible and I
am not choosing for you:

- **The walkthrough path requires Pillow and dies at `serve` without it**, the way the rig already
  dies for other missing utilities. Simple, and it fails before a participant is in the room rather
  than during. The cost is that a facilitator's machine must be prepared — which is already true of
  `niri`, `jq` and `wtype`.
- **The column records `unknown-no-comparator`** (or a name you prefer) and the log says so. Keeps
  the session running and tells the truth, at the price of a state that a later reader must
  understand.

What is **not** acceptable in either shape: `seen`, or an exit 0 that the caller cannot distinguish
from a real effect. The missing-previous case takes the same treatment — it is the same question,
asked of a different input.

**Mind the other callers.** `_ux_alike` is not only `ux_await_effect`'s; `ux_await_frame`'s
`change` mode reads it too, and there "cannot compare" currently behaves as "it changed", which may
be right for that wait and wrong for this one. **Check every call site before you change the shared
function**, and if the right answer differs per caller, say that plainly rather than forcing one
rule on both. Changing `_ux_alike`'s contract under a caller that was relying on the old folding
would be a worse defect than the one being fixed.

## Evidence

- The A/B above, run from the fixture rather than by hand: with the probe present and with a probe
  that exits 3, the same two identical frames must give **different** recorded outcomes, and
  neither of them `seen`.
- The missing-previous case, likewise.
- Whatever `ux_await_frame`'s `change` mode does with an absent comparator after your change,
  asserted — even if the answer is "unchanged on purpose", because that is the call site most
  likely to break quietly.
- Task 117's own pins still green, and the three poll intervals still untouched.

## What I will check when it comes back

That a comparator which cannot compare produces neither `seen` nor silence; that every `_ux_alike`
call site was read and its behaviour stated; and the same two mutations I ran on task 117 (a bare
sleep in `act()`, a sleep hidden inside an existing loop) still reddening their rows. Gate exit 0
and a six-leg read.
