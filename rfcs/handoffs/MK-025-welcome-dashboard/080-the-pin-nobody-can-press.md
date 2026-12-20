# Task 080 — the pin nobody can press

**RFC:** MK-025 (Status: Implemented). **Written:** 2026-12-20, architect.
**Cycle:** C8 — the last of the dead paths, and the one that got away: the C8
row says this was "folded into the dead-path task", and tasks 073 and 074 did
not cover it. My oversight, not yours.

## What the tree actually does

- `crates/model/src/mock/recent.rs` marks `shop-api-mock` **`pinned: true`**.
- `screens/dashboard.rs:128` draws **📌** for such a row.
- `Message::DashPinToggle(String)` exists (`message.rs:250`) and its handler is
  **`{}`** (`app.rs:1133`). **No sender anywhere** — not a view, not a test.
- `Key::DashPinToggle` ("Pin workspace" / 「ピン留め」) is translated in both
  locales and **drawn by nobody**.
- MK-025 specifies both a **per-row pin toggle** ("Icon button + screen-reader
  label") and a **Pinned section** above Recent. Neither exists.

So this is not a dead path like D-54's. **The application displays a state that
belongs to the user and gives them no way to set or clear it** — the family of
D-62's inert checkbox and D-69's Pause, and the worst member of it, because the
pin is *already shown as if someone had chosen it*.

## Decision

**Build the toggle. Do not build the Pinned section.**

A pin is cheap here — one app-side set, the same shape as the trace flag — and
building it turns an advertised state into the user's own. Grouping three rows
under two headings, by contrast, is a layout change that buys a participant
nothing on a list this short, and MK-025 overstating it is fixed by amending
MK-025, which is item 4.

## Do

1. **The 📌 becomes a control**: an icon button on every row, pinned or not,
   sending `DashPinToggle(name)` — whose handler stops being `{}` and flips the
   row's pin. Both states must be legible: a row that is not pinned needs a
   pressable affordance, not an empty cell.
2. **`Key::DashPinToggle` is its accessible label**, used for the first time. No
   new key unless both states need distinct words — if they do, say so and add
   the second properly in both locales.
3. **Session-scoped, and say so in a comment.** The set does not outlive the
   session, because this application has no storage; cite **D-63**, where that
   boundary is already written down. Seed it from the fixture's `pinned` flags
   — the fixtures are what participants see and are not to be bent.
4. **Region census**: the toggle is a keyboard stop on each row, in a sensible
   order relative to the row's Open. `control_census` will move; read both
   sites before you update the row.
5. **Amend MK-025**: the Pinned section was considered and deliberately not
   built, with the reason, so the RFC stops describing a screen we do not have.

## Do not

- Do not group, reorder or re-sort the rows.
- Do not touch the search bar, the empty state, or the fixture's contents.
- Do not add persistence of any kind.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **The six default frames must not move.** The dashboard is **not** among them
   — `00-launch` is the mode picker — so a moved frame means something else
   changed. Say that explicitly in the request.
3. **A capture of the dashboard, both locales**, pinned and unpinned rows
   visible in the same frame, so I can read the toggle at size. If the rig
   cannot reach the dashboard with an existing flag, add one as you did for
   `--redo-banner` and `--trace-off`, and say so.
4. Tests: pressing it pins and unpins; the fixture's seed is the initial state;
   the label is the key's text in both locales; the row's keyboard stop reaches
   it; the message is no longer handled by `{}`.
5. Mutations: the handler back to `{}`; the toggle drawn only on pinned rows;
   the label hard-coded; the seed ignored.
