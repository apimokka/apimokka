# RFC MK-056 layer L2 — scripted GUI verification

Scripts here drive the live `apimokka` GUI to produce repeatable evidence
for the mechanical parts of M6. They require an actual display and cannot
run in the canonical gate — kept separate from `scripts/check-*.sh` and
never wired into `scripts/check-release-gates.sh`.

**Prerequisites** (each missing one is a refusal before anything is launched, naming it):

- always, checked when `lib.sh` loads: `niri`, `jq`, `wtype`, `file`, `sha256sum`, `md5sum`,
  `python3`; a display with niri running, and a built `target/debug/apimokka` (`ux_build_app`);
- `walkthrough.sh`: `xdotool` (the X11 path), and **Pillow** (`python3 -m pip install Pillow`):
  `serve` refuses without it (task 118) because it records whether each action visibly changed
  the screen and the frame comparator needs it. The other entry points run without Pillow and
  warn once that a blinking caret will not be tolerated;
- the pointer shield (on by default, `UX_POINTER_SHIELD=0` is the escape): `wayland-scanner`,
  `gcc`, `pkg-config` and the `wayland-client` development files;
- `walkthrough.sh aim`: `magick`.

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

**The machine's load is recorded, and warned about (task 092).** Before anything launches, `ux_machine_guard`
reads the 1-minute load average, GPU busy percent and the number of processes
holding the render node, records all three in the run's `-MACHINE.env` and
manifest, and **warns above a line of 8.0** — it no longer refuses (task 092).
Before the waits existed, load made the scripted keystrokes outrun the repaint
and land on the wrong control: on 2026-12-19 that cost seven runs (failures at
**15.0–15.8**, a pass at **2.87**). The waits now prevent that by deadline and
loud death, and the evidence is against the line as a gate: both failures task 090
found were at loads 4–8, under it, and the guard blocked every run that could
have shown the rig failing above it. **Quote the load in review requests**; it
is printed in the run header and recorded in `-MACHINE.env`. **A build or gate
you ran yourself counts towards the load**: after a full gate this machine read
24.7, so the order is still gate, let it settle, then rig.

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
`lib.sh`'s `ux_capture`, which deletes the target first and polls for the
file to exist and for two consecutive size reads to agree. Every KEY goes
through `app-nav.sh`'s `ux_app_step`, which sends it and then **waits for a
state** (`ux_await_frame`), never for a duration (task 090; see "What a wait
can and cannot see" below). A deliverable frame is taken with
`ux_evidence_capture`, which must reproduce the frame the last wait settled
on or the run stops. Three capture attempts were lost to the unguarded version of this in task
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
  `<name>-MACHINE.env` (and into the frame manifest), and **warns** above a
  load of 8.0 with the numbers (`MACHINE_VERDICT=warning`); it never refuses
  (task 092). The line is a guess from two data points taken before the waits
  existed, on a 32-core machine. It does **not** wait for the machine to quiet
  down and does not retry. `UX_IGNORE_LOAD` no longer exists. Your own build or
  test run counts towards the load: let it finish before you start the rig.
- **A run that wrote no frame is not a repeat** (task 092). The repeat limit
  stops captures being redone until they look right; a start that died before
  its first deliverable produced nothing to redo, so `run-configuration.sh`
  removes that run's ledger line on exit (`ux_forget_empty_capture_set`). A run
  that wrote even one frame stays counted.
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
- **`walkthrough.sh` waits on states, not durations (task 117, D-86).** It had been
  the one driver task 090 never reached: a pause after every action, after the
  window appeared and after the warm-up key. Now: after an action, `take_frame`
  first waits (`ux_await_effect`, at most `UX_EFFECT_WINDOW`, 1.5 s) for the frame to
  **leave the previous step's**, so its stillness check cannot settle on the screen
  from before the action; before the first frame it waits for the application's first
  frame to hold still and for the X window to reach the output's size. `steps.tsv`
  has a seventh column, `effect`: `seen`, `none-seen-in-1.5s` (the application
  showed nothing in that time, which is **not** the same as "the action did
  nothing"), or `unknown-no-comparator` or `unknown-no-previous-frame` (the frame comparator could not
  look, or there was nothing to compare with: **never `seen`**, task 118), or `n/a` (the
  launch frame; `frame`). `serve` refuses to start without Pillow, which the comparator needs,
  so `unknown-no-comparator` should not occur in a sitting; the column says so if it does. The stillness signal itself is
  unchanged and keeps D-96's weakness: a late repaint after the frame has held still
  is invisible from outside. The self-test pins that the file has no `sleep` outside
  a loop and that its five poll intervals are exactly those reviewed.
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
  --name combo1 --width <floor-w> --height <floor-h> --mode guided --locale ja \
  --theme light \
  --out-dir .git-exclude/release-evidence/<date>-task037-m6-l2-mandatory/combo1-japanese-<floor-w>x<floor-h>
# <floor-w> <floor-h> is the application's window floor (`MIN_SIZE` in crates/app/src/main.rs);
# `bash -c 'source scripts/ux/lib.sh; ux_app_min_size'` prints it, and run-mandatory-combinations.sh
# reads it the same way. It is not typed out here because a typed copy went stale (task 119, D-77).
```

Screenshot filenames are derived from `--name` and the step
(`<name>-00-launch.png`, `<name>-01-routes.png`, …), so a re-run after a
fix can be diffed image-by-image against the original run without
renaming anything by hand. Checkpoint frames used only to verify a drive
step landed go to `_checkpoints/` under the same `--out-dir` and are not
themselves evidence.

## What a wait can and cannot see (task 090)

`sleep 0.3` is not a synchronisation, and until task 090 every key in this
directory was followed by one. A fixed pause is too short exactly when the
machine is slow or the window is hidden (task 088: the same six frames, one of
them the *Create-workspace wizard where Routes belongs*), and too long the rest
of the time. The rig now sends ONE key (or one character) and waits for what
the application then *looks like*:

- `ux_await_frame` polls screenshots until the frame is not the screen the last
  wait settled on **and** has held still for `UX_SETTLE_POLLS` (3) polls. A
  deadline (`UX_WAIT_DEADLINE`, 15 s) is the only time in it, and it is a
  deadline, not a pause: a state that arrives is taken at once.
- Past the deadline the run stops, **names the state it waited for and what it
  saw instead, deletes the checkpoint, and captures nothing.** It never
  replays a key (a late key doubled by a replay once ran a freshly opened Test
  Rule), and it does not try to tell a lost key from a slow application: both
  are "the frame has not moved".
- Typing is one character per wait, so a dropped character is a death naming
  *which* one (D-82), not a silently shorter search string.
- The deliverable capture (`ux_evidence_capture`) must show the same screen the
  last wait settled on. A frame that moved after "holding still" is deleted.
- One non-pixel signal exists: the window title is `<workspace> — apimokka`
  only once a workspace is open (`ux_await_title`). It checks the one step the
  pixels cannot name — that the workspace is *the open one* — and is used after
  opening a workspace and after creating one.
- A session that is **locked** is refused before anything is launched
  (`ux_assert_session_unlocked`): niri answers layout actions with exit 0 and
  ignores them, which showed up as "the three actions returned 0" and said
  nothing about why.

**What the pixels cannot see, stated plainly:**

1. **A change to the wrong state.** The wait knows the frame moved and settled,
   not that it moved to the state the next step needs. A key that took effect
   but landed somewhere else looks like success. What prevents it is order:
   each key is sent only after the previous one's effect settled, and nothing
   is replayed, so keys cannot arrive out of step — but a dropped key whose
   absence *also* changes the frame would pass. The checkpoint PNGs are there
   for a person to look at; the six MD5s are the check that matters.
2. **A caret.** iced blinks the caret of a focused text field (a 1 x 21 px
   column), so the whole-frame hash alternates between two values with nothing
   having happened. "The same screen" is therefore not byte equality but
   *identical, or differing only inside a caret-shaped box* (`frame-probe.py diff`, whose bounds are in
   **logical** pixels times the **nested** output's scale: at 1.2 at most 2 wide and 16 to 48 tall, at the
   200% combination's 2.4 at most 4 wide and 32 to 96 tall; the scale is read back from the nested
   compositor by `ux_expect_requested_geometry` into `UX_NESTED_SCALE`, is never the host's, and an
   unread one is a death and not a default, task 123 / D-110. Task 122 died here: the bounds were physical
   pixels, right at 1.2 and nowhere else),
   needs Pillow; without it a focused text field never "holds still" and the
   run says so). A real change confined to a box that small is invisible to the
   wait. Deliverable frames with a focused text field are not byte-reproducible
   for the same reason; none of the six defaults has one.
3. **Holding still is not being done.** An intermediate state that lasts longer
   than three polls (about a second) is taken as the settled one. Task 083
   found one (the new workspace's notice over the old top bar); the title wait
   covers that single case, nothing covers the rest.
4. **Key-up.** `wtype -k` sends a press and a release and returns once the
   *nested compositor* has the requests; its exit status says nothing about
   whether the *application* saw either. Task 087 saw a lost release under
   load: the application then received 25 Hz repeats with nobody holding the
   key. **The general path has no key-up signal.** Everything that writes a
   frame of record (`ux_app_step` and what    sits on it) keeps no wire log
   and reads no key state. The diagnostic does    read it, narrowly:
   `key-stress.sh` only, from the application's own wire    log, after the
   fact, and only under `UX_APP_WAYLAND_DEBUG=1` (see the    key-repeat
   section below for what it does with it). A lost release of an    *ordinary*
   key now has no visible consequence, and needs none: since task    103 every
   nested compositor runs `repeat-rate 0`, so winit arms no timer, a    key it
   believes is still down does nothing, and Tab, Return and the arrows    act
   on the press. The hazard was removed, not detected, and a lost release
   can still happen (D-82 is open). **A lost release of a modifier is not
   harmless:** the compositor computes modifier state itself and keeps sending
   `mods_depressed` with the bit set, so every later key is the shifted one,
   and the rig's only signal for that is item 1's blind spot, a change to the
   wrong state. Task 102's host log carried keycode 125 (`KEY_LEFTMETA`)
   pressed twice and released zero times, which is why that run counted 252
   presses and 250 releases without having lost anything. This changes what
   can be claimed about every key-driven capture: *the key took effect*, never
   *the key was released*.
5. **Stale frames, hidden windows (D-88).** A hidden window's nested compositor
   serves *stale* frames — the screenshot after a key still shows the previous
   state for a while, 0.3 s in one measurement and at least three polls in
   another (task 090: `open-5-first-card.png` was byte-identical to the earlier
   `open-3-create.png`, Return then opened the Create wizard). Once staleness
   outlasts the stillness window **no pixel signal can tell a stale frame from a
   settled one.** Two hidden attempts, two different loud deaths, and the six
   defaults were not reproduced hidden. So **`UX_HOST_HIDE=1` is opt-in and not
   for evidence** (a rule, not a default); making it usable needs a signal that
   is not a pixel (a presentation or frame-callback timestamp from the nested
   compositor), which has not been started. The deadline still makes it fail
   loudly rather than record a wrong frame.
6. **A narrow glyph and the caret.** A typed `l` is a 2 x 14 stem; the caret is
   1-2 x 21 (both at scale 1.2; double them at 2.4: 4 x 28 against 2-4 x 42). With a width-only tolerance the wait never saw the `l` arrive
   (deterministic, character 16 of "test current rule"). The rule is width at
   most 2 **and** height 16-48, **all three scaled** (a width-only scaling at 2.4 would take the 4 x 28 stem for a caret). Still invisible: a glyph column that thin and
   that tall (`|`), and a caret in a field with a line shorter than 16 px, which
   would count as a change.
7. **Software rendering.** The software renderer keeps its `UX_CAPTURE_SETTLE`
   sleep before each screenshot, the one remaining fixed delay in the capture
   path, because its stale-damage ghosts are not distinguishable from a state
   by hash.

## The window the rig runs in (tasks 092, 101)

**The window's state (task 092, default since task 101).** The container window
is *tiled* by default (D-97): the owner asked for a static window, and tiled now
reproduces all six baseline frames byte-for-byte with the pointer controlled
(runs `d99a`, `d99b`, `d100a`, `d100b`). niri's `set-window-height --id` does
take effect on a lone tiled window (measured: tiled 1280x720, and 1280x700,
1280x600), and the same read-back guards it (`ux_assert_host_tiled_size`: dies
naming both sizes, captures nothing). `UX_HOST_WINDOW=floating` is the escape:
task 086's read-back, untouched, kept for `UX_HOST_HIDE=1` (an opt-in on top of
an opt-in: it needs the floating window, so it needs `UX_HOST_WINDOW=floating`
as well) and so the 086 guard stays exercised. An unknown value is refused. The
`02-settings` difference that once kept tiled from being the default was the
host pointer over the nested window (task 099), not the window's state.

## Key repeat, and what the manifest's line is worth (task 103, D-96; task 106)

**One keystroke is one keystroke (task 103, D-96).** All five anomalies of task
097's probe run were a Tab that stayed down past the compositor's repeat
delay (`wl_keyboard#N.repeat_info(25, 600)`; the rig's own deaths of tasks 096 and 101
left the same frames but were never timed, so the same mechanism explains them and is
not yet shown for them). winit then synthesises repeats on a
**client-side timer, so they never appear on the wire**, iced carries `repeat: true`
through, and the application treats each repeated Tab as a fresh `TabPressed`
(`Enter` filters `repeat`; Tab deliberately does not, task 089). One rig keystroke
moved the cursor `1 + repeats` stops; those five holds were 653–1000 ms, and the
longest clean hold in the run was 583 ms. The rig sends discrete
keystrokes and never intends a hold, so **every nested compositor is configured
with `repeat-rate 0`** (`ux_nested_disable_key_repeat`, appended by each script that
writes a config): niri then advertises `repeat_info(0, …)`, winit reads
`RepeatInfo::Disable` and arms no timer. `ux_start_nested_compositor` refuses a
config without it, so a new script cannot forget. The manifest's "Key repeat at
capture" section is read back from the config actually used
(`ux_key_repeat_provenance`) and says `not recorded by this entry point` where an
entry point passes nothing. The second layer is `key-stress.sh` only (task 104): it
reads the advertised `repeat_info` once, from the application's wire log, and, if
repeat is ever on, waits the delay plus 100 ms after each Tab and **stops before any
frame is captured** on a key that was released after at least the delay **or is still
down at it** (a floor: time since the press, a lower bound, reported as one) **or has
no press in the log at all** (an unaccounted keystroke: the application had not yet
read it, which happened 1.6 s after the send in two of task 097's five anomalies). A
key down but below the delay, or not yet seen, is asked about again for 2 s and then
stops the run as undecided. A key still down has to count because at the moment a
probe looks, the release of a hold that matters has not arrived yet. The general path
(`ux_app_step`) has no wire log and relies on the config. Whether Tab should filter
`repeat` in the product is a design question and is not the rig's.

**What the manifest's key-repeat line is evidence of (task 106).** It states what the
*config* does, like the manifest's pointer section states what the shield's own log
shows, but the two are not the same standard. `repeat-rate 0` being in the config is
**checked** (the order check, and the refusal in `ux_start_nested_compositor`). That
niri turns it into `repeat_info(0, …)` and winit into `RepeatInfo::Disable` is
**derived**: shown once, in task 103's `d103a` run, and not re-observed per run. So
the line means *the config disables key repeat*, not *the application was told repeat
is off*. **Carried to the next evidence run, whatever it is for:** set
`UX_APP_WAYLAND_DEBUG=1`, keep the log, and report the wall-time delta against
`d103a`; if the cost is negligible, the manifest gains the last `repeat_info` the
application actually received and the derivation becomes an observation. No run is
spent on it.

## When a run started, how long it took, and where a typed character was lost (task 110, D-82)

**Timing is a record, not a budget.** Every run writes `<name>-TIMING.txt` (a
walkthrough, `TIMING.txt`), and the manifest copies it in as "Timing": start and end
in UTC, elapsed seconds, and whether the application's wire log was on (the value of
`UX_APP_WAYLAND_DEBUG`). Start is taken before the application launches, end after
the last frame is kept. It is **passed in, not read from the clock by
`manifest.sh`**, so the manifest stays byte-reproducible; an entry point that passes
nothing is recorded as *not recorded by this entry point*, never as a zero. Nothing
compares the number with anything: no budget, no warning, no refusal. It is what
makes the carried wall-time comparison against `d103a` possible at all (until now no
run kept a time); that comparison is still to be reported by the next evidence run,
and the manifest does **not** yet gain the application's `repeat_info`.

