# Task 093 — a test that only passes here (D-89)

**RFC:** MK-023. **Written:** 2026-12-28, architect. **Cycle:** C8.
Review: `.git-exclude/reviewed/2026-12-28-task092-review.md`.
**Do this first and alone. origin's macOS leg has been red since `918d18d` and
four commits have landed on top of it.** That I did not read 089's CI is mine.

## The defect

`app::tests_d75_key_presses::the_drawer_can_be_open_while_leaving_so_the_fix_is_user_facing_for_it`
builds its Ctrl+K event with a hard-coded `Modifiers::CTRL` and
`.expect("Ctrl+K is the palette")`. **The product is right.**
`accelerator.rs:56-57` makes the primary modifier **⌘ on macOS, Ctrl
elsewhere**, so on macOS that event is not an accelerator,
`global_key_message` returns `None`, and the test panics. Every other leg is
green; 694 pass, 1 fails.

## Do

1. **Do not fix it by sending ⌘ on macOS.** That makes the leg green without
   making the branch reachable, and leaves us with a test that still only
   exercises whichever platform happens to run it.
2. **Take the pattern the module already chose.** `primary_modifier`'s doc
   comment says it is *"parameterized by `Platform` instead of `cfg!` so both
   branches are reachable from tests on any host"* — the press-the-keys path
   never got that parameter. **Give it one**, and assert **both branches from
   one host**: Ctrl+K opens the palette as `Platform::Other`, ⌘K opens it as
   `Platform::MacOs`, and each does *not* on the other.
3. **Sweep for the same hole.** One `Modifiers::CTRL` in `key_presses.rs` and
   sixteen across the tree: say which of the others go through an accelerator
   and would fail off Linux, and fix those too or say why they cannot.
4. Gate, commit, push. **Then read CI and do not accept it until all six legs
   are green** — a leg that comes back **cancelled with `steps = 0`** is the
   starved queue: re-run it (`gh run rerun <id> --failed`) and gate on the
   re-run. **`4194ef1` and `dd8eb8c` were left in exactly that state; re-run
   them too, or say they are now moot because later commits cover the same
   tree.** Do not use `gh run watch`.

## Evidence I will check

- The new assertions failing when the platform parameter is inverted — a
  mutation, since a platform test that passes both ways proves nothing.
- Six green legs on the fixing commit, named by run id.
- Your answer on the other fifteen hard-coded modifiers.

## Do not

- Do not touch the rig, the baselines, task 091's three files, or D-90/D-91.
