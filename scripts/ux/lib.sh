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

# The shell that loaded this library: the one a death must end. A die inside
# `$(...)` (every `prev_hash=$(ux_capture ...)`) used to end only that
# subshell, and the rig carried on with an empty value (task 090 found it:
# a wrong-sized frame was deleted and refused, and the run went on). The
# subshell now also ends its owner, whose TERM trap exits 1 (running the
# caller's EXIT trap, so the nested compositor is still cleaned up).
UX_OWNER_PID=$BASHPID
trap 'exit 1' TERM

# Task 110: a caller may name a function in UX_DIE_EXPLAIN; a death then prints
# whatever that function writes, AFTER its own message and BEFORE it exits. It is
# an explanation, not a rescue: it runs once (the variable is cleared first), its
# failure is ignored, and nothing below it changes: the run still ends here, the
# owner shell is still told to, and no trap is skipped.
#
# Task 111: the hook speaks at EVERY death while it is armed, so it must be able to
# tell which death it is at. A death that means something specific says so with
# `UX_DIE_KIND=<kind> ux_die ...` (an assignment scoped to that one call), and the
# hook reads UX_DIE_KIND; it is not guessed from the message's wording, which can
# change. Only `frame-never-left` (ux_await_frame: the key's effect never appeared) is
# used so far. A name that is not a function is said, once, not skipped silently.
ux_die() {
    printf '[ux] ERROR: %s\n' "$1" >&2
    if [[ -n "${UX_DIE_EXPLAIN:-}" ]]; then
        local explain=$UX_DIE_EXPLAIN
        UX_DIE_EXPLAIN=
        if declare -F "$explain" >/dev/null 2>&1; then
            "$explain" >&2 2>/dev/null || true
        else
            printf '[ux] (UX_DIE_EXPLAIN names "%s", which is not a function: no explanation)\n' "$explain" >&2
        fi
    fi
    [[ "$BASHPID" == "$UX_OWNER_PID" ]] || kill -TERM "$UX_OWNER_PID" 2>/dev/null
    exit 1
}

# ux_timing_begin
#   Task 110: one line, taken BEFORE the application launches, for ux_timing_write
#   to read back: `<ISO-8601 UTC> <epoch ms> <UX_APP_WAYLAND_DEBUG, or unset>`.
ux_timing_begin() {
    local wire=${UX_APP_WAYLAND_DEBUG:-unset}
    printf '%s %s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$(date -u +%s%3N)" "${wire//[^A-Za-z0-9_.-]/_}"
}

# ux_timing_write <begin-line>
#   Prints the run's timing record for `manifest.sh --timing`: when it started and
#   ended (UTC), how long it took, and whether the application's wire log was on.
#   A RECORD, not a budget: nothing here compares the number with anything.
ux_timing_write() {
    local iso0 ms0 wire iso1 ms1 d
    read -r iso0 ms0 wire <<<"$1"
    [[ "$ms0" =~ ^[0-9]+$ ]] || ux_die "ux_timing_write: no valid begin line ('$1')"
    iso1=$(date -u +%Y-%m-%dT%H:%M:%SZ); ms1=$(date -u +%s%3N)
    d=$((ms1 - ms0))
    printf 'timing: started %s, ended %s, elapsed %d.%03d s\n' "$iso0" "$iso1" "$((d / 1000))" "$((d % 1000))"
    if [[ "$wire" == 1 ]]; then
        printf 'application wire log: on (UX_APP_WAYLAND_DEBUG=1)\n'
    else
        printf 'application wire log: off (UX_APP_WAYLAND_DEBUG=%s)\n' "$wire"
    fi
}

