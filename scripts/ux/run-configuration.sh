#!/usr/bin/env bash
# RFC MK-056 layer L2 — run one configuration end to end: start a nested
# niri compositor sized and scaled for the configuration, launch apimokka
# inside it, drive it to the required audience mode / locale / theme,
# capture the application's primary surfaces, tear down, and print the
# measured geometry plus decision 7's recorded fields as KEY=value lines.
#
# Usage:
#   bash scripts/ux/run-configuration.sh \
#     --name <config-name> \
#     --width <host-logical-px> --height <host-logical-px> \
#     [--scale <nested-output-scale, default 1.2>] \
#
# --width/--height size the HOST container window (passed straight to
# ux_host_place_window) — NOT the resulting nested-logical window
# size, which also depends on --scale against this host's own baseline
# scale (host-logical = nested-logical × nested-scale ÷ host-scale). When
# --scale matches the host's own baseline the two are equal, which is why
# this went unnoticed until the 200%-scale combination (--scale 2.4
# against a 1.2 host) needed the caller to do that conversion explicitly
# — see scripts/ux/run-mandatory-combinations.sh's own combination 3
# comment for the worked numbers.
#     [--mode guided|expert (default guided)] \
#     [--locale en|ja (default en)] \
#     [--theme light|dark|hclight|hcdark (default light)] \
#     [--show-cursor (Tab once before each deliverable capture, so the
#        region-cursor ring is visible in it — combination 2's own need)] \
#     [--renderer wgpu|software (default wgpu; software forces iced's
#        tiny-skia, slows every key and capture to match it, and exists
#        only for when wgpu cannot run — the measured renderer is recorded
#        in RESULTS.md and must match this request, else the run fails)] \
#     [--rule N (0-based rule to open in the editor, default 0; 2 is the
#        rule with headers and body conditions)] \
#     [--walk-conditions (Expert, needs --rule 2: Tab the region cursor to the\n#        header value and a body value so the application's own scroll-snap\n#        brings them into view at any window height; 07/08 frames)] \
#     [--redo-banner (task 073: after the editor frame, move the rule down and
#        undo it, which leaves a redo pending and nothing to undo, and keep
#        the redo banner as <name>-09-redo-banner.png (and the Undo banner the
#        edit raised, one step earlier, as <name>-10-undo-banner.png). The edit stays in the
#        frames that follow, so this is a run of its own, never the default
#        set whose six frames are compared byte for byte.)] \
#     [--trace-off (task 076, needs --mode expert, where Settings shows the Trace
#        checkbox without a disclosure: on the Settings frame, Shift+Tab twice
#        reaches the last field, Enter switches trace recording off, and the
#        Trace screen is kept as <name>-11-trace-off.png. A run of its own,
#        never the default set: the switch stays off in the frames after.)] \
#     [--trace-paused (task 086, for task 077's second frame: recording stays ON. After the
#        Settings frame the Trace screen is opened, six Tabs reach Pause (three top-bar stops,
#        the tab bar, the filter, then Pause — `Region::order_for`), each verified by its own
#        checkpoint, Return presses it, and the screen is kept as <name>-17-trace-pause-focused.png
#        and <name>-18-trace-paused.png. A run of its own, never the default set. Not with
#        --trace-off, where Pause is not a stop.)] \
#     [--dashboard (task 080: after the drawer frame, return to the Dashboard through
#        the workspace menu and keep it as <name>-14-dashboard.png (the fixture's
#        pins), Tab x4 to the first row's pin toggle as -15-dashboard-pin-cursor.png,
#        and Down + Return pins the second row as -16-dashboard-pinned.png. The last
#        thing a run does, so the default frames are unaffected.)] \
#     [--long-name <text> (task 083: after the drawer frame, return to the Dashboard,
#        create a workspace NAMED <text> through the wizard (a user's own path; no
#        fixture is touched) and keep its Routes screen, with the top bar showing the
#        cut name, as <name>-17-long-name.png; the workspace menu, open on the new
#        workspace and holding the full name, is <name>-18-long-name-menu.png. The last thing a run does; run it
#        at the floor (the application's MIN_SIZE; `ux_app_min_size` prints it) and at 1280x720.)] \
#     [--busy-bar (task 084, needs --long-name: after the long-name frames, make the top
#        bar as busy as it can be - start the server, add a rule and save it so a
#        Reload is pending, add another so there are unsaved edits - and keep it as
#        <name>-19-long-name-busy.png. Run it at the floor, 1040 x 700.)] \
#     [--test-rule-overflow N (task 094, needs --mode expert --rule 2: add N header
#        conditions to the rule from the keyboard, open Test Rule, run it, walk the
#        cursor to Close and press it. The rule has three conditions: N=4 makes
#        seven, where the dialog at 1040 x 700 clips Close and Run to slivers;
#        N=5 makes eight, where neither is drawn at all (D-87). Frames
#        <name>-22 to <name>-25 (ran; the cursor on the result, task 098; paged up with Page Up; on Close; the dialog opened is <name>-05, byte-identical
#        to what a frame here would be; the editor after Close is the same as
#        before the dialog, so is not kept twice); the rest of the run then goes
#        on with the larger rule, so run it as its own set, never as a baseline.)] \
#     --out-dir <dir>
#
# Captures, under --out-dir:
#   <name>-00-launch.png    the mode picker, rest state
#   <name>-01-routes.png    the Routes workbench, workspace open
#   <name>-02-settings.png  Settings
#   <name>-04-editor.png    the rule editor (WHEN and RESPOND side by side),
#                           first rule of the first rule set selected
#   <name>-05-testrule.png  the Test Rule dialog over the editor
#   <name>-03-drawer.png    the save-diff drawer (the one dialog-equivalent
#                           surface every configuration can reach the same
#                           way — the mock's own default workspace is
#                           already dirty)
# plus a RESULTS.md carrying decision 7's nine fields and the measured
# geometry (never the geometry the commands requested), and a
# <name>-MANIFEST.md (manifest.sh): every kept frame's MD5 and ground pixel.
# The run FAILS if two kept frames are byte-identical or a frame's ground
# contradicts the requested theme.

