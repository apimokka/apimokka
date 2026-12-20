# Task 082 — the window has a size of its own (D-58)

**RFC:** MK-056, touching `crates/app/src/main.rs`.
**Written:** 2026-12-21, architect. **Cycle:** C8.
**This row was registered as a decision rather than a defect, and the decision
was mine to make. Here it is.**

## What the tree does now

`window_settings()` (added by task 067 for the Linux application id) returns
`iced::window::Settings::default()`, and iced 0.14's default is
**1024×768, `min_size: None`** (`iced_core/src/window/settings.rs:106`). So the
application does have a launch size — it is simply iced's, a 4:3 geometry that
matches neither our evidence nor any current display, and that nobody here
chose.

The consequence is in the register: having no size of our own, L2 captures take
theirs from a nested compositor and the owner's run sheet resizes the running
window afterwards, which the project's own GUI rules warn against on a shared
desktop.

## The decision

1. **`size: 1280×720`.** Not invented: `project-instructions-gui-common.md`
   names *"a fixed window size (1280×720 unless a test needs another)"*, and it
   is the geometry of **every frame this programme has graded**. A participant's
   first sight of the application should be the thing we have been reviewing.
2. **`min_size: Some(880×700)`.** Also not invented: that is the geometry task
   041's bounded audit measured, finding ~120–130 logical px of slack in both
   locales. Below it the top bar's arithmetic is simply unmeasured, so the floor
   is where our evidence stops rather than where someone's taste starts.
3. **Everything else stays iced's default.** Not maximised, not fullscreen, no
   imposed position — the window manager places windows, not us — and
   **`resizable` stays true**. A fixed launch size is a starting point, not a
   cage.

**`min_size` does not fix D-35** and must not be described as doing so. A long
workspace name still consumes the top bar's slack at any width; the floor only
bounds the space in which the audit's numbers hold. D-35 stays open.

## Do

4. Set the three values in `window_settings()`, each with a comment naming
   **where the number comes from** — the rules file for 1280×720, task 041's
   audit for 880×700 — so the next reader does not have to ask whether they were
   chosen or inherited.
5. **Pin them in a test**, as `app_id.rs` pins the desktop-file assertions: the
   size, the minimum, and that `resizable` is still true. A number nobody can
   change silently.

## Do not

- Do not touch the nested compositor's config, `UX_*` geometry, or anything in
  `scripts/ux/`. The rig sizes its compositor; that decision (MK-056 §3) stands
  and is independent of this one.
- Do not set `max_size`, `position`, `maximized` or `resizable: false`.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **The six default frames must not move.** Under the nested niri the window is
   tiled at `proportion 1.0`, so the compositor's size should override the
   application's and nothing should change. **If a frame does move, stop and
   tell me rather than re-baselining**: it would mean the rig's geometry has
   been coming from somewhere other than we believe, and that is worth more
   than this task.
3. One sentence in the request saying what the application's own window measures
   when launched **outside** the rig, if you can see it without disturbing a
   shared desktop — `niri msg windows` reports a size without touching anything.
   If that cannot be done cleanly, say so and skip it; do not resize anything to
   find out.
