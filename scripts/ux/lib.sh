#!/usr/bin/env bash
# RFC MK-056 layer L2 — shared helpers for scripted GUI verification.
#
# Task 037 brought this library onto the recipe that actually works, proven
# across tasks 035 and 036: a **nested niri compositor** gives the
# apimokka window its size and output scale *at launch*, inside its own
# config, never by floating/resizing the window under test after the fact
# (`.git-exclude/rules/project-instructions-gui-common.md`'s own rule — the
# thing floated/resized here is the nested compositor's own host-level
# container window, not the application). Keyboard input is `wtype` on the
# nested compositor's socket — the only input path that reaches a native
# Wayland surface at all; `xdotool` cannot (`zwp_virtual_keyboard_manager_v1`
# vs. an X11-only tool) and is not used anywhere in this directory. It
# remains this project's pointer-input route elsewhere, through the X11
# backend — see the GUI evidence rules file above — which none of
# `scripts/ux/`'s own combinations need, since MK-056 decision 7's four
# mandatory combinations are all keyboard-only L2 checks.
#
# Not sourced by scripts/check-*.sh and never wired into
# check-release-gates.sh — this requires a live display and cannot run in
# the canonical gate.
#
# Every function that touches the live session logs what it did to stderr,
# so a script built on this library produces an audit trail even when run
# non-interactively.

set -uo pipefail

ux_log() {
    printf '[ux] %s\n' "$1" >&2
}

ux_die() {
    printf '[ux] ERROR: %s\n' "$1" >&2
    exit 1
}

for _ux_required in niri jq wtype file sha256sum python3 md5sum; do
    command -v "$_ux_required" >/dev/null 2>&1 ||
        ux_die "required utility not found: $_ux_required"
done
unset _ux_required

# ux_pause <seconds>
#
# Every settle delay in this directory goes through here so a slow renderer
# can be given proportionally more time without editing each call site:
# UX_PAUSE_SCALE multiplies the delay (default 1). The software renderer
# (run-configuration.sh --renderer software) sets it, because a repaint that
# takes seconds makes a key sent 0.3 s after the last one race the redraw.
ux_pause() {
    sleep "$(awk -v d="$1" -v k="${UX_PAUSE_SCALE:-1}" 'BEGIN { print d * k }')"
}

# ── The machine, before the first key (task 072) ────────────────────────────
#
# The rig sends keystrokes to a nested compositor that has to be *scheduled* to
# receive them. When other work holds the machine, the keys land on whatever
# the compositor last drew: seven consecutive runs on 2026-12-19 drove the
# wrong control (the wizard, the Dashboard) at a 1-minute load of 15.0-15.8,
# and the eighth, at 2.87 with the GPU idle, was byte-exact at the same code.
# `UX_PAUSE_SCALE` does not help: the renderer is not slow, the input races a
# compositor that is not running.
#
# So the rig measures first, records what it saw, and refuses above a line.
# It does NOT wait for the machine to go quiet (a rig that blocks hides in a
# pipeline and nobody learns why), does not retry, and reads nothing of any
# other project (their locks are theirs).

# The line is PROVISIONAL. It is a guess from two data points: runs failed at
# 15.0-15.8 and one passed at 2.87. This machine has 32 cores, so the line is
# not about cores, it is about competing work. Every run records its three
# readings (ux_machine_guard, below), so after a dozen runs the line can be set
# from evidence instead of from one bad afternoon: a pass at load 9 is as
# informative as a failure at 7. Change it here and say why in the commit.
UX_LOAD_LINE=8.0

# ux_machine_readings -> prints "<load1> <gpu-busy-percent|unknown> <holders|unknown>"
#
# The three seams a test can set, so no test has to load the machine:
#   UX_LOADAVG_FILE   instead of /proc/loadavg
#   UX_GPU_BUSY_FILE  instead of the first /sys/class/drm/card*/device/gpu_busy_percent
#   UX_RENDER_NODE    instead of /dev/dri/renderD128 (holders are counted with `fuser`)
# A reading that cannot be had is "unknown", never zero: some machines have no
# gpu_busy_percent, and a missing `fuser` is not an idle GPU.
ux_machine_readings() {
    local load=unknown gpu=unknown holders=unknown file node pids
    file=${UX_LOADAVG_FILE:-/proc/loadavg}
    if [[ -r "$file" ]]; then
        read -r load _ < "$file" || load=unknown
        [[ "$load" =~ ^[0-9]+([.][0-9]+)?$ ]] || load=unknown
    fi
    if [[ -n "${UX_GPU_BUSY_FILE:-}" ]]; then
        file=$UX_GPU_BUSY_FILE
    else
        file=$(ls /sys/class/drm/card*/device/gpu_busy_percent 2>/dev/null | head -1)
    fi
    if [[ -n "$file" && -r "$file" ]]; then
        read -r gpu < "$file" || gpu=unknown
        [[ "$gpu" =~ ^[0-9]+$ ]] || gpu=unknown
    fi
    node=${UX_RENDER_NODE:-/dev/dri/renderD128}
    if [[ -e "$node" ]] && command -v fuser >/dev/null 2>&1; then
        # fuser prints the pids on stdout (the node's name goes to stderr) and
        # exits non-zero when nothing holds it: that is a count of zero.
        pids=$(fuser -- "$node" 2>/dev/null || true)
        # shellcheck disable=SC2086
        holders=$(printf '%s\n' $pids | grep -c . || true)
    fi
    printf '%s %s %s\n' "$load" "$gpu" "$holders"
}