# ux_app_wire_log
#   The application's wire log, if this run has one: UX_APP_WAYLAND_DEBUG=1 AND
#   UX_APP_STDERR naming a readable file (that is where WAYLAND_DEBUG writes).
#   Prints the path, or nothing. It never turns the log on.
ux_app_wire_log() {
    [[ "${UX_APP_WAYLAND_DEBUG:-}" == 1 && -n "${UX_APP_STDERR:-}" && -r "${UX_APP_STDERR}" ]] &&
        printf '%s\n' "$UX_APP_STDERR"
    return 0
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

# ux_assert_session_unlocked
#
# While the owner's session is locked niri still ANSWERS layout actions (exit
# 0) and does nothing with them: the host window stays tiled at 1042x1144 and
# the run dies in task 086's read-back with "the three actions returned 0", which
# says nothing about the cause (task 090 hit this). The lock is a fact about the
# session, so it is read from the session (logind's LockedHint) and refused
# before anything is launched. An unreadable hint is "unknown", not locked.
ux_assert_session_unlocked() {
    local hint
    hint=$(loginctl show-session "${XDG_SESSION_ID:-auto}" -p LockedHint --value 2>/dev/null) || return 0
    if [[ "$hint" == yes ]]; then
        ux_die "the owner's session is locked (logind LockedHint=yes): niri accepts layout actions and ignores them, so the rig cannot place its window. Nothing was launched. Run it with the session unlocked."
    fi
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
# So the rig measures first and records what it saw. Task 092 (the architect's
# review of 090): it USED to refuse above a line; it now WARNS. The evidence:
# both failures task 090 found (a typed "l" read as a caret blink, a hidden
# window's stale frames) happened under the line; the line's rationale - keys
# landing on the wrong control - is what the waits (ux_await_frame) now
# prevent, by deadline and loud death, naming the state; and the guard stopped
# every run that could have shown the rig failing above it, besides blocking an
# owner-approved run. The reading is still taken, recorded in the
# <name>-MACHINE.env record and printed in the run header; quote it in review
# requests. The rig still does not wait for the machine to go quiet, does not
# retry, and reads nothing of any other project (their locks are theirs).

# The line below is only where the WARNING starts. It is a guess from two data
# points (runs failed at 15.0-15.8 and one passed at 2.87 before the waits
# existed; 32 cores, so it is about competing work, not cores).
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
# Measure, record, WARN above the line - never refuse (task 092). Call it first
# in every entry point, before anything is launched, so the reading describes
# the machine the run started on.
#
# The record is written either way, as KEY=value lines:
#   MACHINE_LOAD_1MIN, MACHINE_GPU_BUSY_PERCENT, MACHINE_RENDER_HOLDERS,
#   MACHINE_LOAD_LINE, MACHINE_VERDICT (ok | warning)
# "warning" = above the line, or the load could not be read. The deadline in
# ux_await_frame is the correctness guard now; this is information.
ux_machine_guard() {
    local record=${1:-} load gpu holders verdict=ok
    read -r load gpu holders < <(ux_machine_readings)
    if [[ "$load" == unknown ]]; then
        verdict=warning
    elif awk -v l="$load" -v m="$UX_LOAD_LINE" 'BEGIN { exit !(l + 0 > m + 0) }'; then
        verdict=warning
    fi
    if [[ -n "$record" ]]; then
        mkdir -p -- "$(dirname -- "$record")"
        {
            printf 'MACHINE_LOAD_1MIN=%s\n' "$load"
            printf 'MACHINE_GPU_BUSY_PERCENT=%s\n' "$gpu"
            printf 'MACHINE_RENDER_HOLDERS=%s\n' "$holders"
            printf 'MACHINE_LOAD_LINE=%s (a warning line, not a refusal)\n' "$UX_LOAD_LINE"
            printf 'MACHINE_VERDICT=%s\n' "$verdict"
        } > "$record"
    fi
    ux_log "machine: load ${load} (warning line ${UX_LOAD_LINE}), GPU busy ${gpu}%, render-node holders ${holders}: ${verdict}"
    if [[ "$verdict" == warning ]]; then
        if [[ "$load" == unknown ]]; then
            ux_log "WARNING: the 1-minute load average could not be read (${UX_LOADAVG_FILE:-/proc/loadavg}); running anyway - the waits' deadline is the guard"
        else
            ux_log "WARNING: load ${load} is above ${UX_LOAD_LINE}: something else is using this machine. Running anyway - a wait that times out dies naming the state and captures nothing. Quote this load in the review request."
        fi
    fi
    return 0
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
    # Task 097: UX_APP_STDERR=<file> keeps the application's stderr (for
    # WAYLAND_DEBUG=client, which logs every event the app receives). Unset, it is
    # discarded, as before.
    # Task 103: UX_APP_WAYLAND_DEBUG=1 gives THE APPLICATION ALONE WAYLAND_DEBUG=client
    # (not the nested compositor, the shield or wtype, which inherit a shell's), so a
    # run can show what the compositor advertised to it (e.g. repeat_info).
    local debug_env=()
    [[ "${UX_APP_WAYLAND_DEBUG:-}" == 1 ]] && debug_env=(WAYLAND_DEBUG=client)
    env "$@" "${debug_env[@]}" "$binary" >/dev/null 2>>"${UX_APP_STDERR:-/dev/null}" &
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
    # Task 103 (D-96): the belt. A config that leaves key repeat on can turn one
    # keystroke into several (a Tab held past the compositor's 600 ms delay, which
    # winit then repeats client-side, never touching the wire), so a nested
    # compositor is not started without it, whatever wrote the config.
    ux_nested_config_disables_key_repeat "$cfg" ||
        ux_die "the nested compositor's config $cfg does not disable key repeat (repeat-rate 0): a rig that can send a held key can photograph something nobody asked for (task 103, D-96); call ux_nested_disable_key_repeat on it"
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

# ── Key repeat (task 103, D-96) ─────────────────────────────────────────────
#
# D-96 was one rig keystroke arriving as several. Under load a Tab stayed down
# past the compositor's repeat delay (`repeat_info(25, 600)`); winit then
# synthesises repeats on a client-side timer, so they never appear on the wire,
# and the application treats each as a fresh Tab (`repeat: true` is passed
# straight through for Tab by design). The rig sends discrete keystrokes and
# never intends a hold, so every nested compositor is configured with
# `repeat-rate 0`: niri then advertises `repeat_info(0, ..)`, winit reads
# `RepeatInfo::Disable` and never arms the timer. The manifest says so for
# every entry point whose config carries it, read back from the config itself.

UX_NESTED_KEY_REPEAT_KDL='input {
    keyboard {
        repeat-rate 0
    }
}'

# ux_nested_disable_key_repeat <config-file>: append the block.
ux_nested_disable_key_repeat() {
    printf '\n%s\n' "$UX_NESTED_KEY_REPEAT_KDL" >>"$1"
}

# ux_nested_config_disables_key_repeat <config-file>: exit 0 if it does.
# Task 104: the line must come after an `input {` line and a `keyboard {` line, so a
# bare `repeat-rate 0` pasted anywhere does not pass. This is an ORDER check, not a
# KDL parser (it does not check nesting or that the blocks are still open), and is
# not meant to become one: the only writer is ux_nested_disable_key_repeat, which
# writes the whole block, and `niri validate` accepts it.
ux_nested_config_disables_key_repeat() {
    [[ -r "$1" ]] || return 1
    awk '
        /^[[:space:]]*input[[:space:]]*\{/ { in_input = 1 }
        in_input && /^[[:space:]]*keyboard[[:space:]]*\{/ { in_keyboard = 1 }
        in_keyboard && /^[[:space:]]*repeat-rate[[:space:]]+0[[:space:]]*$/ { found = 1 }
        END { exit !found }
    ' "$1"
}

# ux_key_repeat_provenance <config-file>: what the manifest says about key repeat,
# from the config the compositor was started with, never from a promise.
ux_key_repeat_provenance() {
    if ux_nested_config_disables_key_repeat "$1"; then
        printf 'key repeat: disabled (repeat-rate 0 in the nested compositor'"'"'s config: no repeat is advertised, so a held key cannot be synthesised)\n'
    else
        printf 'key repeat: not controlled (the nested compositor'"'"'s config does not set repeat-rate 0)\n'
    fi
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

# ── A static window (task 092, default since task 101) ──────────────────────
#
# The owner recommended twice that the rig use a static window, not a floating
# one; their standing instruction is to keep the host window static and never
# float it. Task 090's report said "height cannot be set to 720: the tile is the
# workspace's height". Measured (window-state-experiment.log, task 092): FALSE.
# `set-window-height --id` takes effect on a lone tiled window: the host read
# the window back as tiled 1280x720 (and 1280x700, 1280x600) with the tile size
# equal to the window size.
#
# TILED IS THE DEFAULT (task 101, D-97). It was not at first: in task 092 the
# `02-settings` frame differed (a 120x44 px outline on the Language pill), and
# re-baselining is not ours to do. Task 099 found that outline was the host
# pointer sitting over the nested window, not the window state; with the pointer
# controlled (the shield, tasks 099/100) tiled reproduces all six baseline
# frames byte-for-byte: four runs, `d99a`, `d99b`, `d100a`, `d100b`. So the
# window the owner asked for is now the one a run gets without asking.
#
# FLOATING remains, for two reasons: `UX_HOST_HIDE=1` (hidden mode, an opt-in
# for work that must stay out of the owner's sight) needs it, and the 086 guard
# (the host's answer read back, retried for a late resize, a death naming both
# sizes) is exercised on it and must stay exercised. Ask for it with
# `UX_HOST_WINDOW=floating`. An unknown value is still refused.
#
# The 086 guard is not weakened by any of this: `ux_assert_host_window_size` and
# `ux_host_float_and_resize` are not edited; the floating path still uses them.

# ux_assert_host_tiled_size <host-window-id> <logical-width> <logical-height>
ux_assert_host_tiled_size() {
    local id=$1 width=$2 height=$3 got
    got=$(ux_host_window_geometry "$id")
    [[ "$got" == "tiled $width $height" ]] ||
        ux_die "host window $id is '${got}' (state width height), not 'tiled $width $height' — the niri actions returned 0 but the window is not the size the run asked for, so nothing was captured"
}

# ux_host_tile_and_resize <host-window-id> <logical-width> <logical-height>
ux_host_tile_and_resize() {
    local id=$1 width=$2 height=$3
    [[ "${UX_HOST_HIDE:-}" != 1 ]] ||
        ux_die "UX_HOST_HIDE=1 needs the floating window, so it also needs UX_HOST_WINDOW=floating: hidden mode is an opt-in on top of an opt-in, and not for evidence (D-88)"
    ux_log "host: holding tiled window $id at ${width}x${height} (logical, host scale)"
    niri msg action set-window-width --id "$id" "$width" ||
        ux_die "set-window-width failed for host window $id"
    niri msg action set-window-height --id "$id" "$height" ||
        ux_die "set-window-height failed for host window $id"
    local tick=0 max=${UX_HOST_SETTLE_TICKS:-40} got=
    while (( tick < max )); do
        got=$(ux_host_window_geometry "$id")
        [[ "$got" == "tiled $width $height" ]] && break
        sleep 0.25
        tick=$(( tick + 1 ))
    done
    ux_assert_host_tiled_size "$id" "$width" "$height"
    ux_log "host: read back — window $id is tiled at ${width}x${height} (after $tick poll(s))"
}

# ux_host_place_window <host-window-id> <logical-width> <logical-height>
# The entry points call this: tiled by default (task 101), floating on request
# (UX_HOST_WINDOW=floating).
ux_host_place_window() {
    case "${UX_HOST_WINDOW:-tiled}" in
        tiled) ux_host_tile_and_resize "$@" ;;
        floating) ux_host_float_and_resize "$@" ;;
        *) ux_die "UX_HOST_WINDOW='${UX_HOST_WINDOW}': expected tiled or floating" ;;
    esac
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
    # Task 123 (D-110): the scale the FRAMES are rendered at is the NESTED output's own, read
    # back from the nested compositor just now: not `scale` above, which is the HOST's. They are
    # both 1.2 in every configuration but the 200% one, which is the only place it matters, so a
    # frame comparison that took the host's would pass everywhere it is cheap to test.
    # Unreadable is a death, never 1.2 (D-77).
    awk -v n="$ns" 'BEGIN { exit !(n ~ /^[0-9]+([.][0-9]+)?$/ && n + 0 > 0) }' ||
        ux_die "could not read the nested output's scale (read '${ns:-nothing}'), so a blinking caret cannot be told from a redraw — nothing was captured"
    ux_log "geometry: asked ${width}x${height} host-logical at host scale ${scale}; nested output read back ${pw}x${ph} physical at nested scale ${ns} (expected ${ew}x${eh}); frames must be ${pw}x${ph}"
    export UX_EXPECT_PNG="${pw}x${ph}"
    export UX_NESTED_SCALE="$ns"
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

# ux_forget_empty_capture_set <ledger-file> <key> <out-dir> <name>
#
# Task 092: a run that wrote no frame is not a repeat. The repeat limit exists
# to stop captures being redone until they look right; a start that died before
# the first deliverable (a deadline, a refused window) produced nothing to
# redo. Removes the LAST ledger line equal to <key> when <out-dir> holds no
# "<name>-*.png". A run that wrote even one frame stays counted.
ux_forget_empty_capture_set() {
    local ledger=$1 key=$2 out_dir=$3 name=$4 n
    compgen -G "$out_dir/${name}-*.png" >/dev/null && return 0
    [[ -f "$ledger" ]] || return 0
    n=$(grep -n -F -x -- "$key" "$ledger" | tail -1 | cut -d: -f1)
    [[ -n "$n" ]] || return 0
    sed -i "${n}d" "$ledger"
    ux_log "no frame was written: this run is not counted against '$key'"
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

# ── Waiting for a state, never for a duration (task 090) ────────────────────
#
# `sleep 0.3` is not a synchronisation. Every key the rig sends is followed by
# a wait on what the application then LOOKS like: the frame must leave the one
# it showed before the key, and then hold still. The signal is the only one the
# application offers from outside — its pixels — and what it cannot see is
# written down in README.md ("What a wait can and cannot see").
#
# Nothing here is replayed. A key that merely arrived late is doubled by a
# replay (a Return replayed into a fresh dialog once ran the test), and a key
# that was lost is no different, to the rig, from one that is late: both are
# "the frame has not moved yet". So there is one rule: wait up to a deadline,
# and past it stop, loudly, with nothing captured.
#
#   UX_WAIT_DEADLINE   seconds a state may take (default 15, times UX_PAUSE_SCALE).
#                      A deadline, not a pause: a state that arrives is taken at
#                      once, whatever this is set to.
#   UX_SETTLE_POLLS    consecutive identical frames that count as "holding
#                      still" (default 3; a poll is a screenshot, ~0.3 s).

# The last frame a wait settled on, as a file: the next wait asks "is this still
# that screen?" of it, not only "is this the same hash?" (see _ux_alike).
UX_SETTLED_FRAME=
UX_LIB_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)

# _ux_alike <frame-a> <frame-b> — do the two frames show the same screen: identical, or
# differing only inside a caret-shaped box (at most 5/3 wide and 40/3 to 40 tall in LOGICAL px,
# times the nested scale: 2, 16 and 48 physical px at 1.2; iced blinks the caret of a focused
# text field, a 1-2 x 21 px column there, so a hash of the whole frame alternates between two
# values with nothing having happened).
#
# THREE answers, not two (task 118, D-106):
#   exit 0  alike       the probe ran and the frames are the same screen
#   exit 1  not alike   the probe ran and they differ
#   exit 2  CANNOT COMPARE  the probe did not run or did not answer (Pillow is missing, a
#                       frame is unreadable, the output is not one of the probe's words)
# Until task 118 the third was folded into the second, so "I could not look" read as "they
# differ". Each caller says what it does with exit 2; `if _ux_alike …` callers see it as
# false, i.e. as before:
#   ux_await_frame (the settled-frame test, the candidate run) and ux_evidence_capture: the
#     frames are compared by HASH first, so the probe only ever adds a tolerance for a caret.
#     Without it two frames whose bytes differ are "changed": the exact reading, and the
#     conservative one (a focused text field then never "holds still" and the wait dies
#     saying so; the deliverable capture refuses rather than accepts). Right for them.
#   ux_await_effect: NOT right, because there "changed" becomes a positive claim recorded in
#     the evidence. It reads exit 2 itself and never reports `seen` on it.
# What this cannot see: a real change that small. Without Pillow there is no tolerance, said
# once in the log.
#
# THE SCALE (task 123, D-110): "caret-shaped" is a size in logical pixels times the scale the
# frames were rendered at, which is `UX_NESTED_SCALE`, exported by ux_expect_requested_geometry
# from the NESTED output it reads back (not the host's: at the 200% combination they are 1.2 and
# 2.4, and the 1.2 one made every blinking caret look like a redraw, task 122's death). Unset or
# not a positive number is a death naming what is missing: the rig does not default to 1.2.
_ux_alike() {
    local out rc
    awk -v n="${UX_NESTED_SCALE:-}" 'BEGIN { exit !(n ~ /^[0-9]+([.][0-9]+)?$/ && n + 0 > 0) }' ||
        ux_die "UX_NESTED_SCALE is '${UX_NESTED_SCALE:-}', not a positive number: the nested output's scale was never read (ux_expect_requested_geometry sets it), so a caret cannot be told from a redraw and no scale is guessed"
    out=$(python3 -I "$UX_LIB_DIR/frame-probe.py" diff "$1" "$2" "$UX_NESTED_SCALE" 2>/dev/null); rc=$?
    if (( rc == 3 )); then
        [[ -n "${UX_WARNED_NO_PILLOW:-}" ]] || { UX_WARNED_NO_PILLOW=1; ux_log "Pillow is not installed: a blinking caret will not be tolerated (python3 -m pip install Pillow)"; }
        return 2
    fi
    (( rc == 0 )) || return 2
    case "$out" in
        same|alike*) return 0 ;;
        different*)  return 1 ;;
        *)           return 2 ;;
    esac
}

