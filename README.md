# apimokka

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.91%2B-orange.svg)](https://www.rust-lang.org)

**A desktop GUI for [apimock-rs](https://github.com/nabbisen/apimock-rs) — the Rhai-scriptable HTTP mock server.**

---

## Overview

apimokka is a desktop interface for apimock-rs: workspace management, visual
rule editing, live-request tracing, server settings, and audience-mode
switching — built on [iced 0.14](https://github.com/iced-rs/iced) and
[snora 0.42](https://crates.io/crates/snora) with the Snora Design system.
It builds and its tests pass on Linux, macOS and Windows.

**What it does not do, stated precisely, because the boundary is deliberate:**
no file I/O, no live server connection, no persistence. Every workspace is
seeded in memory at startup and nothing is written to disk, so nothing you do
in it can damage a real configuration — and nothing you do in it is kept.
Production integration with the engine is the next milestone.

**What is not imitated:** rule matching is apimock-rs's own `apimock-routing`,
linked in as an ordinary dependency, and the match-test screen evaluates
through it. Where that was not possible, the behaviour is held to the engine's
own crates by conformance oracles in the gate rather than to our reading of
them.

---

## Why / When

Use it to:
- Evaluate the screen architecture before committing to production integration
- Walk through the Guided / Expert audience-mode UX with stakeholders
- Review the visual rule builder, trace screen, and workspace wizard with real users
- Identify missing i18n keys or accessibility gaps early
- Exercise the undo/redo command log and first-launch flow

---

## Quick Start

### Prerequisites

- Rust 1.91 or later
- A Linux, macOS, or Windows desktop — iced 0.14 supports all three

### Build and run

```sh
git clone <this-repo>
cd apimokka
cargo run
```

The app opens to the **mode picker** (first-launch flow). Choose Guided or Expert,
then navigate to the Welcome screen. Click **Open workspace** → **shop-api-mock**
to reach the full Routes workbench.

---

## Features / Design Notes

- **First-launch flow** — Mode picker → Welcome → Dashboard or Wizard → Workspace. On the Welcome screen, "Create workspace" opens a three-starter wizard (Minimal / Shop API example / Empty); the Minimal default generates a single `GET /health → 200 OK` rule.
- **Audience modes** — Guided mode surfaces inline hints and collapses advanced controls (headers, body conditions, strategy) behind expandable "More" rows; Expert mode shows everything directly. Switching modes is reversible in Settings.
- **Mapped workspace boundary** — typed UI edit intents, canonical snapshots,
  save outcomes, and runtime effects pass through an in-memory `WorkspacePort`.
  This implements the reviewed local MK-053 mapping without claiming a direct
  engine API mirror or performing real file I/O.
- **Undo / redo** — GUI-owned semantic history (Ctrl+Z / Ctrl+Shift+Z, ⌘Z /
  ⌘⇧Z on macOS) applies compensating port transactions and rebinds recreated
  node identities.
- **MK-038 fallback file lifecycle** — two-buffer (saved baseline + draft), explicit Save, confirmed Revert, live JSON validity badge
- **Snora Design tokens** — built on snora 0.42's design system, with four themes (Light, Dark, **High Contrast Light, High Contrast Dark**), selectable in Settings → Appearance. High-contrast modes add visible card/panel borders for low-vision users. **Contrast is measured here, not inherited**: this crate's own contract tests assert every pairing it draws in all four presets — AA 4.5:1 for text, 3:1 for the non-text cues that carry state (focus, selection, the keyboard cursor) — on the surface each one is actually drawn on. That rule predates, and survived, snora's own 2026-11-18 correction that its preset-level contrast claims had held for less than they said up to 0.62.
- **Non-colour status matrix** — every status indicator carries both a glyph and a text label
- **i18n from day one** — English and Japanese translations compiled into the binary; locale switch in Settings
- **snora AppLayout shell** — header / left sidebar / screen body / bottom drawer; command palette (all 17 commands wired)
- **Visual rule builder** — URL path + operator, method segment controls, header and body condition rows with full operator coverage, respond editor (inline text / file path / status / delay)
- **Live Trace panel** — filterable event list, outcome-aware match detail (Matched → jump to rule; Fallback → jump to file; Miss → create rule CTA; Error → kind + message), dropped-event warning
- **Bottom drawer** — Validation panel grouped by rule set with jump-to-rule
  navigation; Save Diff separates the typed last-attempt report from current
  unsaved workspace and fallback scopes.
- **Test rule dialog** — fail-closed dry-run evaluation against pinned
  apimock-routing 5.10.0 matcher primitives. Unsupported conditions are reported
  as “Unable to verify,” never as a match or non-match. See the
  [conformance matrix](./docs/src/match-test-conformance.md).

---

## More Detail

- [Full documentation](./docs/src/README.md) *(mdbook source)*
- [RFC index](./rfcs/README.md)
- [Changelog](./CHANGELOG.md)

---

## License

Apache-2.0. See [LICENSE](./LICENSE) and [NOTICE](./NOTICE).

Author: **nabbisen**