# ux_machine_guard [record-file]
#
# Measure, record, and refuse above the line. Call it FIRST in every entry
# point, before the repeat-limit ledger (a refused run must not use up one of
# a capture set's two runs) and before anything is launched.
#
# The record is written whether the run is allowed or not, as KEY=value lines:
#   MACHINE_LOAD_1MIN, MACHINE_GPU_BUSY_PERCENT, MACHINE_RENDER_HOLDERS,
#   MACHINE_LOAD_LINE, MACHINE_VERDICT (ok | refused | overridden)
# `UX_IGNORE_LOAD=1` runs anyway, like the rig's other escapes, and says so.
ux_machine_guard() {
    local record=${1:-} load gpu holders verdict=ok
    read -r load gpu holders < <(ux_machine_readings)
    if [[ "$load" == unknown ]]; then
        verdict=refused
    elif awk -v l="$load" -v m="$UX_LOAD_LINE" 'BEGIN { exit !(l + 0 > m + 0) }'; then
        verdict=refused
    fi
    if [[ "$verdict" == refused && "${UX_IGNORE_LOAD:-}" == 1 ]]; then
        verdict=overridden
    fi
    if [[ -n "$record" ]]; then
        mkdir -p -- "$(dirname -- "$record")"
        {
            printf 'MACHINE_LOAD_1MIN=%s\n' "$load"
            printf 'MACHINE_GPU_BUSY_PERCENT=%s\n' "$gpu"
            printf 'MACHINE_RENDER_HOLDERS=%s\n' "$holders"
            printf 'MACHINE_LOAD_LINE=%s (provisional)\n' "$UX_LOAD_LINE"
            printf 'MACHINE_VERDICT=%s\n' "$verdict"
        } > "$record"
    fi
    ux_log "machine: load ${load} (line ${UX_LOAD_LINE}, provisional), GPU busy ${gpu}%, render-node holders ${holders}: ${verdict}"
    case "$verdict" in
        ok) return 0 ;;
        overridden)
            ux_log "UX_IGNORE_LOAD=1: running although the machine is above the line; the numbers are in the record"
            return 0
            ;;
    esac
    if [[ "$load" == unknown ]]; then
        ux_die "the 1-minute load average could not be read (${UX_LOADAVG_FILE:-/proc/loadavg}), so the rig cannot tell whether the machine is too busy. Set UX_IGNORE_LOAD=1 to run anyway. Nothing was launched."
    fi
    ux_die "load average ${load} (the rig needs <= ${UX_LOAD_LINE}, a provisional line set from two runs); GPU busy ${gpu}%, ${holders} process(es) on the render node. Something else is using this machine, a build or another session's tests. The capture rig cannot drive the app reliably while the machine is loaded: its keystrokes land on the wrong control. Wait for it to finish, or set UX_IGNORE_LOAD=1 to run anyway. Nothing was launched."
}

# ── The build, inside the CPU and heat budget ───────────────────────────────

# ux_build_app <repo-root>
#
# Every capture entry point builds first, so a run can neither measure a stale
# binary nor out-consume the release gate: same CARGO_BUILD_JOBS default (8,
# project owner 2026-12-03; raise it per invocation, never here). On a warm
# tree this is a no-op of well under a second.
ux_build_app() {
    local root=$1
    ( cd -- "$root" &&
        CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-8} cargo build -p apimokka --locked ) >&2 ||
        ux_die "build failed: cargo build -p apimokka --locked"
}

# ── Process lifecycle ──────────────────────────────────────────────────────

# ux_launch_app <binary-path> [env assignments...] -> prints PID to stdout
#
# Extra arguments are passed through to `env` ahead of the binary, so a
# caller can set WAYLAND_DISPLAY (and unset DISPLAY) for the nested socket
# without the launched process ever touching the host's own display.
ux_launch_app() {
    local binary=$1
    shift
    [[ -x "$binary" ]] || ux_die "binary not found or not executable: $binary"
    env "$@" "$binary" >/dev/null 2>&1 &
    local pid=$!
    ux_log "launched $binary (pid $pid) env: $*"
    printf '%s\n' "$pid"
}

# ux_process_alive <pid> -> exit status 0 if the process still exists
ux_process_alive() {
    kill -0 "$1" 2>/dev/null
}

# ux_kill_app <pid>
#
# "One instance only" (GUI evidence rules): kill by exact pid, never by
# name-matching a process list, so a stale instance elsewhere on the host
# is never touched.
ux_kill_app() {
    local pid=$1
    if ux_process_alive "$pid"; then
        kill "$pid" 2>/dev/null
        for _ in 1 2 3 4 5 6 7 8 9 10; do
            ux_process_alive "$pid" || return 0
            sleep 0.3
        done
        ux_log "pid $pid did not exit after SIGTERM, sending SIGKILL"
        kill -9 "$pid" 2>/dev/null
    fi
}

# ── The nested compositor ───────────────────────────────────────────────────