# ux_app_min_size -> prints "W H": the application's window floor, read from the one place it
# is defined (`MIN_SIZE` in crates/app/src/main.rs), never typed out here (task 119, D-77: the
# rig kept saying 880x700 for a month after the floor rose to 1040x700, and the run the programme
# was committed to would have asked for a window the application refuses). A line that is not the
# expected shape is a death, not a default: a guessed floor is the defect.
ux_app_min_size() {
    local main="$UX_LIB_DIR/../../crates/app/src/main.rs" line w h
    [[ -r "$main" ]] || ux_die "cannot read $main to find the window floor (MIN_SIZE)"
    line=$(grep -E '^const MIN_SIZE: iced::Size = iced::Size::new\([0-9.]+, *[0-9.]+\);' "$main" | head -1)
    [[ -n "$line" ]] || ux_die "no 'const MIN_SIZE: iced::Size = iced::Size::new(W, H);' line in $main: the window floor cannot be read, and is not guessed"
    w=$(sed -E 's/.*Size::new\(([0-9.]+), *([0-9.]+)\);.*/\1/' <<<"$line"); w=${w%.0}
    h=$(sed -E 's/.*Size::new\(([0-9.]+), *([0-9.]+)\);.*/\2/' <<<"$line"); h=${h%.0}
    [[ "$w" =~ ^[0-9]+$ && "$h" =~ ^[0-9]+$ ]] || ux_die "MIN_SIZE in $main is not whole pixels ('$w' x '$h'): refusing to guess"
    printf '%s %s\n' "$w" "$h"
}

