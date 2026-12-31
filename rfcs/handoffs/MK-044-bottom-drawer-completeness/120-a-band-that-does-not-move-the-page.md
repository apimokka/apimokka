# Task 120 — a band that belongs to its list, and a button that moves nothing

**RFC:** MK-039 / MK-044 (the Trace strip). **Written:** 2026-12-31, architect. **Cycle:** C8, after 119.
Register: **D-79** and **D-80** — the same strip and the same frames, as both rows say.
Authorised by the owner, 2026-12-31.

`crates/` changes, so the full gate and a six-leg read are owed. **No capture run is asked for**,
and the reason is in §4 — read it before planning evidence.

---

## Part 1 — D-79: the strip is the only thing on the screen touching the window's edge

Both strips (`screens/trace.rs`, the recording-off note at ~`:186` and the paused note at ~`:204`)
are `container(…).padding([S2, S4]).width(Length::Fill)` pushed straight into the stream column,
which has no horizontal inset. The list beneath them is
`scrollable(column(rows).spacing(S2).padding([S2, S4]))`, so **every card's background edge is
`space::S4` in while the strip's background starts at 0**. A note about the list is drawn wider
than the list, with its left rounded corner flush against the window.

**The ruling: the strip's background aligns with the cards' backgrounds, and its text with their
text.** By the constants that should be one outer horizontal inset of `space::S4` — background edge
at 16 like the card, text at 16 + 16 = 32 like the card's text, which has its own `[S3, S4]`
inside. **That is arithmetic from the source and not a measurement: check it against the frames and
tell me if it is wrong**, because the rows were written from measured frames reporting 24 px and
19 px, and I could not reconcile those with the constants. If the real inset is something else,
take the real one.

**Derive it, do not type it.** Task 119 was one task ago and spent itself on a retyped number that
went stale. The strip's inset must come from the same constant the list's padding does, so the two
cannot drift apart.

Both strips take it. They are described in their own comments as *"same strip, same shape"*, and a
fix to one of them would make the pair inconsistent, which is worse than the defect.

## Part 2 — D-80: pressing a button must not move what the person is reading

Two movements, one press:

**(a) The caption.** "Resume" is wider than "Pause", so the button grows and the `Length::Fill`
filter field beside it shrinks (≈845 → 827 px). **Reserve the width of the wider caption.** The
mechanism is yours, and two roads are closed:

- **Invisible text is not an option.** A transparent or zero-opacity copy of the other caption would
  reserve the width by construction, and it would also be **counted by the control census** and read
  out by anything that walks the tree. A reservation nobody can see must also be a thing that is not
  there.
- **A hard-coded pixel width is not an option either.** It is a retyped literal that goes stale the
  moment a locale changes — Japanese captions are not English ones — which is D-77 all over again,
  one task later.

If neither remaining road is sound, say so with what you found rather than picking the least bad:
*"the width cannot be reserved honestly in this toolkit"* is a finding I would rather have than a
fix I have to undo.

**(b) The band.** The paused strip appears above the list and pushes every row down ≈42 px.
**Reserve its height whenever pressing the button could produce it** — which I read as
`trace_pause_available()`, but derive that from the state machine rather than from my sentence; the
recording-off strip and the paused strip look mutually exclusive (task 077 disables Pause while
recording is off) and if they are not, say so.

**The honest escape, and I mean it.** If reserving the height leaves a visible empty band in the
common case, **stop and report it instead of shipping the gap.** A blank band where something might
appear is its own confusion — a user asking *"is something missing?"* is the failure this programme
exists to prevent, and it would be a worse defect than the jump it replaces. The disposition says
reserve rather than remove, and that stands; what does not stand is reserving it where it reads as
a hole.

## Part 3 — evidence

This is layout, so it is measurable headlessly and that is where the proof belongs:

- **The strip's left edge equals the first card's left edge**, asserted from `bounds()`, not from a
  number typed twice. A control that shows the test can fail: the old inset must redden it.
- **Pressing Pause moves nothing**: the filter field's width and the first row's `y` are the same
  before and after `TracePauseToggle`, in **both locales** — the Japanese caption is where a
  width reservation computed from English would break, and asserting only English would be an
  assertion a wrong implementation also satisfies.
- If you reserve the band's height, **assert the reserved space exists when the strip does not**,
  or nothing distinguishes your fix from the old behaviour on a screen where the strip never shows.

## Part 4 — why no capture run, and the sequencing behind it

**No baseline moves.** The six default frames (`run-configuration.sh:79-88`) are launch, routes,
settings, editor, testrule and drawer — **none of them is the Trace screen**. The Trace frames come
from two opt-in runs of their own, `--trace-off` (`11-trace-off`) and `--trace-paused`, and those
are where D-79's and D-80's evidence lives.

I am deliberately **not** asking for either run yet, and the reason is worth knowing: **nothing has
exercised the rig since task 119 changed every mandatory combination to derive its window from
`MIN_SIZE`.** Combinations 1, 3 and 4 and the carried Japanese run are now configured at a size
that has never been captured. Proving the configuration runs comes before spending a run on frames,
and re-capturing Trace before this task's change would spend one twice. The run that exercises both
comes after this task, as its own piece of work.

## What I will check when it comes back

The inset derived from the list's own constant and not typed; both strips carrying it; the width
reservation with its mechanism argued and neither closed road taken; the band's height, or a
reasoned refusal; the before/after assertions in both locales with a control that can fail; and
whether my S4 arithmetic was right. Gate exit 0 and a six-leg read.