set -uo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || {
    printf '[ux] ERROR: cannot determine script directory\n' >&2
    exit 2
}
repository_root=$(cd -- "$script_dir/../.." 2>/dev/null && pwd -P) || {
    printf '[ux] ERROR: cannot determine repository root\n' >&2
    exit 2
}
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"
# shellcheck source=scripts/ux/app-nav.sh
source "$script_dir/app-nav.sh"

name=
width=
height=
scale=1.2
mode=guided
locale=en
theme=light
show_cursor=no
renderer=wgpu
rule=0
walk_conditions=no
redo_banner=no
trace_off=no
trace_paused=no
dashboard=no
long_name=
busy_bar=no
test_rule_overflow=0
out_dir=

while (( $# > 0 )); do
    case "$1" in
        --name) name=$2; shift 2 ;;
        --width) width=$2; shift 2 ;;
        --height) height=$2; shift 2 ;;
        --scale) scale=$2; shift 2 ;;
        --mode) mode=$2; shift 2 ;;
        --locale) locale=$2; shift 2 ;;
        --theme) theme=$2; shift 2 ;;
        --show-cursor) show_cursor=yes; shift ;;
        --renderer) renderer=$2; shift 2 ;;
        --rule) rule=$2; shift 2 ;;
        --walk-conditions) walk_conditions=yes; shift ;;
        --redo-banner) redo_banner=yes; shift ;;
        --trace-off) trace_off=yes; shift ;;
        --trace-paused) trace_paused=yes; shift ;;
        --dashboard) dashboard=yes; shift ;;
        --long-name) long_name=$2; shift 2 ;;
        --busy-bar) busy_bar=yes; shift ;;
        --test-rule-overflow) test_rule_overflow=$2; shift 2 ;;
        --out-dir) out_dir=$2; shift 2 ;;
        *) ux_die "unknown argument: $1" ;;
    esac
done