# ux_require_frame_comparator — dies unless `_ux_alike` can answer. For the entry point
# whose evidence records what the application visibly did (walkthrough.sh), so a machine
# that cannot compare is found BEFORE a participant is in the room, not as `unknown` rows
# in their session. Task 118.
ux_require_frame_comparator() {
    python3 -I "$UX_LIB_DIR/frame-probe.py" check >/dev/null 2>&1 ||
        ux_die "this entry point records whether each action visibly changed the screen, and the frame comparator needs Pillow, which is not installed (python3 -m pip install Pillow). Nothing was started."
}

# ux_await_frame <niri-socket> <window-id> <checkpoint-path> <prev-hash-var>
#   <state> [change|quiet]
#
# change (default): wait until the frame is NOT the screen the last wait settled
#   on and has then held still for UX_SETTLE_POLLS polls. quiet: wait only for
#   it to hold still (used when nothing was sent, or no change is expected).
# "Same screen" is _ux_alike, not byte equality: see there (the caret).
# On success <prev-hash-var> holds the settled frame's hash and the checkpoint
# file is that frame. On the deadline: <state> is named, what was seen instead
# is named, the checkpoint is deleted, and the run ends.
ux_await_frame() {
    local sock=$1 win_id=$2 ckpt=$3 prev_var=$4 state=$5 want=${6:-change}
    local -n _aw_prev="$prev_var"
    local deadline need start now elapsed hash cand= run=0 polls=0 same_as_before
    local cand_file; cand_file="$(dirname -- "$ckpt")/.candidate.png"
    [[ -n "$UX_SETTLED_FRAME" ]] || UX_SETTLED_FRAME="$(dirname -- "$ckpt")/.settled.png"
    deadline=$(awk -v d="${UX_WAIT_DEADLINE:-15}" -v k="${UX_PAUSE_SCALE:-1}" 'BEGIN { print d * k }')
    need=${UX_SETTLE_POLLS:-3}
    start=$(date +%s.%N)
    local -A distinct=()
    while :; do
        hash=$(ux_capture "$sock" "$win_id" "$ckpt") || exit 1
        [[ -n "$hash" ]] || ux_die "waiting for $state: the capture returned no hash"
        polls=$(( polls + 1 ))
        distinct[$hash]=1
        same_as_before=no
        if [[ "$want" == change && -n "$_aw_prev" ]]; then
            if [[ "$hash" == "$_aw_prev" ]] || { [[ -s "$UX_SETTLED_FRAME" ]] && _ux_alike "$UX_SETTLED_FRAME" "$ckpt"; }; then
                same_as_before=yes
            fi
        fi
        if [[ "$same_as_before" == yes ]]; then
            cand= run=0        # still (or again) the screen from before the key
        elif [[ -n "$cand" ]] && { [[ "$hash" == "$cand" ]] || _ux_alike "$cand_file" "$ckpt"; }; then
            run=$(( run + 1 ))
        else
            cand=$hash run=1
            cp -f -- "$ckpt" "$cand_file"
        fi
        if (( run >= need )); then
            _aw_prev=$hash
            cp -f -- "$ckpt" "$UX_SETTLED_FRAME"
            rm -f -- "$cand_file"
            return 0
        fi
        now=$(date +%s.%N)
        elapsed=$(awk -v a="$start" -v b="$now" 'BEGIN { printf "%.1f", b - a }')
        if awk -v e="$elapsed" -v d="$deadline" 'BEGIN { exit !(e >= d) }'; then
            break
        fi
        sleep 0.1
    done
    rm -f -- "$ckpt" "$cand_file"
    if [[ -z "$cand" ]]; then
        UX_DIE_KIND=frame-never-left ux_die "waiting for: $state — the frame never left ${_aw_prev:0:12} in ${elapsed}s ($polls polls). Captured nothing (checkpoint removed). Either the key was lost or the application did not respond; the rig does not tell the two apart and does not replay."
    fi
    ux_die "waiting for: $state — the frame changed but never held still for $need polls in ${elapsed}s ($polls polls, ${#distinct[@]} distinct frames). Something keeps redrawing. Captured nothing (checkpoint removed)."
}

