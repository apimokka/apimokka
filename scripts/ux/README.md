# RFC MK-056 layer L2 — scripted GUI verification

Scripts here drive the live `apimokka` GUI to produce repeatable evidence
for the mechanical parts of M6. They require an actual display and cannot
run in the canonical gate — kept separate from `scripts/check-*.sh` and
never wired into `scripts/check-release-gates.sh`.

**Compositor:** niri. **Geometry:** a *nested* niri instance (the winit
backend), sized and scaled **at launch, inside its own config** —
`default-column-width { proportion 1.0; }` and `animations { off }`, plus
an explicit output `scale` — never by floating or resizing the
*application's own* window after the fact
(`.git-exclude/rules/project-instructions-gui-common.md`'s own rule: doing
that to a running window on a shared desktop rearranges the layout and the
capture then exposes other sessions). What *is* floated and resized on the
host, by `lib.sh`'s own helpers, is the nested compositor's disposable
container window — never the application under test.

**The window must be the size the run asked for — and the rig reads that
back (task 086).** The three niri actions that place the container window
(`move-window-to-floating`, `set-window-width`, `set-window-height`) return 0
whether or not they did anything; once they left the window tiled at 1042×1144
and the rig wrote six frames at the wrong size whose MD5s looked like evidence.
Now `ux_host_float_and_resize` reads the host's geometry back (polling, because
the resize lands late on a busy machine) and dies unless the window is
*floating at exactly* the size asked for; `ux_expect_requested_geometry` then
checks the nested output against request × the host output's scale, before the
first frame; and `ux_capture` deletes and refuses any frame whose PNG is not that
size. The log carries the read-back (`host: read back — … floating at WxH`,
`geometry: … nested output read back …`). `rig-selftest.sh` section 5b shows each
refusal with no display.

**Hiding the window is opt-in, and off, because a hidden window does not paint
reliably (task 088).** The owner would rather not see the container window, so
`UX_HOST_HIDE=1` moves it, after the size is read back, to niri's trailing empty
workspace with `--focus false` (`ux_host_hide_window`: the owner's workspace and
focus are read before and after, and the size is asserted again). It works as a
move, but the application inside then misses or lags behind input: with the window
hidden the rig's six default frames aborted twice at the same palette step (and
once produced a frame of the wrong screen), where the same steps passed six times
visible. `scripts/ux/hidden-paint-proof.sh` is the measurement (`UX_HOST_HIDE=0` is
its visible control). Do not turn it on for evidence.

**The machine must be quiet.** Before anything launches, `ux_machine_guard`
reads the 1-minute load average, GPU busy percent and the number of processes
holding the render node, records all three in the run's `-MACHINE.env` and
manifest, and **refuses above a provisional line of 8.0** (`UX_IGNORE_LOAD=1`
overrides). Under load the scripted keystrokes outrun the repaint and land on
the wrong control: on 2026-12-19 that cost seven runs and produced six
plausible-looking wrong frames before anyone read `/proc/loadavg`. Evidence so
far: passes at **2.87** and **7.67**, failures at **15.0–15.8**. **A build or
gate you ran yourself counts towards the load** — after a full gate this machine
read 24.7, so the order is gate, let it settle, then rig.

**Input:** `wtype`, speaking `zwp_virtual_keyboard_manager_v1` against the
nested compositor's own socket — the only path that reaches apimokka's
native-Wayland surface at all. `xdotool` is not used anywhere in this
directory: it is structurally unable to see a native-Wayland window
(verified, recorded in `rfcs/accepted/MK-056-ux-acceptance-protocol.md`'s
own decision 3), and every one of MK-056 decision 7's four mandatory
combinations is a keyboard-only L2 check, so there is nothing here for a
pointer tool to do. `xdotool` remains this project's pointer-input route
*elsewhere* — the X11/XWayland backend, per the GUI evidence rules file
above — which is a different host configuration from the one these
scripts run against.

**Capture:** `niri msg action screenshot-window` returns *before* the PNG
is written. Every capture in this directory goes through
`lib.sh`'s `ux_capture`/`ux_capture_step`, which delete the target first,
poll for the file to exist and for two consecutive size reads to agree,
then — for a capture expected to differ from the one before it — compare
hashes and retry the drive step (not reinterpret the frame) on a match,
up to twice, before stopping the run rather than looping a third time.
Three capture attempts were lost to the unguarded version of this in task
035; the same discipline correctly told an input stall from a frozen
application in task 036.

## Where this sits: L2a (headless) before L2b (these scripts)

