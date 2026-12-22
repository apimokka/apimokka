# Task 060 — the snora 0.42 → 0.73 survey

**RFC:** MK-058 (adoption), input to **MK-062** (C7). **Done:** 2026-12-19, by
the architect, at the owner's authorization to survey ahead of M6's sittings.
**Nothing in the repository changed.** Everything below was measured in a
scratch tree under the session scratchpad.

## The finding, first

**The upgrade is a one-line version bump.** Thirty-one minor versions, and our
call surface is untouched: the scratch tree with `snora = "0.73"` and **no other
edit** compiles and passes **560 + 57 + 27 + 4 tests, zero failures**, and
`clippy --workspace --all-targets --all-features -D warnings` exits 0.

## What we actually call, which is why the number 31 is misleading

| Surface | Used | Changed 0.42 → 0.73 |
|---|---|---|
| `design::Tokens` + `light/dark/high_contrast_light/high_contrast_dark` | 4 call sites | fields **added** (`targets`, `elevation`, private `text_scale`); the six we read are unchanged |
| `Palette`'s colour roles | throughout `theme.rs` | **all 17 role names identical** |
| **The four presets' colour values** | every pixel of evidence rests on these | **byte-identical.** `diff` of every `Color::rgb(...)` in all four preset files: empty |
| `typography`, `spacing`, `radius`, `focus` values | type scale, padding, focus ring | **identical**, same `diff` method |
| `design::theme(&Tokens)` | the iced `Theme` | signature unchanged |
| `design::render(layout, &tokens)` with `AppLayout`/`Dialog`/`Sheet`/`SheetEdge`/`SheetSize`/`LayoutDirection` | 8 call sites in `shell/view.rs` | signature unchanged |
| `style::color::to_iced_color`, `style::text` | colours and text sizes | unchanged |

**This corrects the premise of my own sequencing argument.** I told the owner
that M6 would otherwise "test an appearance we intend to replace". On the
evidence that is close to false: colours, type scale, spacing, radius and the
focus ring are the same numbers in 0.73 as in 0.42, so **the contrast and
readability evidence survives the upgrade untouched** — MK-023's AA assertions,
task 021 and 036's remediation, MK-059's retained sites. The re-ordering was
still right, but for a weaker reason than I gave: the upgrade is cheap, not that
the appearance is about to move.

## What is new, and what we are not taking

Additive, all of it: `targets` (pointer-target floors), `elevation`,
`TextScale`, `TextContrast`, four more presets (`light_aaa`, `dark_aaa`,
`soft_light`, `soft_dark`), and two widgets — `control` and `list`. One new
transitive crate, `snora-interaction 0.73.0`; nothing else enters the lockfile.
The `sound` and `system` features stay off.

**Correction, 2026-12-23.** This paragraph originally went on: *"which is where
the three unmaintained advisories MK-054 records live."* **That is wrong, and it
was wrong when written.** The three MK-054 records — `RUSTSEC-2026-0370/0371/
0372` on `zvariant`, `zbus_names` and `zvariant_derive` — are **in the tree
now**, and they do not come from snora at all: `cargo tree -i zvariant` gives
`zbus 5 → mundy → iced_winit → iced`, which is iced's default
`linux-theme-detection` feature, exactly as `ROADMAP.md` has recorded since
2026-10-21. Turning snora's optional features off clears nothing of theirs. The
sentence was copied from here into the MK-058 RFC and into task 085, and the dev
team caught it at task 085 by declining to assert what they could not read from
the audit output.

## The one thing the survey cannot answer

**Shadows.** `assemble(palette(), 2.0)` became `assemble(palette(), 2.0,
SHADOW_ALPHA)`, and `Elevation` is `0.12` in the presets that draw one. If
`design::render` now casts a shadow under the dialogs, sheets and the workspace
menu we route through it, the captures change even though no colour does. That
is a pixel question and only the capture rig answers it.

**So the upgrade task is: bump, gate, then one capture pass at the four presets
comparing dialog and sheet surfaces against M8's images.** Not a port.

## Evidence

Scratch tree from `git archive HEAD`, `Cargo.toml` version string changed from
`0.42` to `0.73`, own `CARGO_TARGET_DIR`:

- `cargo test --workspace` → `560 / 57 / 27 / 4 passed, 0 failed`
- `cargo clippy --workspace --all-targets --all-features --locked -D warnings` → exit 0
- `Cargo.lock` delta → one added crate, `snora-interaction`
- MSRV unchanged: snora 0.73 declares `rust-version.workspace`, our workspace is
  `1.91`, and CI's 1.91 leg is the check that must confirm it on the real bump

## Not done here

`cargo audit`, `cargo deny check licenses sources`, the MSRV leg and the capture
pass belong to the upgrade itself, not to a survey. **This document does not
authorize the bump**; it tells MK-062 how small it is.