# ux_await_effect <niri-socket> <window-id> <target-path> <previous-frame> [window-seconds]
#
# Task 117 (D-86). For the driver that records a participant's session, where an action
# may legitimately do NOTHING and "unchanged" is itself a finding: capture until the
# frame is not the previous step's (_ux_alike, so a blinking caret is not an effect), or
# <window-seconds> (UX_EFFECT_WINDOW, 1.5) have passed. It replaces a fixed pause after the
# action, which was too short on a slow machine and too long on every other.
#   exit 0  the frame left the previous one: the comparator RAN and said not-alike (or the
#           frames are not even byte-equal AND the comparator said so). Prints its hash.
#   exit 3  nothing left it within the window; prints the hash of the last frame. This is
#           NOT a failure and NOT proof the action did nothing: it says "nothing was seen in
#           <window> s". Byte-identical frames count as "not left" with no comparator at all.
#   exit 4  UNKNOWN: the bytes differ and the comparator cannot compare (D-106), so whether
#           the screen changed or a caret blinked is not known. Never `seen`. Prints the hash.
#   exit 5  UNKNOWN: there is no previous frame to compare with. Never `seen`. Prints the hash.
#   other   a capture failed (the run ends).
# What it cannot see, and what a wrong signal looks like: the frame leaving the previous one
# is the only signal, so an action whose first paint is a half-drawn intermediate state is
# "arrived" at once and the caller's stillness check (D-96's mechanism, unchanged here)
# decides when it is done. A late application therefore shows as exit 3 followed by a
# `changed` frame at the NEXT step, never as a wrong frame filed under this one silently.
ux_await_effect() {
    local sock=$1 win_id=$2 target=$3 previous=$4 window=${5:-${UX_EFFECT_WINDOW:-1.5}}
    local start now hash elapsed
    start=$(date +%s.%N)
    while :; do
        hash=$(ux_capture "$sock" "$win_id" "$target") || exit 1
        if [[ ! -s "$previous" ]]; then
            printf '%s\n' "$hash"; return 5
        fi
        if ! cmp -s -- "$previous" "$target"; then   # identical bytes need no comparator
            local alike_rc=0
            _ux_alike "$previous" "$target" || alike_rc=$?
            case $alike_rc in
                0) ;;                                        # a caret: the same screen
                1) printf '%s\n' "$hash"; return 0 ;;       # the comparator ran: it left
                *) printf '%s\n' "$hash"; return 4 ;;       # it could not look: unknown
            esac
        fi
        now=$(date +%s.%N)
        elapsed=$(awk -v a="$start" -v b="$now" 'BEGIN { printf "%.1f", b - a }')
        if awk -v e="$elapsed" -v d="$window" 'BEGIN { exit !(e >= d) }'; then
            printf '%s\n' "$hash"; return 3
        fi
    done
}