[[ "$test_rule_overflow" =~ ^[0-9]+$ ]] || ux_die "--test-rule-overflow takes a number of header conditions, got: $test_rule_overflow"
if (( test_rule_overflow > 0 )); then
    [[ "$mode" == expert && "$rule" == 2 ]] ||
        ux_die "--test-rule-overflow counts Tabs for the mock's third rule in Expert (one header, one body condition): it needs --mode expert --rule 2"
fi
[[ -n "$name" && -n "$width" && -n "$height" && -n "$out_dir" ]] ||
    ux_die "--name, --width, --height, and --out-dir are required"

mkdir -p -- "$out_dir"
out_dir=$(cd -- "$out_dir" && pwd -P) || ux_die "cannot resolve --out-dir to an absolute path"
mkdir -p -- "$out_dir/_checkpoints"

# Task 072/092: measure the machine before anything else and record it; above the
# line it warns, it does not refuse.
ux_machine_guard "$out_dir/${name}-MACHINE.env"
ux_assert_session_unlocked

# The repeat limit (GUI rules): a ledger OUTSIDE the evidence directory, so
# deleting a directory to re-run does not reset the count.
ledger_file="$repository_root/.git-exclude/release-evidence/.capture-runs"
ux_note_capture_set "$ledger_file" "$out_dir|$name"

app_env=()
case "$renderer" in
    wgpu) ;;
    software)
        app_env=(ICED_BACKEND=tiny-skia)
        export UX_PAUSE_SCALE=3 UX_CAPTURE_SETTLE=2.5 UX_SETTLE_POLLS=6
        ;;
    *) ux_die "--renderer must be wgpu or software, got: $renderer" ;;
esac

binary="$repository_root/target/debug/apimokka"
ux_build_app "$repository_root"
[[ -x "$binary" ]] || ux_die "binary not found after the build: $binary"

build_sha=$(cd -- "$repository_root" && git rev-parse --short=12 HEAD 2>/dev/null || echo unknown)
tree_dirty=$(cd -- "$repository_root" && git status --short 2>/dev/null)
[[ -n "$tree_dirty" ]] && build_sha="${build_sha}+dirty"

nested_cfg="$out_dir/_nested-niri.kdl"
cat >"$nested_cfg" <<EOF
output "winit" {
    scale $scale
}

layout {
    gaps 0
    default-column-width { proportion 1.0; }
    border {
        off
    }
    focus-ring {
        off
    }
}

animations {
    off
}

prefer-no-csd
spawn-at-startup "true"
EOF
# Task 103 (D-96): no key repeat in the nested compositor.
ux_nested_disable_key_repeat "$nested_cfg"

nested_log="$out_dir/_nested-niri.log"
read -r nested_pid nested_display nested_sock < <(ux_start_nested_compositor "$nested_cfg" "$nested_log")

cleanup() {
    ux_kill_app "${app_pid:-}" 2>/dev/null || true
    ux_stop_pointer_shield "${shield_pid:-}" "${shield_log:-}" 2>/dev/null || true
    ux_stop_nested_compositor "$nested_pid" 2>/dev/null || true
    # Task 092: a run that wrote no frame is not a repeat of the set.
    ux_forget_empty_capture_set "$ledger_file" "$out_dir|$name" "$out_dir" "$name"
}
trap cleanup EXIT

host_win_id=$(ux_host_window_id_for_pid "$nested_pid" 10) ||
    ux_die "host niri never reported a window for nested compositor pid $nested_pid"
ux_host_place_window "$host_win_id" "$width" "$height"
ux_expect_requested_geometry "$host_win_id" "$nested_sock" "$width" "$height"

# Tasks 099/100 (default on; UX_POINTER_SHIELD=0 is the escape): a transparent
# overlay that takes the pointer, so the frame does not depend on where the
# owner's mouse rests. Mapped BEFORE the app, so the
# app is never under the pointer, not even for an instant.
if ux_pointer_shield_wanted; then
    read -r shield_pid shield_log < <(ux_start_pointer_shield "$nested_display" "$out_dir")
fi