Layout properties — nothing clipped, every choice drawn, no label wrapping —
are asserted **headlessly** by `crates/app/src/app/headless_matrix.rs` on every
`cargo test`, across size × theme × locale × audience mode (task 043). Use these
scripts only for what needs human eyes or the real compositor, and when a
capture shows a problem the matrix missed, add the check to the matrix first.
The matrix forces the software renderer via `.cargo/config.toml` (`[env]`).

## Safety properties built into the rig (task 043 step 3)

- **The focus check is inside the key wrappers.** `ux_wtype_key`/`_text`/
  `_ctrl_key`/`_shift_key` call `ux_assert_focus` immediately before sending,
  against the instance registered with `ux_bind_instance <sock> <pid>`; with no
  instance bound they refuse to type.
- **Every directory the application could read is isolated.** The app is
  launched with throwaway `XDG_CONFIG/STATE/CACHE/DATA_HOME`; every run asserts
  from source that no production code touches files or the environment and
  logs what the isolated directories ended up holding (third-party caches only
  — Mesa, NVIDIA, RADV — kept out of the real home as a side benefit).
- **The nested window is chosen by pid**, never "the first window".
- **The backend is a recorded, measured field** (`Backend` in `RESULTS.md`):
  native Wayland iff the nested window carries the application's own pid.
- **The repeat limit is a ledger outside the evidence directories**
  (`.git-exclude/release-evidence/.capture-runs`): the second run of the same
  `<out-dir>|<name>` prints a notice (say so in the review request); the third
  is refused until `UX_RERUN_APPROVED='<who/why>'` records the architect's OK.
- **The CPU and heat budget** (project owner, 2026-12-03): every capture entry
  point builds first through `ux_build_app`, which takes `CARGO_BUILD_JOBS`
  with the release gate's default (8). Raise it per invocation, never in the
  script.
- **The rig measures the machine before it launches anything** (task 072).
  `ux_machine_guard` reads the 1-minute load average, the GPU busy percent
  (`unknown` where the machine has no `gpu_busy_percent`, never zero) and the
  number of processes holding the render node, writes them to
  `<name>-MACHINE.env` (and into the frame manifest) **whether the run goes
  ahead or not**, and refuses above a load of 8.0 with the numbers in the
  message. The line is **provisional**: a guess from two data points (seven
  runs failed at 15.0-15.8, one passed at 2.87), on a 32-core machine, so it is
  about competing work, not cores; the records are there so it can be set from
  evidence. It does **not** wait for the machine to quiet down, and does not
  retry: it refuses, says the number, and exits. `UX_IGNORE_LOAD=1` runs anyway
  and the record says `overridden`. The refusal comes before the repeat-limit
  ledger, so a refused run is not a run of the set. Your own build or test run
  counts: let it finish before you start the rig.
- `rig-selftest.sh` (no display needed, in the release gate) proves each of
  these refuses what it should. It stubs `niri` and `wtype`, so it runs on a
  CI runner and can never reach a real session.

## Layout

- **`lib.sh`** — generic rig primitives: nested-compositor lifecycle,
  `wtype` wrappers, the capture-with-proof discipline, measured-geometry
  readers, and a focus assertion (`ux_assert_focus`, run before every
  drive step — the GUI evidence rules' own requirement that `wtype` types
  into whatever holds focus, not into a window you merely chose).
- **`app-nav.sh`** — apimokka-specific navigation built on `lib.sh`: select
  an audience mode at the picker, open the mock's default workspace, run
  a command-palette row, set the theme or locale, open Settings or the
  save-diff drawer, show the region cursor. Every state-changing function
  captures a checkpoint frame after acting and retries on a dropped key
  before returning — "assert, then continue" (GUI evidence rules).
- **`run-configuration.sh`** — runs one configuration end to end: starts
  the nested rig at the requested size/scale, launches apimokka, drives it
  to the requested mode/locale/theme, captures the Routes workbench,
  Settings, and the save-diff drawer, tears down, and writes a
  `<name>-RESULTS.md` with the **measured** geometry (nested output's own
  report, cross-checked against the PNG's own physical size) and the
  renderer in use (`/proc/<pid>/fd`'s open `/dev/dri/render*` descriptors
  for `wgpu`; their absence means iced's `tiny-skia` software fallback).
- **`run-mandatory-combinations.sh`** — runs MK-056 decision 7's four
  mandatory combinations with their specific parameters, including
  combination 3's temporary host-output-mode switch (see the script's own
  header for why 200% scale needs it, and that the switch is restored and
  the restore verified, not merely assumed).
- **`manifest.sh`** (+ `manifest-selftest.sh`, `frame-probe.py`) — frame
  integrity, run by `run-configuration.sh` after every capture set: writes
  each kept frame's name, MD5 and measured ground pixel, and **fails the run**
  if two kept frames are byte-identical or a frame's ground contradicts the
  requested theme. Closes the class of trap where the rig proved a file
  existed but never that it was this run's frame of this state (async
  screenshot write, geometry taken from the request, stale files in the
  output directory). `manifest-selftest.sh` needs no display and checks that
  a duplicated frame, a wrong-theme frame and a missing frame each fail.