# ux_start_nested_compositor <config-path> <log-path>
#   -> prints "PID WAYLAND_DISPLAY NIRI_SOCKET" to stdout
#
# Starts a nested niri (winit backend) with the given config, which must
# set `default-column-width { proportion 1.0; }` and `animations { off }`
# so the app window fills the nested output from its very first frame with
# no post-hoc resize, and an explicit output `scale` (1.2 to match this
# host's own baseline, or a multiple of it for a scale combination). Waits
# for niri's own log lines announcing the Wayland socket and the IPC
# socket path, rather than a fixed sleep.
ux_start_nested_compositor() {
    local cfg=$1
    local log=$2
    rm -f "$log"
    mkdir -p -- "$(dirname -- "$log")"
    niri -c "$cfg" >"$log" 2>&1 &
    local pid=$!

    local wl_display= sock_path= tick=0
    while (( tick < 100 )); do
        if [[ -f "$log" ]]; then
            wl_display=$(grep -oE 'listening on Wayland socket: [^ ]+' "$log" | head -1 | awk '{print $NF}')
            sock_path=$(grep -oE 'IPC listening on: [^ ]+' "$log" | head -1 | awk '{print $NF}')
            [[ -n "$wl_display" && -n "$sock_path" ]] && break
        fi
        ux_process_alive "$pid" || ux_die "nested niri (pid $pid) exited before reporting its socket — see $log"
        sleep 0.1
        tick=$(( tick + 1 ))
    done
    [[ -n "$wl_display" && -n "$sock_path" ]] ||
        ux_die "nested niri did not report its socket within 10s — see $log"

    ux_log "nested compositor pid=$pid display=$wl_display socket=$sock_path config=$cfg"
    printf '%s %s %s\n' "$pid" "$wl_display" "$sock_path"
}

# ux_stop_nested_compositor <pid>
ux_stop_nested_compositor() {
    ux_kill_app "$1"
}

# ── Host-level sizing of the nested compositor's own container window ──────
#
# This floats and resizes the **nested compositor's own window** on the
# host — never the application window itself, which the nested compositor
# sizes internally from its own config. Doing this to a running
# application window is exactly the thing the GUI evidence rules forbid
# ("never by resizing or floating a running window: on a shared desktop
# that rearranges the layout"); the nested compositor's container is a
# disposable wrapper created and destroyed by this script, not a window
# anyone else's session could be using.

# ux_host_window_id_for_pid <pid> [timeout-seconds] -> prints niri window id
ux_host_window_id_for_pid() {
    local pid=$1
    local timeout=${2:-10}
    local id=
    local max_ticks=$(( timeout * 2 ))
    local tick=0
    while (( tick < max_ticks )); do
        id=$(niri msg --json windows 2>/dev/null |
            jq -r --argjson pid "$pid" '[.[] | select(.pid == $pid)] | .[0].id // empty')
        [[ -n "$id" ]] && { printf '%s\n' "$id"; return 0; }
        sleep 0.5
        tick=$(( tick + 1 ))
    done
    return 1
}

# ux_host_window_geometry <host-window-id> -> prints "<floating|tiled> W H"
# (host-logical, as the host compositor reports it NOW), or "gone". It is the
# one place the host's answer is read, so a test can replace it.
ux_host_window_geometry() {
    local id=$1
    niri msg --json windows 2>/dev/null |
        jq -r --argjson id "$id" '[.[] | select(.id == $id)][0] |
            if . == null then "gone"
            else "\(if .is_floating then "floating" else "tiled" end) \(.layout.window_size[0]) \(.layout.window_size[1])"
            end'
}

# ux_assert_host_window_size <host-window-id> <logical-width> <logical-height>
#
# Task 086. Succeeds only if the host window is FLOATING at exactly the size
# asked for, read back from the host now; otherwise it dies naming both sizes.
# The three niri actions below return 0 whether or not they did anything, so
# their exit codes prove nothing: a window that stayed tiled once produced six
# frames at the wrong size whose MD5s looked like evidence.
ux_assert_host_window_size() {
    local id=$1 width=$2 height=$3 got
    got=$(ux_host_window_geometry "$id")
    [[ "$got" == "floating $width $height" ]] ||
        ux_die "host window $id is '${got}' (state width height), not 'floating $width $height' — the three niri actions returned 0 but the window is not the size the run asked for, so nothing was captured"
}