mapfile -t xdg_env < <(ux_isolation_env "$out_dir/_scratch")
timing_begin=$(ux_timing_begin)   # task 110: before the application launches
app_pid=$(ux_launch_app "$binary" -u DISPLAY "WAYLAND_DISPLAY=$nested_display" "${xdg_env[@]}" "${app_env[@]}")
app_win_id=$(ux_nested_window_id "$nested_sock" 10 "$app_pid") ||
    ux_die "nested compositor never reported a window for application pid $app_pid within 10s"
ux_bind_instance "$nested_sock" "$app_pid"
ux_assert_focus "$nested_sock" "$app_pid"
backend_measured=$(ux_backend_evidence "$nested_sock" "$app_pid")
[[ "$backend_measured" == Wayland* ]] || ux_die "$backend_measured"

renderer_measured=$(ux_renderer_evidence "$app_pid")
case "$renderer:$renderer_measured" in
    wgpu:wgpu*|software:tiny-skia*) ;;
    *) ux_die "requested renderer '$renderer' but measured '$renderer_measured' — evidence would not be comparable" ;;
esac

# The first frame is waited for like every other: the window is mapped before it
# is painted, so "the application's first frame, holding still" is the state.
prev_hash=
UX_SETTLE_POLLS=5 ux_await_frame "$nested_sock" "$app_win_id" "$out_dir/_checkpoints/launch.png" prev_hash \
    "the application's first frame (the mode picker) holding still" quiet
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-00-launch.png" prev_hash

ux_app_select_mode "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$mode"
ux_app_open_first_workspace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash

if [[ "$locale" != en ]]; then
    ux_app_set_locale "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
fi
if [[ "$theme" != light ]]; then
    ux_app_set_theme "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$theme" "$locale"
fi

maybe_show_cursor() {
    if [[ "$show_cursor" == yes ]]; then
        ux_app_show_region_cursor "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    fi
    return 0
}

# Each deliverable capture below follows a navigation step that already
# verified its own landing via a checkpoint capture (app-nav.sh's own
# ux_await_frame calls) — there is no *new* action between "state
# confirmed" and "screenshot it for the record", so ux_evidence_capture asks
# something different of it: that it reproduce, byte for byte, the frame the
# last wait settled on (a window that moved after "holding still" is deleted
# and stops the run).
maybe_show_cursor
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-01-routes.png" prev_hash

# The rule editor — the application's densest surface, which round 1 never
# rendered below 1280 (Routes was captured in its empty state). It must be
# opened before anything else moves the region cursor on the workspace
# screen: five Tabs from a fresh workspace reach the sidebar, or four when
# --show-cursor's own Tab above already left the cursor on the top bar.
editor_tabs=5
[[ "$show_cursor" == yes ]] && editor_tabs=4
ux_app_select_first_rule "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$editor_tabs" "$rule"
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-04-editor.png" prev_hash
extra_frames=()

# Task 094 (D-87): the Test Rule dialog under a rule with many conditions. From
# the sidebar, 13 Tabs reach "Add header" (TestRule, Duplicate, MoveUp, MoveDown,
# Delete, UrlPath, UrlPathOp, Method, then the one header's Name, Op, Value,
# Remove, then Add header); Return adds a condition each time. The dialog is then
# opened, run, and the cursor walked to Close with the keyboard alone: each frame
# is kept, so what a person would see is what the evidence shows.
if (( test_rule_overflow > 0 )); then
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 13 "to-add-header"
    for (( i = 1; i <= test_rule_overflow; i++ )); do
        ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "add-header-$i"
    done
    ux_app_open_test_rule "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "run-pressed"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-22-overflow-ran.png" prev_hash
    # Task 098 (D-92): once the test has run, the result is a stop of its own,
    # between Body and Close. Six Tabs from Run reach it (Dismiss, Method, Path,
    # Headers, Body, Results): the ring on the result is frame 23; Page Down
    # there scrolls the body back up (frame 24; Page Down would do nothing, entering the stop already left the body at its end); one more
    # Tab is Close (frame 25).
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 6 "to-results"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-23-overflow-on-results.png" prev_hash
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Prior "page-up"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-24-overflow-paged-up.png" prev_hash
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 1 "to-close"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-25-overflow-on-close.png" prev_hash
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "close-pressed"
    # After Close the editor is what it was before the dialog opened; that no
    # frame of it is kept separately is by design, not an omission (the manifest
    # fails a frame byte-identical to another, which this one would be). The
    # keypress is proved by the wait: the frame left the dialog.
    extra_frames+=("$out_dir/${name}-22-overflow-ran.png@overlay" "$out_dir/${name}-23-overflow-on-results.png@overlay" "$out_dir/${name}-24-overflow-paged-up.png@overlay" "$out_dir/${name}-25-overflow-on-close.png@overlay")