**When the wait for a typed character ends because the frame never left, the death
says where the character was lost, when it can.** `ux_app_type_text` already names
*which* character was dropped. If the application kept a wire log
(`UX_APP_WAYLAND_DEBUG=1` with `UX_APP_STDERR=<file>`, neither turned on by the rig),
the death also reads that log's bytes since the character was sent: **no key press in
them** means the application never received it, so the loss is upstream (`wtype` or
the nested compositor); **a key press in them** means it received it and did not show
it, so the loss is its own input handling and the palette is where to look. **With no
log it says that it does not know and nothing else**; it does not guess from the
frame. At any *other* death in that stretch (a screenshot that failed, a frame that
never held still) it prints the count and stops: the conclusion is written for one
death only, which `ux_await_frame` marks with `UX_DIE_KIND`, so it is not guessed
from the message's wording. What is *checked*: the reading is of the application's
own log, by byte window. What is *derived*: that a press in the log means the
application processed it (the log is what it received from the wire, not what it did
with it). The reading is attached to the death and does not soften it; the run still
ends there.

## key-stress.sh is a diagnostic, not an entry point (task 097)

**A diagnostic, not an entry point (task 097, D-96).** `key-stress.sh` presses Tab
around the Dashboard's four-stop cycle and, after each press, classifies the frame
against the four known states (`key-stress.py`), brackets the press in the application's
own `WAYLAND_DEBUG=client` log (`UX_APP_STDERR` keeps the application's stderr), and
captures again 3 s later with no input. It makes no frame of record, uses fixed waits on
purpose (it measures; it does not drive), and defaults to the shield off, tiled. Its
output is never a reference.

## The pointer, and the shield that holds it (tasks 099, 100; D-90, D-91)

**The pointer (task 099, D-90 / D-91).** The host's pointer reaches the nested
compositor, and so the application, wherever the owner's mouse rests; a frame
could therefore depend on a control hovered by it (tiled, `02-settings` once
came back with the Language pick_list's border painted by iced's hover style).
The pointer shield (**the default since task 100**; `UX_POINTER_SHIELD=0` is the
escape, and the frames are then not evidence-grade) maps a
fully transparent overlay-layer surface over the whole nested output *before*
the application starts (`pointer-shield/pointer-shield.c`, built per run with
`wayland-scanner` and `gcc`; the layer-shell and xdg-shell XML are vendored
beside it with their licences). It is topmost, so it takes pointer focus and the
application never gets an enter or a motion; it asks for no keyboard focus, so
`wtype` still types into the application, and a window screenshot does not
include layers. It is also an **instrument**: its log (`_pointer-shield.log`)
records `pointer-enter X Y` when the host's pointer is over the window. A frame
that matches its baseline proves nothing about the pointer unless that log shows
an enter. `pointer-shield-proof.sh` is the A/B in one run (shield up, Settings
scrolled so a text input is under the pointer; shield down): it exits 0 only if
the region under the pointer is still with the shield up *and* changes with it
down, and 3 (not discriminating) if the pointer was never over the window. Its
fixed waits (1 s, 1.5 s) are not in the drive path and cannot produce a false
pass: a wait too short gives a FAIL, never a PASS.

**The manifest says what the pointer was** (task 100): `<name>-MANIFEST.md` has a
"Pointer at capture" section, from `<name>-POINTER.txt`: with the shield, its own
`pointer-enter X Y` and `summary` lines (or, if it saw none, *no pointer-enter:
the host pointer was not over the window*, which is a fact and not a failure: the
owner's mouse was elsewhere); with `UX_POINTER_SHIELD=0`, `pointer: uncontrolled
(UX_POINTER_SHIELD=0)`; from an entry point that does not pass it,
`not recorded by this entry point (uncontrolled)`, never a silent gap. A shield
that cannot be built or does not map **kills the run**, naming the escape: an
unshielded run must not be mistakable for a shielded one.

**The shield swallows pointer buttons as well as motion.** No rig step clicks
(keyboard only, through `wtype`, which the shield does not touch because it asks
for no keyboard focus). **For a Wayland-path rig step that clicks** (a
virtual-pointer click goes through the nested compositor's focus, so it would hit the
overlay), **stop the shield first** (`ux_stop_pointer_shield`). **The X11
`walkthrough.sh` is a different path:** its clicks are `xdotool` events on the
nested X server (XWayland), never a Wayland pointer, so they never pass through the
layer surface and the shield neither can nor should stop them — it clicks today
with the shield up (task 101 evidence: the frame changed). The manifest's pointer
line means *the host pointer did not reach the application*; the rig's own
synthetic input is deliberate and is recorded in `steps.tsv`, not what that line
is about.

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
- **Below-the-fold surfaces: use the application's own scroll.**
  `--walk-conditions` (Expert, `--rule 2`) Tabs the region cursor through the
  rule editor (`ux_app_tab_times`); `App::scroll_snap_target` scrolls the WHEN
  column to the cursor, so the header and body value fields can be captured at
  the mandated floor (the application's `MIN_SIZE`) — the same keyboard path a participant has.