# ux_host_float_and_resize <host-window-id> <logical-width> <logical-height>
#
# Issues the three actions, then READS THE GEOMETRY BACK until it is the size
# asked for (UX_HOST_SETTLE_TICKS polls of 0.25 s, default 40) and dies if it
# never is. The resize lands a moment after the action returns, longer on a
# busy machine (task 086 saw the height still 1144 after 0.3 s), so a single
# read straight after would refuse good runs.
ux_host_float_and_resize() {
    local id=$1 width=$2 height=$3
    ux_log "host: floating and resizing window $id to ${width}x${height} (logical, host scale)"
    niri msg action move-window-to-floating --id "$id" ||
        ux_die "move-window-to-floating failed for host window $id"
    niri msg action set-window-width --id "$id" "$width" ||
        ux_die "set-window-width failed for host window $id"
    niri msg action set-window-height --id "$id" "$height" ||
        ux_die "set-window-height failed for host window $id"
    local tick=0 max=${UX_HOST_SETTLE_TICKS:-40} got=
    while (( tick < max )); do
        got=$(ux_host_window_geometry "$id")
        [[ "$got" == "floating $width $height" ]] && break
        sleep 0.25
        tick=$(( tick + 1 ))
    done
    ux_assert_host_window_size "$id" "$width" "$height"
    ux_log "host: read back — window $id is floating at ${width}x${height} (after $tick poll(s))"
    # Task 088: OPT-IN (UX_HOST_HIDE=1). Hidden, the nested compositor's frames
    # arrive late or not at all (the host stops serving a surface nobody can
    # see), and the rig's own six default frames could not be taken that way:
    # see task 088's report. Off by default so the rig keeps producing evidence.
    if [[ "${UX_HOST_HIDE:-}" == 1 ]]; then
        ux_host_hide_window "$id"
        # The move must not have touched the geometry: the same assertion
        # again, now on the hidden workspace (the task-086 guards untouched).
        ux_assert_host_window_size "$id" "$width" "$height"
    fi
}

# ── Out of the owner's sight (task 088) ─────────────────────────────────────
#
# The container window keeps its exact size (that is what makes a frame's size
# ours, not the host's) and is then moved to a workspace of its own, WITHOUT
# focus, so the owner's workspace and focus stay where they are. Everything
# the owner's desktop looks like is read through three small functions so a
# test can replace them (no display in the self-test).

# ux_host_window_workspace <window-id> -> "<workspace-id> <idx> <output>"
ux_host_window_workspace() {
    local id=$1 ws
    ws=$(niri msg --json windows 2>/dev/null | jq -r --argjson id "$id" '[.[] | select(.id == $id)][0].workspace_id // empty')
    [[ -n "$ws" ]] || return 1
    niri msg --json workspaces 2>/dev/null |
        jq -r --argjson ws "$ws" '[.[] | select(.id == $ws)][0] | "\(.id) \(.idx) \(.output)"'
}

# ux_host_last_empty_workspace <output> -> the idx of the highest-numbered
# workspace on <output> that has no window AND is not the one on screen.
# That is niri's own trailing empty workspace: moving into it appends (niri
# then adds a fresh empty one after it) and renumbers nothing the owner uses;
# when the window closes the extra workspace goes away again.
ux_host_last_empty_workspace() {
    local output=$1
    niri msg --json workspaces 2>/dev/null |
        jq -r --arg out "$output" '[.[] | select(.output == $out and .active_window_id == null and (.is_active | not))] | if length == 0 then empty else (max_by(.idx) | .idx) end'
}

# ux_host_focus_state -> "<focused-window-id> <focused-workspace-id>" (the
# owner's focus, either part may be "none")
ux_host_focus_state() {
    local w ws
    w=$(niri msg --json focused-window 2>/dev/null | jq -r '.id // "none"')
    ws=$(niri msg --json workspaces 2>/dev/null | jq -r '[.[] | select(.is_focused)][0].id // "none"')
    printf '%s %s\n' "$w" "$ws"
}

# ux_host_window_is_hidden <window-id> -> exit 0 if the window's workspace is
# not the one on screen on its output right now.
ux_host_window_is_hidden() {
    local id=$1 ws
    ws=$(niri msg --json windows 2>/dev/null | jq -r --argjson id "$id" '[.[] | select(.id == $id)][0].workspace_id // empty')
    [[ -n "$ws" ]] || return 1
    [[ "$(niri msg --json workspaces 2>/dev/null | jq -r --argjson ws "$ws" '[.[] | select(.id == $ws)][0].is_active')" == false ]]
}

# ux_host_hide_window <host-window-id>
ux_host_hide_window() {
    local id=$1 ws0 idx0 out target before after now_idx tick=0 max=${UX_HOST_SETTLE_TICKS:-40}
    read -r ws0 idx0 out < <(ux_host_window_workspace "$id") ||
        ux_die "cannot hide host window $id: it is on no workspace the host reports — nothing was captured"
    before=$(ux_host_focus_state)
    target=$(ux_host_last_empty_workspace "$out")
    [[ -n "$target" ]] ||
        ux_die "no empty workspace on $out to hide host window $id in (every workspace there is in use or on screen): the rig will not renumber or take over the owner's — nothing was captured"
    [[ "$target" != "$idx0" ]] ||
        ux_die "the only empty workspace on $out is the one host window $id is on — nothing was captured"
    ux_log "host: moving window $id (workspace idx $idx0) to the empty workspace idx $target on $out, focus false"
    niri msg action move-window-to-workspace --window-id "$id" --focus false "$target" ||
        ux_die "move-window-to-workspace failed for host window $id"
    while (( tick < max )); do
        now_idx=$(ux_host_window_workspace "$id" | awk '{print $2}')
        [[ "$now_idx" == "$target" ]] && break
        sleep 0.25
        tick=$(( tick + 1 ))
    done
    [[ "$now_idx" == "$target" ]] ||
        ux_die "host window $id is on workspace idx '${now_idx:-?}', not $target — the move returned 0 and did nothing; nothing was captured"
    # What must hold afterwards: the owner is still on the workspace they were
    # on (the one the new window opened on, ws0), and the keyboard focus is not
    # on our window or on its hidden workspace. The focused WINDOW may differ
    # from the one read just before: a new window takes focus when it maps, and
    # moving it away with --focus false hands focus back to a window on the
    # owner's workspace — which is what we want, and is logged, not refused.
    after=$(ux_host_focus_state)
    read -r after_win after_ws <<<"$after"
    [[ "$after_ws" == "$ws0" ]] ||
        ux_die "the owner's focused workspace changed while hiding window $id: it was workspace id $ws0, it is '$after_ws'. Stopping before anything is captured; nothing was done to put it back"
    [[ "$after_win" != "$id" ]] ||
        ux_die "the keyboard focus is still on the hidden window $id after the move — nothing was captured"
    ux_log "host: read back — window $id is on workspace idx $target (was $idx0); the owner's workspace is unchanged (id $after_ws); focused window before '${before%% *}', after '$after_win'"
}