# ux_evidence_capture <niri-socket> <window-id> <target-path> <prev-hash-var>
#
# The deliverable capture. It follows a wait that has already settled on this
# frame, so it must show the same screen (_ux_alike; byte for byte unless a
# caret blinks in it): if it does not, the window moved after it was "settled"
# and the file is deleted, nothing recorded. (With an empty <prev-hash-var> —
# the very first frame — there is nothing to compare and it behaves as a plain
# capture.)
ux_evidence_capture() {
    local sock=$1 win_id=$2 target=$3 prev_var=$4
    local -n _ev_prev="$prev_var"
    local hash
    hash=$(ux_capture "$sock" "$win_id" "$target") || exit 1
    if [[ -n "$_ev_prev" && "$hash" != "$_ev_prev" ]]; then
        if ! { [[ -s "$UX_SETTLED_FRAME" ]] && _ux_alike "$UX_SETTLED_FRAME" "$target"; }; then
            rm -f -- "$target"
            ux_die "the frame for ${target##*/} (${hash:0:12}) is not the screen the last wait settled on (${_ev_prev:0:12}): the window moved after it held still. Deleted; nothing recorded."
        fi
    fi
    _ev_prev=$hash
    [[ -z "$UX_SETTLED_FRAME" ]] || cp -f -- "$target" "$UX_SETTLED_FRAME"
}

