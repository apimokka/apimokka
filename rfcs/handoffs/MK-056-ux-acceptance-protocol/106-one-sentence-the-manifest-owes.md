# Task 106 — one sentence the manifest owes

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 105.
Review: `.git-exclude/reviewed/2026-12-29-task105-review.md`, §5.

**This is a one-sentence task and it is the whole task.** No GUI run, no application
change, no test to write beyond whatever the self-test already demands. D-96 and D-99 are
closed, the six baselines are reproduced, and after this the rig queue is empty — which is
correct, because C3/M6 waits on the owner's recruitment and I am not manufacturing rig work
to fill the gap.

## The sentence

You flagged it yourself and left it undone, rightly, since it was not in task 105's scope:

> *the manifest's "no repeat is advertised" is a statement about the config, not an
> observation*

The manifest records the **pointer** as an observation — the shield's own log, its `READY`
line and its enter/summary — and **key repeat** as a derivation from the config, side by
side, in the same voice. A reader cannot tell which is which, and the two are not worth the
same. Say so in the README, where the key-repeat paragraph already is.

What the sentence has to carry:

- `repeat-rate 0` in the config is **checked** (the order check, and
  `ux_start_nested_compositor` refuses without it), so the *config* claim is observed.
- That niri turns `repeat-rate 0` into `repeat_info(0, …)`, and winit turns that into
  `RepeatInfo::Disable`, is **derived** — shown once, in task 103's `d103a` run, and not
  re-observed per run.
- So the manifest line means *the config disables key repeat*, not *the application was told
  repeat is off*.

Do not change the manifest's wording to hedge it — the line is accurate about what it says.
The README is where the standard of evidence belongs, as it already is for hidden mode and
for the shield.

## And one thing to carry, not to do

**The next evidence run that happens for any reason at all** — a baseline reproduction, a
new configuration, a defect fix that needs frames — sets `UX_APP_WAYLAND_DEBUG=1`, keeps
the log, and reports **the wall-time delta against `d103a`**. If that cost turns out to be
negligible, the manifest gains the last `repeat_info` the application actually received and
the derivation above becomes an observation. **No run is spent on this**; it rides on the
next one. Put it somewhere it will be found when that run comes — a line in the README
beside the sentence above is enough.

## Not in this task

- The `d103a` bimodal press→release gaps (57 under 17 ms, 26 at ~1000 ms, nothing between).
  **Registered under D-82 as an open question, with no run scheduled.** Two candidates were
  named there that are worth one grep each if you happen to be in the code: iced's 500 ms
  caret-blink interval, and `ux_wtype_key` spawning a `wtype` per key. **Do not start an
  investigation.** If a grep answers it in five minutes, say so in the next review request;
  otherwise leave it.
- `global_key_message_on` keeps `repeat` for Tab (ruled, task 103).
- No escape hatch for key repeat until something needs one.
- D-98's fix: MK-028, with D-90, when the colour rules are in view.

## Decision

None needed. If the README paragraph turns out to need restructuring rather than a sentence,
restructure it — but tell me if it grows past a paragraph, because that would mean the
standard-of-evidence notes have outgrown the README and belong in their own section, and
that is a decision rather than an edit.