fi

# Combination 2's own question — focus indication against high-contrast
# borders — needs the cursor, the selected state and an unselected row in ONE
# frame. 04 shows selected + cursored (Return leaves the cursor on the row it
# selected); Up moves the cursor to the neighbouring rule, so 06 shows
# selected (not cursored), cursored (not selected) and a further unselected
# row together. Down puts the cursor back so the Tab counts below stay valid.
if [[ "$show_cursor" == yes ]]; then
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Up "cursor-up"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-06-cursor-on-unselected.png" prev_hash
    extra_frames+=("$out_dir/${name}-06-cursor-on-unselected.png")
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Down "cursor-down"
fi

# Task 073: the redo banner. The region cursor stands on the selected rule in
# the sidebar; four Tabs reach the editor's Move down (Test Rule, Duplicate,
# Move up, Move down), Return moves the rule, Ctrl+Z takes it back, and what
# is left is a redo and nothing to undo. Each key is a verified one (the
# frame must change), as everywhere in this file.
if [[ "$redo_banner" == yes ]]; then
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 4 "to-move-down"
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "move-down"
    # The edit has just pushed an undo entry: this is the Undo banner, which
    # had never been captured (task 075).
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-10-undo-banner.png" prev_hash
    extra_frames+=("$out_dir/${name}-10-undo-banner.png")
    ux_app_ctrl_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash z "undone"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-09-redo-banner.png" prev_hash
    extra_frames+=("$out_dir/${name}-09-redo-banner.png")
fi

# Conditions below the fold: walk the region cursor into the WHEN column and
# let the application's own scroll-snap bring the field into view (task 037
# §9.1 item 1b) — the rig has no scroll of its own and needs none. Expert,
# rule 3: 11 Tabs from the sidebar reach the header VALUE (TestRule, Duplicate,
# MoveUp, MoveDown, Delete, UrlPath, UrlPathOp, Method, HeaderName, HeaderOp,
# HeaderValue), 6 more reach the first body VALUE (HeaderRemove, AddHeader,
# BodyPath, BodyPathAssistant, BodyOp, BodyValue).
if [[ "$walk_conditions" == yes ]]; then
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 11 "to-header-value"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-07-header-value.png" prev_hash
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 6 "to-body-value"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-08-body-value.png" prev_hash
    extra_frames+=("$out_dir/${name}-07-header-value.png" "$out_dir/${name}-08-body-value.png")
fi

ux_app_open_test_rule "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
# (A dialog raised over a palette that has just closed takes the software
# renderer several repaints to settle; its UX_SETTLE_POLLS is higher for that,
# and the wait that ended the step above is what holds the frame still.)
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-05-testrule.png" prev_hash
ux_app_close_overlay "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash

ux_app_open_settings "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
maybe_show_cursor
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-02-settings.png" prev_hash

# Task 076: switch trace recording off from Settings, then look at the Trace
# screen. From the Settings frame the region cursor is on its first stop or
# on none; Shift+Tab from either reaches the last, which in Expert is the
# Trace checkbox. Each key is a verified one (the frame must change).
if [[ "$trace_off" == yes ]]; then
    [[ "$mode" == expert ]] || ux_die "--trace-off needs --mode expert (Guided hides the Trace checkbox behind a disclosure)"
    ux_app_shift_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Tab "shift-tab-1"
    ux_app_shift_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Tab "shift-tab-2"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-12-trace-checkbox-focused.png" prev_hash
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "trace-switched-off"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-13-trace-checkbox-off.png" prev_hash
    ux_app_open_trace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-11-trace-off.png" prev_hash
    extra_frames+=("$out_dir/${name}-12-trace-checkbox-focused.png" "$out_dir/${name}-13-trace-checkbox-off.png" "$out_dir/${name}-11-trace-off.png")
