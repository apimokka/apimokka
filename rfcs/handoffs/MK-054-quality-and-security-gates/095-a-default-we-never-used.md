# Task 095 — a default we never used (D-94)

**RFC:** MK-054. **Written:** 2026-12-28, architect. **Cycle:** C8.
Reviews: `.git-exclude/reviewed/2026-12-28-task093-review.md` §advisory.

You asked me for a policy on `RUSTSEC-2026-0724`. There is a better answer than
a policy, and the mistaken reasoning behind the question is mine: I have said
since 2026-10-21 that this family comes from iced and is out of reach.

## The finding

`zbus` 5.15.0 arrives by `zbus` ← `mundy` ← `iced_winit` ← `iced`. **`mundy` is
optional**: `iced_winit` declares it `optional = true` under
`[target.'cfg(target_os = "linux")'.dependencies]` and gates it behind the
**`linux-theme-detection`** feature. That feature is one of iced's eight
defaults, and **nothing in this workspace enables it but our own manifest** —
`iced = { version = "0.14", features = ["tokio", "advanced"] }`, with
`default-features` left on. snora does not: its `iced-default` feature sits
under snora's `default`, and we already take `default-features = false`.

**And we do not use it.** The app has four themes chosen in Settings and
nothing in `crates/app/src` asks the platform for a colour preference.

## Do

1. **Confirm the premise before changing anything**, and say so with output:
   that nothing in the workspace (ours, snora's, or a transitive dependency)
   reads a system colour scheme, and that `linux-theme-detection` has no other
   enabler. **If I am wrong about any of it, stop and tell me** — I would
   rather be corrected twice in a week than ship a theme that stops following
   the desktop for someone who relies on it.
2. **Take `default-features = false` on iced** and re-list the defaults we
   keep: `wgpu`, `tiny-skia`, `crisp`, `web-colors`, `thread-pool`, `x11`,
   `wayland` — **every current default except `linux-theme-detection`** —
   alongside our `tokio` and `advanced`.
3. **Prove the tree lost it**: `cargo tree -i zbus -e normal` and
   `cargo tree -i mundy -e normal` both empty, and the `Cargo.lock` delta
   showing exactly which packages left and that **none arrived**.
4. **Prove the picture did not change.** `crisp` and `web-colors` are rendering
   features; re-list them wrong and the frames move. **All six defaults must be
   byte-identical**, and `cargo audit` must come back clean of
   `RUSTSEC-2026-0724`, `zvariant` and `zbus_names`. Say what is left.
5. **Guard the next iced bump.** Cargo cannot exclude one default feature, so
   our list is a copy that goes stale the day iced adds a default. Leave a
   comment in the manifest naming the eight defaults as of iced 0.14 and the
   date, **and tell me whether a mechanical check is worth it** — do not invent
   one that reads the registry at gate time. A line in MK-062's bump checklist
   may be the honest answer.
6. Gate, commit, push, **and read all six legs** — this changes the build on
   every platform, not only Linux.

## Then

ROADMAP's MK-054 rows and the 2026-10-21 note still say this family is iced's
and unreachable. **Correct them where they stand, with the date, leaving the
original visible** — the way MK-058's 0.73 survey was corrected. I wrote the
wrong sentence; it should not quietly disappear.

## Do not

- Do not bump iced, snora or anything else. The pin holds at snora 0.74.
- Do not add an `audit` ignore. If step 1 overturns the premise, the advisory
  stays red and we decide then.