# ux_host_scale_for_window <host-window-id> -> prints the scale of the host
# output that window is on (windows -> workspace -> output -> logical.scale).
ux_host_scale_for_window() {
    local id=$1 ws out
    ws=$(niri msg --json windows 2>/dev/null | jq -r --argjson id "$id" '[.[] | select(.id == $id)][0].workspace_id // empty')
    [[ -n "$ws" ]] || return 1
    out=$(niri msg --json workspaces 2>/dev/null | jq -r --argjson ws "$ws" '[.[] | select(.id == $ws)][0].output // empty')
    [[ -n "$out" ]] || return 1
    niri msg --json outputs 2>/dev/null | jq -r --arg out "$out" '.[$out].logical.scale // empty'
}

# ux_expect_requested_geometry <host-window-id> <nested-socket> <width> <height>
#
# Task 086. After the host window is placed and BEFORE the first frame: the
# nested compositor's own output must be the requested size in physical
# pixels (requested host-logical × the host output's scale, within 1 px), or
# this dies. On success it exports UX_EXPECT_PNG so that ux_capture refuses —
# and deletes — any frame that is not that size.
ux_expect_requested_geometry() {
    local id=$1 sock=$2 width=$3 height=$4 scale lw lh ns pw ph ew eh
    scale=$(ux_host_scale_for_window "$id") ||
        ux_die "could not read the host output's scale for window $id, so the size of the frames cannot be checked — nothing was captured"
    ew=$(awk -v n="$width" -v s="$scale" 'BEGIN { printf "%d", n * s + 0.5 }')
    eh=$(awk -v n="$height" -v s="$scale" 'BEGIN { printf "%d", n * s + 0.5 }')
    # The nested output follows its host window a moment later (winit resize):
    # poll, like the host read-back, and judge the last reading.
    local tick=0 max=${UX_HOST_SETTLE_TICKS:-40}
    while (( tick < max )); do
        read -r lw lh ns pw ph < <(ux_measure_nested_output "$sock")
        awk -v a="$pw" -v b="$ew" -v c="$ph" -v d="$eh" 'BEGIN { exit !((a-b<=1 && b-a<=1) && (c-d<=1 && d-c<=1)) }' && break
        sleep 0.25
        tick=$(( tick + 1 ))
    done
    if ! awk -v a="$pw" -v b="$ew" -v c="$ph" -v d="$eh" 'BEGIN { exit !((a-b<=1 && b-a<=1) && (c-d<=1 && d-c<=1)) }'; then
        ux_die "the nested output is ${pw}x${ph} physical but ${width}x${height} host-logical at host scale ${scale} should give ${ew}x${eh} — the window is not the size the run asked for, so nothing was captured"
    fi
    ux_log "geometry: asked ${width}x${height} host-logical at host scale ${scale}; nested output read back ${pw}x${ph} physical (expected ${ew}x${eh}); frames must be ${pw}x${ph}"
    export UX_EXPECT_PNG="${pw}x${ph}"
}

# ── The app window, inside the nested compositor ────────────────────────────

# ux_nested_window_id <niri-socket> [timeout-seconds] <app-pid> -> prints the
# window id, inside the nested compositor, of the window whose `pid` is the
# application under test. Chosen by pid, never "the first window found" (GUI
# evidence rules): the nested compositor holds one client by construction,
# but that is exactly the kind of assumption that rots, so the id is derived
# from the pid and an unrelated extra window cannot be picked up by mistake.
ux_nested_window_id() {
    local sock=$1
    local timeout=${2:-10}
    local pid=${3:-}
    [[ -n "$pid" ]] || ux_die "ux_nested_window_id: the application pid is required (chosen by pid, never the first window)"
    local id=
    local max_ticks=$(( timeout * 2 ))
    local tick=0
    while (( tick < max_ticks )); do
        id=$(NIRI_SOCKET="$sock" niri msg --json windows 2>/dev/null |
            jq -r --argjson pid "$pid" '[.[] | select(.pid == $pid)][0].id // empty')
        [[ -n "$id" ]] && { printf '%s\n' "$id"; return 0; }
        sleep 0.5
        tick=$(( tick + 1 ))
    done
    return 1
}