# ux_window_title <niri-socket> <app-pid> -> the nested window's title.
ux_window_title() {
    NIRI_SOCKET="$1" niri msg --json windows 2>/dev/null |
        jq -r --argjson pid "$2" '[.[] | select(.pid == $pid)][0].title // empty'
}

# ux_await_title <niri-socket> <app-pid> <glob> <state>
#
# The one signal that is not a pixel: App::title() is "<workspace> — apimokka"
# only once a workspace is open. Waits for a title matching <glob>; the same
# deadline and the same loud death.
ux_await_title() {
    local sock=$1 pid=$2 glob=$3 state=$4 title= start now elapsed
    local deadline; deadline=$(awk -v d="${UX_WAIT_DEADLINE:-15}" -v k="${UX_PAUSE_SCALE:-1}" 'BEGIN { print d * k }')
    start=$(date +%s.%N)
    while :; do
        title=$(ux_window_title "$sock" "$pid")
        # shellcheck disable=SC2053
        [[ "$title" == $glob ]] && return 0
        now=$(date +%s.%N)
        elapsed=$(awk -v a="$start" -v b="$now" 'BEGIN { printf "%.1f", b - a }')
        awk -v e="$elapsed" -v d="$deadline" 'BEGIN { exit !(e >= d) }' && break
        sleep 0.1
    done
    ux_die "waiting for: $state — the window title never matched '$glob' in ${elapsed}s; it was '${title:-<empty>}'."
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

# ── A pointer that never reaches the application (task 099, D-90 / D-91) ────
#
# The nested compositor hands the host's pointer to whatever surface is under
# it. The host places the nested window where the owner's mouse may be resting,
# so a frame depended on an input nobody controlled or recorded: tiled,
# `02-settings` came back with the Language pick_list's border painted by iced's
# hover style (312 px). `pointer-shield/pointer-shield.c` maps a fully
# transparent overlay-layer surface over the whole nested output. It is topmost,
# so it takes pointer focus and the application never gets an enter or a
# motion; it asks for no keyboard focus, so the application keeps it. It is
# also an instrument: its log says whether the host's pointer was over the
# window at all, which a frame that matches its baseline cannot.
#
# DEFAULT ON (task 100); `UX_POINTER_SHIELD=0` is the documented escape and the
# frames are then not evidence-grade. The manifest says which it was and what the
# shield saw (`ux_pointer_provenance`), so a reviewer need not know a side log
# exists. A shield that cannot be built or does not map still kills the run: an
# unshielded run must never be mistaken for a shielded one.

_ux_shield_escape="set UX_POINTER_SHIELD=0 to run without it (the frames are then not evidence-grade)"

# ux_pointer_shield_wanted: status 0 = start the shield (unset or 1), 1 = do not
# (0). Anything else is refused, not guessed at.
ux_pointer_shield_wanted() {
    case "${UX_POINTER_SHIELD:-1}" in
        1) return 0 ;;
        0) return 1 ;;
        *) ux_die "UX_POINTER_SHIELD must be 1 (the default) or 0, not '${UX_POINTER_SHIELD}'" ;;
    esac
}