- **`probe.sh`** — a rig smoke test: start a small nested compositor,
  launch the app, send one Tab, assert the two captures around it differ.
  Run this once on a new host before trusting a real run.
- **`discover-tab-order.sh`** — for a screen `app-nav.sh` does not yet
  cover: sends one Tab at a time from first launch and captures after
  each, so a human can read the images and hand-write the next navigation
  helper from what Tab index reaches what control. Produces evidence for a
  decision; it does not assert pass or fail itself.

## L2c — `walkthrough.sh`, the unprimed walkthrough's driver (task 044)

One application instance held open while a subject outside this tree chooses
one action at a time: `serve` (in the background), then `key` / `type` /
`click` / `scroll`, each capturing the frame that follows, then `stop`
(manifests, teardown). It differs from the rest of this directory in one way
that matters:

- **Backend: X11 (XWayland), input by `xdotool` for keys and pointer.** A
  stranger clicks, and this is the GUI rules' pointer route. `wtype` does not
  reach an X11 client (probed 2026-12-04). **Its frames are X11 evidence — do
  not compare them with Wayland frames.**
- The focus check is inside the one input function: the nested compositor's
  focused window **id** (niri reports the X bridge's pid) and X's own input
  focus, before every input. `rig-selftest.sh` proves it refuses.
- The X server is named explicitly from the nested compositor's log, never
  inherited, so input cannot reach the host desktop.
- **The first injected key after launch is dropped** on this backend; `serve`
  sends one bare Shift before step 0.
- `aim <x> <y>` shows where a click would land, without clicking. Run it first:
  coordinates that miss the target the subject named are **method**, are not
  injected, and the same frame is re-sent (task 044 §4).
- Click coordinates are frame coordinates; `serve` fails if the X window and
  the PNG differ in size (task 022 found 30 rows of chrome between them).
- **An X11 client is not told the nested output's scale.** `serve` sets
  `WINIT_X11_SCALE_FACTOR`; without it the application lays out a window of the
  physical size and every size check above still passes. The 2026-12-04 run was
  made without it.
- Frames show no pointer, so the subject never sees what it is hovering.
- A frame byte-identical to an earlier one is not filed twice: `steps.tsv`
  names the frame of record. `tag` non-workspace frames `overlay` before
  `stop`, or the manifest compares their ground and fails.
- The handover directory (`/tmp/apimokka-l2c/frames`) gets frames named only
  by step number and is emptied by every `serve`.

**The subject** is `subject.sh` (`serve` in the background, `say`, `stop`): one
`claude -p` process per scenario, `--restricted --tools Read`, spoken to over
stdin and stdout because a restricted background session has no message inbox.
`rig-selftest.sh` fails if any isolation flag is dropped.

## Usage

Every script below builds the application itself first (capped, see above).

```sh
# once, on a new host:
bash scripts/ux/probe.sh

# the four mandatory combinations:
bash scripts/ux/run-mandatory-combinations.sh \
  .git-exclude/release-evidence/<date>-task037-m6-l2-mandatory

# the redo banner (task 073): add --redo-banner to a run of its own. It moves
# the first rule down and undoes it, leaving a redo and nothing to undo, and
# keeps <name>-09-redo-banner.png and, from the step before,
# <name>-10-undo-banner.png. Never the default set: the edit stays in the
# frames that follow.

# the Trace screen with recording off (task 076): --mode expert --trace-off, a
# run of its own. From Settings it Shift+Tabs to the Trace checkbox, Enters,
# goes to Trace through the palette, and keeps <name>-11-trace-off.png (with
# the checkbox frames beside it, so the switch is seen to be what changed).

# the Dashboard's pin toggles (task 080): add --dashboard. It is the last thing
# a run does: it closes the drawer, goes back through the workspace menu,
# keeps <name>-14-dashboard.png (the fixture's pin), Tabs to the first row's
# toggle (<name>-15-dashboard-pin-cursor.png), and pins the second row from
# the keyboard (<name>-16-dashboard-pinned.png). The default frames before it
# are untouched, so it can ride on a default-shaped run.

# a workspace with a long name (task 083): add --long-name "<text>". It is the
# last thing a run does: it closes the drawer, goes back to the Dashboard,
# creates a workspace with that name through the wizard (Tab to Create, Return,
# Tab to the Name field, type, Tab x5 to Create, Return — the fixtures are not
# touched), keeps the workspace menu (open on the new workspace, holding the full
# name) as <name>-18-long-name-menu.png and, once Escape has closed it, the Routes
# screen with the cut name in the top bar as <name>-17-long-name.png.
# Run it at the enforced minimum (--width 1040 --height 700 since task 084) and at
# 1280 x 720. Add --busy-bar (task 084) for the busiest bar the application can
# reach: the server started, a rule added and saved (Reload pending), another added
# (unsaved), kept as <name>-19-long-name-busy.png.

# one configuration, re-run after a fix:
bash scripts/ux/run-configuration.sh \
  --name combo1 --width 880 --height 700 --mode guided --locale ja \
  --theme light \
  --out-dir .git-exclude/release-evidence/<date>-task037-m6-l2-mandatory/combo1-japanese-880x700
```

Screenshot filenames are derived from `--name` and the step
(`<name>-00-launch.png`, `<name>-01-routes.png`, …), so a re-run after a
fix can be diffed image-by-image against the original run without
renaming anything by hand. Checkpoint frames used only to verify a drive
step landed go to `_checkpoints/` under the same `--out-dir` and are not
themselves evidence.

## Known limitations, stated rather than hidden

- **`--renderer software`** (iced's `tiny-skia`) exists only for when wgpu
  cannot run on the host. It slows every key and capture to match
  (`UX_PAUSE_SCALE`, `UX_CAPTURE_SETTLE`), is recorded and checked against the
  measured renderer, and is **not comparable evidence** against wgpu frames:
  it leaves stale-damage ghosts and progressively darkens panels, and under
  its lag a replayed retry can land on top of a key that merely arrived late
  (a Return replayed into a freshly opened dialog ran the test). Prefer wgpu.

- **The application is externally unobservable except for its window
  title.** There is no signal beyond `App::title()` that a script — or
  any assistive technology — can read. Which control has focus, whether a
  panel is clipped, whether contrast is adequate, are all pixels only.
  This is "iced 0.14 exposes no accessibility tree" seen from the
  scripting side, and belongs in the evidence as an inherited production
  requirement, not a quirk of this harness.
- **Pointer behaviour is not exercised here.** MK-056 decision 7's four
  mandatory combinations are all keyboard paths; this directory has no
  pointer-input client and does not need one for them.
- **`app-nav.sh`'s sequences assume a fresh launch, opening the mock's
  default workspace, with locale/theme at their own defaults (En, Light)
  beforehand.** Every driver here launches a new app instance per
  configuration for exactly this reason, rather than reusing one across
  configurations — state carried over from a previous run would make a
  navigation helper's own assumptions (what step N lands on) silently
  wrong.
- **Do not modify the application to make a check pass.** If a
  configuration cannot be driven or asserted as designed, that is a
  finding to report, not a reason to change `crates/app/src`.
- **No `XDG_*` isolation.** Confirmed at source (`crates/app/src`,
  `crates/model/src`): apimokka reads no `XDG_CONFIG_HOME`/
  `XDG_STATE_HOME` or any other environment-derived directory — every
  launch starts from the same hardcoded mock state regardless of the
  host's own configuration, so there is nothing to isolate.
- **`--show-cursor` is strict under every theme.** A Tab that leaves the
  frame unchanged is retried and then stops the run. (Under High Contrast the
  ring was once invisible — D-29, closed by task 038 — and the helper carried
  a `soft` mode for it; that branch was removed with D-36.)
- **Stability re-poll.** `ux_capture_step` no longer replays a key the first
  time a frame looks unchanged: it waits `UX_STABLE_WAIT` (default 1 s,
  scaled by `UX_PAUSE_SCALE`) and compares again, so a *late* key is told from
  a *lost* one (a replayed Return once ran a freshly opened Test Rule dialog).
- **Below-the-fold surfaces: use the application's own scroll.**
  `--walk-conditions` (Expert, `--rule 2`) Tabs the region cursor through the
  rule editor (`ux_app_tab_times`); `App::scroll_snap_target` scrolls the WHEN
  column to the cursor, so the header and body value fields can be captured at
  the mandated 880x700 — the same keyboard path a participant has.