fi

# Task 086 (for task 077): recording on, Pause pressed from the keyboard. Six
# Tabs from a fresh cursor on the Trace screen: the top bar's three stops, the
# tab bar, the filter, then Pause. The frame before the press shows where the
# cursor is; if it is not on Pause the run's frame says so, and nothing here
# pretends otherwise.
if [[ "$trace_paused" == yes ]]; then
    [[ "$trace_off" == no ]] || ux_die "--trace-paused cannot be combined with --trace-off (Pause is not a stop while recording is off)"
    ux_app_open_trace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 6 "to-pause"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-17-trace-pause-focused.png" prev_hash
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "pause-pressed"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-18-trace-paused.png" prev_hash
    extra_frames+=("$out_dir/${name}-17-trace-pause-focused.png" "$out_dir/${name}-18-trace-paused.png")
fi

ux_app_open_routes "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
ux_app_open_save_diff_drawer "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
maybe_show_cursor
ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-03-drawer.png" prev_hash

# Task 080: the Dashboard, last, so nothing before it is affected. The drawer
# is over the workspace; close it, go back through the workspace menu, then
# look at the pins as the fixture seeds them, with the keyboard cursor on the
# first row's toggle, and with a second row pinned by the keyboard.
if [[ "$dashboard" == yes ]]; then
    ux_app_close_overlay "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    ux_app_back_to_dashboard "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-14-dashboard.png" prev_hash
    ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash 4 "to-first-pin"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-15-dashboard-pin-cursor.png" prev_hash
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Down "to-second-pin"
    ux_app_key "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash Return "second-pinned"
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-16-dashboard-pinned.png" prev_hash
    # @overlay: the Dashboard is not a workspace, so its ground is not compared
    # with the theme's workspace ground (it reads pure white in Light).
    extra_frames+=("$out_dir/${name}-14-dashboard.png@overlay" "$out_dir/${name}-15-dashboard-pin-cursor.png@overlay" "$out_dir/${name}-16-dashboard-pinned.png@overlay")
fi

# Task 083: a workspace with a long name, created through the wizard, last.
if [[ -n "$long_name" ]]; then
    ux_app_close_overlay "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    ux_app_back_to_dashboard "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    ux_app_create_named_workspace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$long_name"
    # The menu is open on the new workspace as soon as it exists: keep it (the
    # full name is there), then Escape closes it and the bar is what is left.
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-18-long-name-menu.png" prev_hash
    ux_app_close_overlay "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash
    ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-17-long-name.png" prev_hash
    # The menu is an overlay over the workspace (dimmed ground).
    extra_frames+=("$out_dir/${name}-17-long-name.png" "$out_dir/${name}-18-long-name-menu.png@overlay")
    if [[ "$busy_bar" == yes ]]; then
        ux_app_make_bar_busy "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev_hash "$locale"
        ux_evidence_capture "$nested_sock" "$app_win_id" "$out_dir/${name}-19-long-name-busy.png" prev_hash
        extra_frames+=("$out_dir/${name}-19-long-name-busy.png")
    fi
fi

# Task 100: the pointer's provenance goes where the frames are. Every frame has
# been captured by now, so the shield is stopped here (which also returns the
# pointer to the application, harmlessly) to read the summary it writes on exit.
shield_summary_log=
if [[ -n "${shield_pid:-}" ]]; then
    ux_stop_pointer_shield "$shield_pid" "$shield_log"
    shield_pid=
    shield_summary_log=$shield_log
fi
ux_pointer_provenance "$shield_summary_log" >"$out_dir/${name}-POINTER.txt"
# Task 103: and what the keyboard could do — read back from the config used.
ux_key_repeat_provenance "$nested_cfg" >"$out_dir/${name}-KEYS.txt"
# Task 110: the last frame is kept; this is the end of the run. A record, not a budget.
ux_timing_write "$timing_begin" >"$out_dir/${name}-TIMING.txt"