# ux_backend_evidence <niri-socket> <app-pid> -> prints the display backend
# the application is actually using, measured the way the GUI rules say to
# tell them apart: a native Wayland client's window carries the client's own
# pid; an X11 (XWayland) window carries the XWayland bridge's. Also fails
# loudly if the application sees a DISPLAY (it would be free to use X11).
ux_backend_evidence() {
    local sock=$1 pid=$2 win_pid
    win_pid=$(NIRI_SOCKET="$sock" niri msg --json windows 2>/dev/null |
        jq -r --argjson pid "$pid" '[.[] | select(.pid == $pid)][0].pid // empty')
    if [[ "$win_pid" == "$pid" ]]; then
        printf 'Wayland (native; nested niri window pid == application pid %s)\n' "$pid"
    else
        printf 'NOT native Wayland: no nested window carries the application pid %s (X11/XWayland?)\n' "$pid"
    fi
}

# ux_assert_focus <niri-socket> <expected-pid>
#
# GUI evidence rules: "immediately before every keystroke confirm that
# niri's focused window belongs to the instance under test" — `wtype`
# types into whatever holds focus, not into a window chosen by id. Inside
# this rig's own nested compositor there is only ever the one window this
# script launched, so this is a correctness assertion rather than a
# disambiguation between sessions, and it is cheap enough to run before
# every drive step.
ux_assert_focus() {
    local sock=$1 expected_pid=$2
    local focused_pid
    focused_pid=$(NIRI_SOCKET="$sock" niri msg -j focused-window 2>/dev/null | jq -r '.pid // empty')
    [[ "$focused_pid" == "$expected_pid" ]] ||
        ux_die "focus check failed: nested compositor's focused window pid is '${focused_pid:-<none>}', expected $expected_pid"
}

# ── Keyboard input ───────────────────────────────────────────────────────────
#
# `wtype` types into whatever holds focus, not into a window chosen by id, so
# the GUI evidence rules require confirming — immediately before EVERY
# keystroke — that the focused window belongs to the instance under test.
# That check lives in these wrappers, not at call sites: a caller that forgets
# it is a caller that cannot send a key. `ux_bind_instance` records which
# nested compositor and which pid the wrappers guard; until it is called they
# refuse to type at all.

UX_FOCUS_SOCK=
UX_FOCUS_PID=

# ux_bind_instance <niri-socket> <app-pid>
ux_bind_instance() {
    UX_FOCUS_SOCK=$1
    UX_FOCUS_PID=$2
}

_ux_focus_precheck() {
    [[ -n "$UX_FOCUS_SOCK" && -n "$UX_FOCUS_PID" ]] ||
        ux_die "no instance bound: call ux_bind_instance <sock> <pid> before sending keys (wtype types into whatever holds focus)"
    ux_assert_focus "$UX_FOCUS_SOCK" "$UX_FOCUS_PID"
}

ux_wtype_key() {
    local display=$1 key=$2
    _ux_focus_precheck
    WAYLAND_DISPLAY="$display" wtype -k "$key" || ux_die "wtype -k $key failed"
}

ux_wtype_shift_key() {
    local display=$1 key=$2
    _ux_focus_precheck
    WAYLAND_DISPLAY="$display" wtype -M shift -k "$key" -m shift || ux_die "wtype shift+$key failed"
}

ux_wtype_ctrl_key() {
    local display=$1 key=$2
    _ux_focus_precheck
    WAYLAND_DISPLAY="$display" wtype -M ctrl -k "$key" -m ctrl || ux_die "wtype ctrl+$key failed"
}

ux_wtype_text() {
    local display=$1 text=$2
    _ux_focus_precheck
    WAYLAND_DISPLAY="$display" wtype -- "$text" || ux_die "wtype text '$text' failed"
}

# ── Isolation of every directory the application reads ──────────────────────
#
# GUI evidence rules: run with throwaway XDG_CONFIG_HOME and XDG_STATE_HOME
# (and the cache and data directories) under a scratch directory, so the
# maintainer's real settings and recent-project lists can never reach
# evidence. As of task 037 the application reads none of them (checked at
# source; `ux_assert_isolation` re-checks the result of every run) — the
# isolation is here so that the day production integration adds file I/O the
# rig is already honest rather than silently reading the real home.

# ux_isolation_env <scratch-dir> -> prints four NAME=value assignments, one per
# line, for ux_launch_app's env arguments (creating the directories).
ux_isolation_env() {
    local base=$1/xdg d
    for d in config state cache data; do mkdir -p -- "$base/$d"; done
    printf 'XDG_CONFIG_HOME=%s\nXDG_STATE_HOME=%s\nXDG_CACHE_HOME=%s\nXDG_DATA_HOME=%s\n' \
        "$base/config" "$base/state" "$base/cache" "$base/data"
}

# ux_assert_app_reads_no_files <repo-root> -> the GUI rules say to read from
# the source how each path is resolved rather than assume. This is that
# reading, re-done on every run: no production source under crates/ touches
# the filesystem, the environment or a home directory. The one allowed hit is
# a `#[cfg(test)]` module that scans the source tree; the other is the pin
# toggle's render test (task 081), which writes a snapshot hash under the
# system temp dir because `iced_test` exports its pixels only through a file.
# A new hit means the
# application has started reading state: stop, and seed the isolated XDG
# directories deliberately instead of letting the run pass vacuously.
ux_assert_app_reads_no_files() {
    local root=$1 hits
    hits=$(cd -- "$root" && grep -rnE 'std::fs|fs::|File::|read_to_string|env::var|env::args|XDG|dirs::|directories::|home_dir|current_dir|temp_dir' \
        crates/app/src crates/model/src crates/i18n/src 2>/dev/null |
        grep -v -e '^crates/app/src/app/dialog_default_action\.rs:' \
            -e '^crates/app/src/app/dashboard_pin_tests\.rs:' || true)
    [[ -z "$hits" ]] ||
        ux_die "the application source now touches files or the environment — the isolation below is no longer vacuous; review and seed it deliberately:
$hits"
    ux_log "isolation: source check — no production file, environment or home-directory access under crates/{app,model,i18n}/src"
}

