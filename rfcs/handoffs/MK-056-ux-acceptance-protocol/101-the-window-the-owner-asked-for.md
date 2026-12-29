# Task 101 — the window the owner asked for (D-97), and one more entry point

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, **after 097**.
Review: `.git-exclude/reviewed/2026-12-29-task100-review.md` §3.

Both halves of this are yours: you found them and you were right not to do them
unasked. It is the same shape as task 100 — *a default somebody has to remember*
— and the decisions are made, below.

**This really is after 097.** 097 is the critical path and has waited a day
because of me. If 097 is blocked or waiting on something, say so and take this;
do not sit idle on my ordering.

## Part 1 — the host window defaults to `tiled` (D-97)

**The decision is made: `tiled`.** `floating` stays available.

The justification the code gives for the floating default
(`scripts/ux/lib.sh:374-384`) is *"with it five of the six baseline frames are
byte-identical and `02-settings` is not"*. **That is no longer true.** With the
pointer shield, tiled reproduces all six byte-identically in four runs across
two tasks — `d99a`, `d99b`, `d100a`, `d100b`. The obstacle was D-91 and D-91 is
closed. Meanwhile the owner has instructed twice that the window stay static,
and today a run that forgets the variable floats a window onto their screen.

### Do

1. **`ux_host_place_window` defaults to `tiled`**; `UX_HOST_WINDOW=floating` is
   the escape. An unknown value is already refused — keep that.
2. **Rewrite the comment block at `lib.sh:374-384`.** Do not leave a stale
   justification above code that contradicts it; that is how a decision gets
   re-litigated from a comment two months from now. Say what is true: the tiled
   path is the default because the owner asked for a static window and because
   tiled now reproduces the baselines with the pointer controlled; name the four
   runs; say that floating remains for hidden mode and for the 086 guard.
3. **Keep the floating path and its guard covered by the self-test.**
   `ux_assert_host_window_size` and `ux_host_float_and_resize` are not to rot:
   the self-test currently pins `place_window defaults to the floating (086)
   path` — **invert that case, do not delete it**, and add one that
   `UX_HOST_WINDOW=floating` still takes the 086 path. Both directions, as you
   did for the shield.
4. **`UX_HOST_HIDE=1` still requires floating.** Check its refusal message still
   reads correctly now that floating is not the default — it currently says
   hidden mode "needs the floating window (`UX_HOST_WINDOW=floating`)", which
   stays true but is now an opt-in on top of an opt-in. Make sure it says so.

### Evidence

- **The six defaults from a run that sets nothing at all** — no
  `UX_HOST_WINDOW`, no `UX_POINTER_SHIELD` — byte-identical to the baselines,
  with its manifest showing the pointer section. That one run is the whole
  acceptance test: the default path is now static *and* pointer-controlled.
- One run with `UX_HOST_WINDOW=floating`, to show the escape still works and the
  086 guard still fires. Its frames are not the point.
- Gate and both self-tests.

### Do not

- **Do not re-baseline.** The six stand, and they are now reproduced from the
  default path rather than in spite of it.
- Do not touch `ux_host_float_and_resize` or the 086 assertions themselves.
- Do not make hidden mode the default or easier to reach.

## Part 2 — `walkthrough.sh` gets the shield

Your line is the right one: **does this entry point make evidence?**
`walkthrough.sh` writes a manifest, so it does; `probe.sh` and
`discover-tab-order.sh` write none, so nothing they produce can be mistaken for
a reference and neither needs a C toolchain to explore.

### Do

1. `walkthrough.sh` starts the shield the same way `run-configuration.sh` does
   (`ux_pointer_shield_wanted`, mapped before the application), stops it before
   its manifest, and passes `--pointer`.
2. Its manifest then says what the pointer was, instead of
   `not recorded by this entry point`. **Keep that fallback text** — it is
   correct for `probe.sh` or anything added later, and it is the thing that
   stops a silent gap from ever reading as "controlled".
3. One walkthrough run as evidence, with its manifest's pointer section.

## Part 3 — one character

`NOTICE` spells the upstream author *Kristian Hogsberg*. Upstream, and the
retained notice inside `xdg-shell.xml`, spell it **Kristian Høgsberg**. An
attribution file should spell a person's name the way they do.

## When this lands

D-97 closes, and the rig's default path is, for the first time, the path the
owner asked for: a static window, a controlled pointer, and a manifest that says
both.