# Frame integrity: names, MD5s and measured ground, failing the run on a
# duplicated frame or a theme contradicted by its own pixels.
bash "$script_dir/manifest.sh" --theme "$theme" --renderer "$renderer" \
    --machine "$out_dir/${name}-MACHINE.env" \
    --pointer "$out_dir/${name}-POINTER.txt" \
    --key-repeat "$out_dir/${name}-KEYS.txt" \
    --timing "$out_dir/${name}-TIMING.txt" \
    --out "$out_dir/${name}-MANIFEST.md" \
    "$out_dir/${name}-00-launch.png@overlay" \
    "$out_dir/${name}-01-routes.png" \
    "$out_dir/${name}-02-settings.png" \
    "$out_dir/${name}-03-drawer.png@overlay" \
    "$out_dir/${name}-04-editor.png" \
    "$out_dir/${name}-05-testrule.png@overlay" \
    "${extra_frames[@]}" ||
    ux_die "frame manifest failed for $name — evidence in $out_dir is not trustworthy"

read -r logical_w logical_h logical_scale physical_w physical_h < <(ux_measure_nested_output "$nested_sock")
png_physical=$(ux_png_physical_size "$out_dir/${name}-03-drawer.png")

cat >"$out_dir/${name}-RESULTS.md" <<EOF
# Configuration \`$name\` — measured

| Field | Value |
|---|---|
| Commit SHA | \`$build_sha\` |
| Platform | Linux, niri $(niri --version 2>&1 | head -1 | awk '{print $2}') |
| Theme | $theme |
| Locale | $locale |
| Audience mode | $mode |
| Window size (requested, host-logical container) | ${width}x${height} |
| Window size (measured, nested-logical) | ${logical_w}x${logical_h} @ scale ${logical_scale} |
| Window size (measured, physical) | ${physical_w}x${physical_h} |
| PNG physical size (cross-check, drawer frame) | $png_physical |
| Input method | keyboard (wtype on the nested compositor's socket) |
| Pointer | $(head -1 "$out_dir/${name}-POINTER.txt" | sed 's/^pointer: //') (see the manifest) |
| Renderer (requested / measured) | $renderer / $renderer_measured |
| Backend (measured) | $backend_measured |
| Entry state | Returning (opened the mock's default workspace) |
| Machine at launch | load $(sed -n 's/^MACHINE_LOAD_1MIN=//p' "$out_dir/${name}-MACHINE.env"), GPU busy $(sed -n 's/^MACHINE_GPU_BUSY_PERCENT=//p' "$out_dir/${name}-MACHINE.env")%, render-node holders $(sed -n 's/^MACHINE_RENDER_HOLDERS=//p' "$out_dir/${name}-MACHINE.env") ($(sed -n 's/^MACHINE_VERDICT=//p' "$out_dir/${name}-MACHINE.env")) |

Screenshots: \`${name}-00-launch.png\`, \`${name}-01-routes.png\`,
\`${name}-02-settings.png\`, \`${name}-03-drawer.png\`,
\`${name}-04-editor.png\` (rule editor, first rule selected),
\`${name}-05-testrule.png\` (Test Rule dialog). Frame integrity:
\`${name}-MANIFEST.md\`.
EOF

ux_assert_app_reads_no_files "$repository_root"
ux_assert_isolation "$out_dir/_scratch"
rm -r -- "${out_dir:?}/_scratch"
ux_log "configuration $name complete: $out_dir/${name}-RESULTS.md"
cat "$out_dir/${name}-RESULTS.md" >&2

printf 'CONFIG=%s\n' "$name"
printf 'BUILD_SHA=%s\n' "$build_sha"
printf 'MEASURED_LOGICAL=%sx%s@%s\n' "$logical_w" "$logical_h" "$logical_scale"
printf 'MEASURED_PHYSICAL=%sx%s\n' "$physical_w" "$physical_h"
printf 'PNG_PHYSICAL=%s\n' "$png_physical"
printf 'RENDERER=%s\n' "$renderer_measured"
printf 'OUT_DIR=%s\n' "$out_dir"