# ux_build_pointer_shield <out-dir> -> prints the built binary's path.
ux_build_pointer_shield() {
    local out_dir=$1 src
    src="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/pointer-shield"
    local tool
    for tool in wayland-scanner gcc pkg-config; do
        command -v "$tool" >/dev/null 2>&1 || ux_die "the pointer shield needs $tool to build (not found); $_ux_shield_escape"
    done
    pkg-config --exists wayland-client || ux_die "the pointer shield needs the wayland-client development files (pkg-config wayland-client); $_ux_shield_escape"
    local work="$out_dir/_pointer-shield"
    mkdir -p -- "$work"
    wayland-scanner client-header "$src/wlr-layer-shell-unstable-v1.xml" "$work/wlr-layer-shell-client-protocol.h" &&
        wayland-scanner private-code "$src/wlr-layer-shell-unstable-v1.xml" "$work/layer-protocol.c" &&
        wayland-scanner private-code "$src/xdg-shell.xml" "$work/xdg-protocol.c" ||
        ux_die "wayland-scanner failed on the vendored protocol XML; $_ux_shield_escape"
    # shellcheck disable=SC2046 # pkg-config prints several words on purpose
    gcc -O1 -Wall -Wextra -I"$work" -o "$work/pointer-shield" "$src/pointer-shield.c" \
        "$work/layer-protocol.c" "$work/xdg-protocol.c" $(pkg-config --cflags --libs wayland-client) ||
        ux_die "the pointer shield did not compile; $_ux_shield_escape"
    printf '%s\n' "$work/pointer-shield"
}

# ux_start_pointer_shield <nested-display> <out-dir> -> prints "<pid> <log>".
# Dies unless the overlay mapped (READY in its log) within 10 s: a shield that
# did not map is a run with an uncontrolled pointer, and must not look like one
# that was controlled.
ux_start_pointer_shield() {
    local display=$1 out_dir=$2 bin log pid
    bin=$(ux_build_pointer_shield "$out_dir") || exit 1
    log="$out_dir/_pointer-shield.log"
    # A stale READY from an earlier run in this directory must not pass for this one.
    rm -f -- "$log"
    WAYLAND_DISPLAY="$display" "$bin" "$log" >/dev/null 2>&1 &
    pid=$!
    local tick=0 max=${UX_SHIELD_SETTLE_TICKS:-40}
    while (( tick < max )); do
        grep -q '^READY' "$log" 2>/dev/null && break
        grep -q '^error' "$log" 2>/dev/null && ux_die "the pointer shield failed: $(grep '^error' "$log" | head -1); $_ux_shield_escape"
        ux_process_alive "$pid" || ux_die "the pointer shield exited before it mapped (see $log); $_ux_shield_escape"
        sleep 0.25
        tick=$(( tick + 1 ))
    done
    grep -q '^READY' "$log" 2>/dev/null || ux_die "the pointer shield did not map within $(( max / 4 )) s (see $log); $_ux_shield_escape"
    ux_log "pointer shield pid $pid mapped: $(grep '^READY' "$log")"
    printf '%s %s\n' "$pid" "$log"
}

# ux_stop_pointer_shield <pid> <log>: stop it and print what it saw.
ux_stop_pointer_shield() {
    local pid=$1 log=$2
    [[ -n "$pid" ]] || return 0
    ux_kill_app "$pid"
    ux_log "pointer shield saw: $(grep -E '^(pointer-enter|summary)' "$log" 2>/dev/null | tr '\n' ';')"
}

# ux_pointer_provenance [<shield-log>]: what the manifest must say about the
# pointer. Without a log (the shield is off) it is a plain
# "uncontrolled"; with one, what the shield saw, as it logged it.
#
# A shield that mapped and saw NO enter is not a failure and must not read like
# one: the owner's mouse was elsewhere, so nothing in the frames could have
# depended on it either way. It is said as what it is.
ux_pointer_provenance() {
    local log=${1:-}
    if [[ -z "$log" ]]; then
        printf 'pointer: uncontrolled (UX_POINTER_SHIELD=0)\n'
        return 0
    fi
    printf 'pointer: controlled (the host pointer did not reach the application: a transparent overlay took it before the application started)\n'
    grep -m1 '^READY' "$log" 2>/dev/null | sed 's/^/shield: /'
    if grep -q '^pointer-enter' "$log" 2>/dev/null; then
        grep '^pointer-enter' "$log"
    else
        printf 'no pointer-enter: the host pointer was not over the window, so nothing here could have depended on it\n'
    fi
    grep -m1 '^summary' "$log" 2>/dev/null || printf 'summary: not written (the shield did not exit cleanly)\n'
}
