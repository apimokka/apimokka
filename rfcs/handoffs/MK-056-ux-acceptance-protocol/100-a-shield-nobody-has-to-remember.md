# Task 100 — a shield nobody has to remember (D-91)

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, **after 097**.
Review: `.git-exclude/reviewed/2026-12-29-task099-review.md` §3.

Task 099 built the thing and proved it works. This switches it on, and makes a
frame set say so. It is small; the care is in the three places where "switch it
on" could quietly become "and nobody can tell".

## Why it is after 097, not before

**097's defect is that the rig cannot finish a run.** Adding a new process to the
rig's default path while that is open would put the shield in the frame of every
future diagnosis — and it would not deserve to be there, since D-96's failures
are byte-identical to task 090's, two days before the shield existed. Diagnose
the hang against today's default path; change the default path afterwards. If
097 runs long and you want this out of the way, say so and I will re-order it,
but do not re-order it silently.

## The decision you asked me for

**Make it the default.** `UX_POINTER_SHIELD=0` is the escape. The case is not
tidiness:

- The pointer is the **only** input to a frame that nothing records. Size,
  scale, theme, locale, mode, renderer, commit are all in the manifest. This one
  was in the room.
- Opt-in means the run we take evidence from is the run that cannot state its
  own provenance. Task 092 is what that costs: 312 pixels, two days, and an
  ordering error of mine.
- It costs the baselines nothing. `d99a` against `d99b` settles that in both
  directions, all six frames. **Nothing is to be re-baselined, under either
  setting.**

## Do

1. **Default on.** `run-configuration.sh` starts the shield unless
   `UX_POINTER_SHIELD=0`. Keep it mapped **before** the application, as it is.
2. **Provenance into the frame manifest.** The manifest must record what the
   shield saw — its `pointer-enter X Y` and `summary` line — or, when it is off,
   a plain `pointer: uncontrolled (UX_POINTER_SHIELD=0)`. A reviewer reading a
   manifest must not have to know that `_pointer-shield.log` exists. This is your
   own principle from 099 applied one level out: *a frame that matches its
   baseline proves nothing about the pointer unless the log shows an enter* — so
   put the line where the frames are.
   - A shield that mapped and saw **no** enter is not a failure and must not read
     like one: it means the owner's mouse was elsewhere. Record it as what it is.
3. **Invert the self-test guard, do not delete it.** `the shield is opt-in, not a
   default` becomes `the shield is the default` **and** `UX_POINTER_SHIELD=0 turns
   it off` — a second case, so that both directions are pinned. The four refusal
   cases stay as they are.
4. **A missing tool must name the escape.** Each of the four refusals in
   `ux_build_pointer_shield` ends with `set UX_POINTER_SHIELD=0 to run without it
   (the frames are then not evidence-grade)`. A hard dependency that does not say
   how to stand it down is a trap for whoever next clones this repository.
5. **`NOTICE`, two lines.** We now vendor `wlr-layer-shell-unstable-v1.xml` and
   `xdg-shell.xml` into a public Apache-2.0 repository. Both licences are already
   satisfied — each file carries its own copyright and permission notice, and you
   were right to keep them intact — but the repository has a `NOTICE` file and a
   `deny.toml`, and neither can see an XML file. Name the two files and their
   upstreams in `NOTICE`. Hygiene, not compliance.
6. **One sentence in `scripts/ux/README.md`**, beside the keyboard-interactivity
   paragraph: the shield swallows pointer **buttons** too, so a future rig step
   that clicks must stop it first. You know this; the person who writes that step
   will not.

## Do not

- **Do not re-baseline anything.** The six stand.
- **Do not make the shield silent on failure.** A shield that did not map must
  still kill the run. The whole point is that an unshielded run cannot be
  mistaken for a shielded one.
- **Do not chase `input { mouse { off } }` or `warp-mouse-to-focus`.** Both are
  recorded as not pursued, with reasons, in D-91. A second mechanism for a
  problem that has a proved one costs a run and buys nothing we would act on.
- **Do not touch the product's hover style.** D-90 is still open and still
  product work; it is not in this task.

## Evidence I will ask for

- **The six defaults, tiled, byte-identical to the baselines**, from a run that
  set nothing — i.e. proving the *default* path now carries the shield. One run
  is enough; 099 already did the A/B.
- **The manifest from that run**, showing the pointer line.
- **One run with `UX_POINTER_SHIELD=0`**, showing the manifest says
  `pointer: uncontrolled`. Its frames may differ or not — that is not the point
  and is not a failure; the point is that the manifest tells the truth either way.
- The gate, and the self-test with both new cases.

## Then D-91 closes

That row is held open for exactly this and nothing else.