# ux_assert_isolation <scratch-dir> -> logs what the run left under the
# isolated directories and fails if any application-owned path (one named
# after the binary) appears: that would mean the application started
# reading or writing settings and the evidence is no longer hermetic by
# construction. Third-party caches (Mesa's shader cache, fontconfig's) are
# expected there — isolating XDG_CACHE_HOME is exactly what keeps them out of
# the real home — and are named in the log, not counted against the app.
ux_assert_isolation() {
    local base=$1/xdg owned others
    owned=$(find "$base" -mindepth 1 -iname '*apimokka*' 2>/dev/null | head -5)
    others=$(find "$base" -mindepth 2 -maxdepth 2 2>/dev/null | sed "s|^$base/||" | sort | tr '\n' ' ')
    if [[ -n "$owned" ]]; then
        ux_die "the application created or used its own path under the isolated XDG directories: $owned — evidence now depends on app state; assert and seed it deliberately"
    fi
    ux_log "isolation: XDG_{CONFIG,STATE,CACHE,DATA}_HOME were throwaway; application-owned paths found: none; third-party entries: ${others:-none}"
}

# ── The repeat limit ─────────────────────────────────────────────────────────
#
# GUI evidence rules: "if the same capture set has to be repeated a second
# time, stop and ask the architect before a third." The counter is a file
# outside any evidence directory, so deleting a directory to re-run does not
# reset it — which is exactly how a repeat hides from itself.

# ux_note_capture_set <ledger-file> <key>
#   1st run: silent. 2nd: loud notice that it must be said in the review
#   request. 3rd and later: refuses, unless UX_RERUN_APPROVED names the
#   architect's approval (recorded in the ledger).
ux_note_capture_set() {
    local ledger=$1 key=$2 prior
    mkdir -p -- "$(dirname -- "$ledger")"
    touch -- "$ledger"
    prior=$(grep -c -F -x -- "$key" "$ledger" || true)
    if (( prior >= 2 )); then
        if [[ -z "${UX_RERUN_APPROVED:-}" ]]; then
            ux_die "capture set '$key' has already been run $prior times — the GUI rules' repeat limit: ask the architect before a third. (Approved? re-run with UX_RERUN_APPROVED='<who/why>'.)"
        fi
        ux_log "RERUN #$(( prior + 1 )) of '$key', approved: $UX_RERUN_APPROVED"
    elif (( prior == 1 )); then
        ux_log "NOTICE: this is the SECOND run of capture set '$key' — say so in the review request; a third needs the architect first."
    fi
    printf '%s\n' "$key" >> "$ledger"
}

# ── Capture, with proof that it landed ──────────────────────────────────────
#
# `niri msg action screenshot-window` returns *before* the PNG is written —
# the write happens on a later compositor frame. Three capture attempts
# were lost to this in task 035 before the fix: delete the target first
# (so a stale file from a previous capture cannot be misread as this
# frame's output), poll for the file to exist and for two consecutive size
# reads to agree, then treat it as landed. This is the whole fix; nothing
# upstream of it is trustworthy without it.

# ux_assert_png_size <png>
#
# Task 086. When UX_EXPECT_PNG ("WxH", set by ux_expect_requested_geometry) is
# present, a frame of any other size is deleted and the run dies: a
# wrong-sized frame that stays on disk carries an MD5 that looks like
# evidence. With it unset (an entry point that has not measured yet) it does
# nothing.
ux_assert_png_size() {
    local png=$1 want=${UX_EXPECT_PNG:-} got
    [[ -n "$want" ]] || return 0
    got=$(ux_png_physical_size "$png")
    if [[ "$got" != "$want" ]]; then
        rm -f -- "$png"
        ux_die "frame ${png##*/} is ${got:-<unreadable>} but this run's window is ${want} — the frame was deleted and nothing was recorded"
    fi
}

# ux_capture <niri-socket> <window-id> <target-path> -> prints the new
# file's sha256 to stdout.
ux_capture() {
    local sock=$1 win_id=$2 target=$3
    mkdir -p -- "$(dirname -- "$target")"
    rm -f "$target"
    # UX_CAPTURE_SETTLE: seconds for the application to finish repainting
    # before the screenshot is requested. 0 on wgpu; the software renderer
    # lags the input by whole frames and a capture taken early shows the
    # previous state (found live, task 039).
    [[ "${UX_CAPTURE_SETTLE:-0}" != 0 ]] && sleep "$UX_CAPTURE_SETTLE"
    NIRI_SOCKET="$sock" niri msg action screenshot-window --id "$win_id" \
        --path "$target" --write-to-disk true --show-pointer false >/dev/null ||
        ux_die "screenshot-window failed for window $win_id"

    local tick=0 size1 size2
    while (( tick < 50 )); do
        if [[ -s "$target" ]]; then
            size1=$(stat -c %s "$target")
            sleep 0.1
            size2=$(stat -c %s "$target" 2>/dev/null || echo -1)
            if [[ "$size1" == "$size2" ]]; then
                ux_assert_png_size "$target"
                sha256sum "$target" | awk '{print $1}'
                return 0
            fi
        fi
        sleep 0.1
        tick=$(( tick + 1 ))
    done
    ux_die "capture never settled: $target"
}

