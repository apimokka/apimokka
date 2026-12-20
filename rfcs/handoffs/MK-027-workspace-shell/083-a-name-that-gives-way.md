# Task 083 — a name that gives way (D-35)

**RFCs:** MK-027 (the shell's top bar), with MK-041's density audit.
**Written:** 2026-12-21, architect. **Cycle:** C8 — the first of the two
deliberate pixel-movers. **This one re-baselines nothing by itself**, but it is
the first task all week where a default frame *may* legitimately change; read
the evidence section before you start.

## The defect

`shell/top_bar.rs:204-215` is one `row`: app label, workspace-name button,
chips, `Space::Fill`, then **Save all**, an optional Reload/Restart, and **Stop
server**. A row gives each child its intrinsic width; `Space::Fill` can absorb
slack but cannot create it. **The workspace name is the only unbounded element
in the bar** — it is user text drawn without truncation — so a long enough name
consumes the margin and pushes the right-hand buttons off the edge.

Task 041's audit measured ~120–130 logical px of spare at 880×700 in both
locales, of which the third button costs ~75–85. **Latent, found by reading and
measuring, never by execution** — like D-9, D-10 and D-11 before it.

**Task 082 has since made the worst case exact**: 880×700 is now the enforced
floor (`MIN_SIZE`), so "narrowest the window can be" is a number rather than a
guess.

## Do

1. **The workspace name is what gives way.** Bound it so that no control can
   leave the bar at the enforced floor, in either locale. Nothing else in the
   row may shrink: the buttons are fixed affordances and the chips are status.
2. **A cut name must look cut.** An ellipsis, not a silent clip — the house
   already does this where it drops content (`bottom_drawer.rs:401` says how
   many it left out rather than quietly showing three). A user who cannot tell
   their workspace name was shortened has been lied to in miniature.
3. **The full name stays reachable.** It is in the workspace menu
   (`workspace_menu.rs:54`) — **verify that before you rely on it**, and if it
   is not, say so rather than assuming the user has somewhere to look.
4. **The budget must be fair across locales.** A Japanese name must not be cut
   at roughly twice the drawn width of an English one, which is what a naive
   `chars().take(n)` does. How you achieve that is yours: a local helper with
   its own test, or a dependency if you can justify one in the request. **Do not
   add a dependency silently.**
5. **The number carries its source**, as `MIN_SIZE` does: a comment saying what
   was measured, at what width, to arrive at it.

## Do not

- Do not shrink, wrap or re-order the buttons or chips, and do not move the
  Reload/Restart button out of the bar.
- Do not touch `mock::` fixtures to get a long name — create one through the
  wizard, which is what a user does.
- Do not change the workspace menu.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **The capture the register has been waiting for**, and the reason this row
   says "capture a long name first rather than trusting the arithmetic":
   a workspace **created through the wizard with a long name**, both locales,
   **at 880×700** — the floor, the worst case — showing every button still
   inside the bar and the name visibly cut. The rig can type a name; that is the
   honest path to one.
3. A second pair at 1280×720, so I can see the same name at the launch size.
4. **The six default frames**: they must not move. The mock's own names are
   short, so nothing in the default set should reach the bound. **If one moves,
   stop and tell me** — it would mean the bound is tighter than the fixtures,
   and that is a different conversation, not a re-baselining.
5. Tests: a name under the bound is drawn whole; one over it is cut and ends
   with the ellipsis; the cut point is the same drawn width in both locales
   (whatever your rule, assert it); the full name is still in the menu.
6. Mutations: the bound removed; the ellipsis dropped; the bound applied to a
   button instead of the name; a Japanese name cut by `chars()` count.