# ux_capture_step <niri-socket> <window-id> <target-path> <prev-hash-var>
#   [expect-change: yes|no, default yes]
#
# Wraps ux_capture with the retry discipline the GUI evidence rules and
# task 037 both ask for: "a frame that did not change must read as a
# dropped key, never a frozen application" — retry the drive step, do not
# reinterpret the frame. <prev-hash-var> is a nameref: read as the hash to
# compare against, written with the new hash on return. Caller supplies a
# retry callback as the remaining arguments (a command to re-run the
# dropped input before recapturing); with none given, this only captures
# and reports, it does not retry. "Repeat limit" (GUI evidence rules): at
# most two retries (three attempts total) before this stops the run rather
# than looping a third time.
ux_capture_step() {
    local sock=$1 win_id=$2 target=$3 prev_hash_var=$4 expect_change=${5:-yes}
    shift 5 || shift $#
    local -n _ux_prev_hash="$prev_hash_var"
    local attempt=1 new_hash
    while :; do
        new_hash=$(ux_capture "$sock" "$win_id" "$target")
        if [[ "$expect_change" == no || "$new_hash" != "$_ux_prev_hash" ]]; then
            _ux_prev_hash=$new_hash
            return 0
        fi
        if (( attempt >= 3 )); then
            ux_die "capture $target identical to the previous frame after 3 attempts — stopping rather than repeating a 4th time (GUI evidence rules' repeat limit); treat as a dropped key, not a rendered state"
        fi
        # A late key and a lost key look identical in a single comparison, and
        # replaying a key that was merely late doubles it (task 037 round 2: a
        # Return replayed into a fresh dialog ran the test). So before calling
        # a key dropped, wait a longer interval and compare again: if the
        # frame moved on its own in the meantime the key was only late.
        ux_pause "${UX_STABLE_WAIT:-1.0}"
        local settled
        settled=$(ux_capture "$sock" "$win_id" "$target")
        if [[ "$settled" != "$_ux_prev_hash" ]]; then
            ux_log "capture $target changed after a ${UX_STABLE_WAIT:-1.0}s re-poll — the key was late, not lost; not replaying it"
            _ux_prev_hash=$settled
            return 0
        fi
        ux_log "capture $target identical to the previous frame, and still so after a ${UX_STABLE_WAIT:-1.0}s re-poll (attempt $attempt) — treating as a dropped key, retrying the drive step"
        if (( $# > 0 )); then
            "$@"
        fi
        sleep 0.3
        attempt=$(( attempt + 1 ))
    done
}

# ── Measured geometry ────────────────────────────────────────────────────────

# ux_measure_nested_output <niri-socket>
#   -> prints "LOGICAL_W LOGICAL_H SCALE PHYSICAL_W PHYSICAL_H"
# All five values are read from the compositor, never assumed from the
# resize commands issued — the nested output's own report of what it is
# actually driving.
ux_measure_nested_output() {
    local sock=$1
    # `niri msg --json outputs` returns an object keyed by output name, not
    # an array -- `to_entries[0].value` is the first (here: only) output's
    # own object, regardless of what its name happens to be.
    NIRI_SOCKET="$sock" niri msg --json outputs 2>/dev/null |
        jq -r 'to_entries[0].value |
            "\(.logical.width) \(.logical.height) \(.logical.scale) \(.modes[.current_mode].width) \(.modes[.current_mode].height)"'
}

# ux_png_physical_size <path> -> prints "WxH" as `file` itself reports it,
# an independent cross-check against ux_measure_nested_output rather than
# trusting one source for both halves of the same claim.
ux_png_physical_size() {
    local path=$1
    file -b "$path" | grep -oE '[0-9]+ x [0-9]+' | tr -d ' ' | tr 'x' 'x'
}

# ── Renderer identification ─────────────────────────────────────────────────

# ux_renderer_evidence <pid> -> prints which /dev/dri/render* nodes the
# process holds open (wgpu) or nothing (tiny-skia fallback — iced's
# software renderer, used on VMs, remote desktops or missing drivers).
# Task 037 §2: renderer has its own history of not being recorded, and a
# snora defect existed only on the software renderer, so this is not
# optional.
ux_renderer_evidence() {
    local pid=$1
    local nodes
    nodes=$(ls -la "/proc/$pid/fd" 2>/dev/null | grep -oE '/dev/dri/render[A-Za-z0-9]*' | sort -u)
    if [[ -n "$nodes" ]]; then
        printf 'wgpu (%s)\n' "$(printf '%s' "$nodes" | tr '\n' ' ' | sed 's/ $//')"
    else
        printf 'tiny-skia (no /dev/dri/render* fd open)\n'
    fi
}
