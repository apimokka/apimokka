#!/usr/bin/env bash
# RFC MK-056 layer L2c — the facilitator's driver for the unprimed
# walkthrough (dev-team task 044): one application instance held open while
# somebody else decides, one action at a time, what happens next.
#
#   walkthrough.sh serve  <session-dir> <evidence-dir> [--width W --height H]
#       starts the nested compositor and the application and waits (run it in
#       the background); empties the handover directory first
#   walkthrough.sh frame  <session-dir>              capture without acting
#   walkthrough.sh key    <session-dir> <chord>      e.g. Tab, Return, ctrl+k
#   walkthrough.sh type   <session-dir> <text>
#   walkthrough.sh click  <session-dir> <x> <y>      frame (PNG) coordinates
#   walkthrough.sh scroll <session-dir> <x> <y> up|down <notches>
#   walkthrough.sh aim    <session-dir> <x> <y>      where would that click
#       land? Crops the current frame around the point, sends nothing. Run it
#       before every click: a click that misses the target the subject named
#       is not injected (task 044 §4, method, not a finding)
#   walkthrough.sh tag    <session-dir> <step> light|dark|hclight|hcdark|overlay
#   walkthrough.sh stop   <session-dir>              manifests, then teardown
#
# Every action captures the frame that follows it. The frame of record goes to
# <evidence-dir>/frames/; a working copy named only by its step number goes to
# the handover directory (UX_HANDOVER_DIR, default /tmp/apimokka-l2c/frames),
# which is the only thing the subject can read. Nothing else is written there.
#
# Backend: **X11 (XWayland)**, not the Wayland backend the rest of this
# directory uses, because a stranger clicks, and this is the GUI evidence
# rules' pointer route. `wtype` does not reach an X11 client (probed
# 2026-12-04), so keys go through `xdotool` on the nested server too. Evidence
# from here is X11 evidence and is not compared against Wayland frames.

set -uo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
repository_root=$(cd -- "$script_dir/../.." && pwd -P) || exit 2
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"

handover=${UX_HANDOVER_DIR:-/tmp/apimokka-l2c/frames}

# ── Session state ───────────────────────────────────────────────────────────

load_session() {
    session=$1
    [[ -f "$session/state.env" ]] ||
        ux_die "no session at $session (is 'walkthrough.sh serve' running?)"
    # shellcheck disable=SC1091
    source "$session/state.env"
}

# The X server is always the nested one, named explicitly: an inherited
# DISPLAY would send the subject's clicks to the maintainer's own desktop.
x() { env -u WAYLAND_DISPLAY "DISPLAY=$X_DISPLAY" xdotool "$@"; }

# Focus check, immediately before every input (GUI evidence rules). For an
# X11 window niri reports the bridge's pid, so the window *id* is compared on
# the compositor side, and X's own input focus on the server side.
focus_check() {
    local niri_focus x_focus
    niri_focus=$(NIRI_SOCKET="$NESTED_SOCK" niri msg -j focused-window 2>/dev/null | jq -r '.id // empty')
    [[ -n "$niri_focus" && "$niri_focus" == "$APP_WIN_ID" ]] ||
        ux_die "focus check failed: nested focused window id is '${niri_focus:-<none>}', expected $APP_WIN_ID"
    x_focus=$(x getwindowfocus 2>/dev/null)
    [[ "$x_focus" == "$APP_X_WINDOW" ]] ||
        ux_die "focus check failed: X input focus is '${x_focus:-<none>}', expected $APP_X_WINDOW"
    ux_process_alive "$APP_PID" || ux_die "the application is no longer running"
}

# ── Capture ─────────────────────────────────────────────────────────────────

# take_frame <action description> [effect]
# With `effect` (every injected action, task 117): first waits for the frame to LEAVE the
# previous step's (ux_await_effect, at most UX_EFFECT_WINDOW seconds, 1.5), so the stillness
# loop below can never settle on the screen from before the action. If nothing leaves in
# the window the step is filed as before and its `effect` column says
# `none-seen-in-<window>s` — the app showed nothing in that time, which is not the same as
# "the action did nothing". If the comparator could not look (bytes differ, no Pillow) or
# there was no previous frame, it says `unknown-no-comparator` / `unknown-no-previous-frame`:
# NEVER `seen` (D-106). Without `effect` (the launch frame, `frame`): a plain capture.
# Then captures until two consecutive frames agree (a blinking text caret may never
# let them; that is recorded, not hidden). A frame byte-identical to an earlier
# one is not filed twice: steps.tsv names the frame of record instead.
take_frame() {
    local action=$1 expect_effect=${2:-} step name tmp="$session/capture.png" a b settled=no tries=0 effect=n/a rc
    step=$(cat "$session/next-step")
    name=$(printf 'step-%02d.png' "$step")
    if [[ "$expect_effect" == effect ]] && (( step > 0 )); then
        a=$(ux_await_effect "$NESTED_SOCK" "$APP_WIN_ID" "$tmp" "$handover/$(printf 'step-%02d.png' "$(( step - 1 ))")"); rc=$?
        case $rc in
            0) effect=seen ;;
            3) effect="none-seen-in-${UX_EFFECT_WINDOW:-1.5}s" ;;
            4) effect=unknown-no-comparator ;;          # D-106: could not compare; never `seen`
            5) effect=unknown-no-previous-frame ;;
            *) exit 1 ;;
        esac
    else
        a=$(ux_capture "$NESTED_SOCK" "$APP_WIN_ID" "$tmp") || exit 1
    fi
    while (( tries < 4 )); do
        sleep 0.4
        b=$(ux_capture "$NESTED_SOCK" "$APP_WIN_ID" "$tmp") || exit 1
        [[ "$a" == "$b" ]] && { settled=yes; break; }
        a=$b
        tries=$(( tries + 1 ))
    done
    local md5 record previous
    md5=$(md5sum "$tmp" | awk '{print $1}')
    previous=$(awk -F'\t' 'END { print $3 }' "$session/steps.tsv")
    record=$(awk -F'\t' -v m="$md5" '$3 == m { print $4; exit }' "$session/steps.tsv")
    if [[ -z "$record" ]]; then
        record=$name
        cp -- "$tmp" "$EVIDENCE/frames/$name"
    fi
    cp -- "$tmp" "$handover/$name"
    local change=changed
    [[ "$md5" == "$previous" ]] && change=unchanged
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$step" "$action" "$md5" "$record" "$change" "$settled" "$effect" >> "$session/steps.tsv"
    cp -- "$session/steps.tsv" "$EVIDENCE/steps.tsv"
    printf '%s\n' "$(( step + 1 ))" > "$session/next-step"
    printf 'STEP=%s\nHANDOVER=%s\nRECORD=%s\nVS_PREVIOUS=%s\nSETTLED=%s\nEFFECT=%s\n' \
        "$step" "$handover/$name" "$EVIDENCE/frames/$record" "$change" "$settled" "$effect"
}

act() { # act <description> <xdotool args...>
    local description=$1
    shift
    focus_check
    x "$@" || ux_die "xdotool $* failed"
    # No pause here (task 117, D-86): take_frame waits for the frame to leave the previous
    # step's, which is the state an action produces, and says so when none is seen.
    take_frame "$description" effect
}

# ── serve ───────────────────────────────────────────────────────────────────

serve() {
    local session_arg=$1 evidence_arg=$2 width=1280 height=800
    shift 2
    while (( $# > 0 )); do
        case "$1" in
            --width) width=$2; shift 2 ;;
            --height) height=$2; shift 2 ;;
            *) ux_die "unknown argument: $1" ;;
        esac
    done
    command -v xdotool >/dev/null 2>&1 || ux_die "required utility not found: xdotool"
    [[ "$handover" == /tmp/* ]] || ux_die "the handover directory must be under /tmp: $handover"
    ! pgrep -x apimokka >/dev/null ||
        ux_die "an apimokka instance is already running; the rules require zero before a run"

    mkdir -p -- "$session_arg" "$evidence_arg/frames" "$handover"
    # Global, not local: the EXIT trap below runs after this function's scope
    # is gone, and a trap that dies on an unbound name leaves both processes
    # running (found in rehearsal, 2026-12-04).
    session=$(cd -- "$session_arg" && pwd -P)
    evidence=$(cd -- "$evidence_arg" && pwd -P)
    [[ ! -e "$evidence/steps.tsv" ]] ||
        ux_die "$evidence already holds a walkthrough; a re-run gets its own directory"
    # Task 118 (D-106): this entry point's steps.tsv says whether each action visibly changed
    # the screen, which needs the frame comparator; find out now, not in a participant's session.
    ux_require_frame_comparator
    # Task 072: measure and record before the ledger, so a refusal is not a run.
    ux_machine_guard "$evidence/machine.env"
    ux_note_capture_set "$repository_root/.git-exclude/release-evidence/.capture-runs" "$evidence|walkthrough"
    rm -f -- "$session/state.env" "$session/stop" "$session/steps.tsv" "$handover"/*.png
    : > "$session/steps.tsv"
    echo 0 > "$session/next-step"

    ux_build_app "$repository_root"
    ux_assert_app_reads_no_files "$repository_root"

    local host_scale
    host_scale=$(niri msg --json outputs | jq -r '[to_entries[].value.logical.scale][0]')
    cat >"$session/nested-niri.kdl" <<EOF
output "winit" { scale $host_scale; }
layout {
    gaps 0
    default-column-width { proportion 1.0; }
    border { off; }
    focus-ring { off; }
}
animations { off; }
prefer-no-csd
hotkey-overlay { skip-at-startup; }
EOF
    # Task 103 (D-96): no key repeat in the nested compositor.
    ux_nested_disable_key_repeat "$session/nested-niri.kdl"
    nested_pid= app_pid= shield_pid= shield_log=
    local nested_display nested_sock
    read -r nested_pid nested_display nested_sock < <(ux_start_nested_compositor "$session/nested-niri.kdl" "$session/nested-niri.log")
    [[ -n "$nested_pid" ]] || ux_die "no nested compositor"
    # state.env goes last: its absence is how `stop` knows both are gone.
    trap '[[ -n "$app_pid" ]] && ux_kill_app "$app_pid"; ux_stop_pointer_shield "$shield_pid" "$shield_log" 2>/dev/null || true; ux_stop_nested_compositor "$nested_pid"; rm -f -- "$session/state.env"' EXIT
    trap 'exit 130' INT TERM

    local host_win
    host_win=$(ux_host_window_id_for_pid "$nested_pid" 10) || ux_die "host niri reported no window for the nested compositor"
    # Task 101: through the one placement function (tiled unless
    # UX_HOST_WINDOW=floating), not ux_host_float_and_resize directly: the owner's
    # standing instruction is that the host window is never floated, and this
    # entry point had been the one that always did.
    ux_host_place_window "$host_win" "$width" "$height"
    # (No pause before the check below: ux_expect_requested_geometry polls the nested output
    # itself, 40 times, and dies naming both sizes. Task 117, D-86.)
    ux_expect_requested_geometry "$host_win" "$nested_sock" "$width" "$height"

    # Task 101 (the same shield run-configuration.sh has; D-91): this entry point
    # writes a manifest, so its frames are evidence, so the pointer is controlled
    # and the manifest says what it was. Mapped BEFORE the application, so the
    # application is never under the pointer. UX_POINTER_SHIELD=0 is the escape.
    # The stranger's clicks are xdotool events on the nested X server, not
    # Wayland pointer events, so the shield does not stand between them and the
    # application (the evidence run clicks, to show it).
    if ux_pointer_shield_wanted; then
        read -r shield_pid shield_log < <(ux_start_pointer_shield "$nested_display" "$evidence")
    fi

    local x_display
    x_display=$(grep -oE 'listening on X11 socket: [^ ]+' "$session/nested-niri.log" | awk '{print $NF}')
    [[ -n "$x_display" && "$x_display" != "${DISPLAY:-}" ]] ||
        ux_die "nested compositor offered no X11 socket of its own (got '${x_display:-<none>}')"

    local xdg_env
    mapfile -t xdg_env < <(ux_isolation_env "$session/scratch")
    # An X11 client is not told the nested output's scale: without this it draws
    # at 1.0 and the "1280x800" window is laid out as the physical 1536x960,
    # while every pixel-size check still passes (the 2026-12-04 run).
    timing_begin=$(ux_timing_begin)   # task 110: before the application launches
    app_pid=$(ux_launch_app "$repository_root/target/debug/apimokka" -u WAYLAND_DISPLAY "DISPLAY=$x_display" "WINIT_X11_SCALE_FACTOR=$host_scale" "${xdg_env[@]}")

    # Chosen by pid on the X side; the compositor must then hold exactly one
    # window, which is therefore that one.
    local X_DISPLAY=$x_display app_x_window= candidate app_win_id= tick=0
    while (( tick < 40 )); do
        for candidate in $(x search --onlyvisible --name . 2>/dev/null); do
            [[ "$(x getwindowpid "$candidate" 2>/dev/null)" == "$app_pid" ]] && app_x_window=$candidate
        done
        app_win_id=$(NIRI_SOCKET="$nested_sock" niri msg --json windows 2>/dev/null |
            jq -r 'if length == 1 then .[0].id else empty end')
        [[ -n "$app_x_window" && -n "$app_win_id" ]] && break
        sleep 0.5
        tick=$(( tick + 1 ))
    done
    [[ -n "$app_x_window" && -n "$app_win_id" ]] || ux_die "the application window never appeared"
    # Task 117 (D-86): replaces a bare `sleep 2`. It was waiting for two things, and each is
    # now waited for by what it looks like.
    #   1. The application's first frame: the window is mapped before it is painted, so wait
    #      for the frame to hold still (5 polls), the way run-configuration.sh waits for its
    #      launch frame. A wrong signal here is a window that is mapped, unpainted and still:
    #      it would settle on a blank frame, and the launch frame filed later would be blank.
    #      That is the same exposure run-configuration.sh has and is not closed here (D-96).
    #   2. The X window reaching the output's size (the check below dies if it has not, naming
    #      both): poll it against the size ux_expect_requested_geometry exported, at most
    #      10 s. A wrong signal would be an X window that is the right size and still blank,
    #      which is signal 1's job.
    local prev_hash= x_wait=0
    UX_SETTLE_POLLS=5 ux_await_frame "$nested_sock" "$app_win_id" "$session/_checkpoints/first-frame.png" prev_hash \
        "the application's first frame holding still" quiet
    while (( x_wait < 40 )); do
        [[ "$(x getwindowgeometry "$app_x_window" | awk '/Geometry:/ { print $2 }')" == "$UX_EXPECT_PNG" ]] && break
        sleep 0.25
        x_wait=$(( x_wait + 1 ))
    done

    local logical_w logical_h logical_scale physical_w physical_h x_geometry renderer
    read -r logical_w logical_h logical_scale physical_w physical_h < <(ux_measure_nested_output "$nested_sock")
    x_geometry=$(x getwindowgeometry "$app_x_window" | awk '/Geometry:/ { print $2 }')
    ux_capture "$nested_sock" "$app_win_id" "$session/capture.png" >/dev/null
    local png
    png=$(ux_png_physical_size "$session/capture.png")
    # Click coordinates are frame coordinates only if the X window and the PNG
    # are the same size (task 022 found 30 rows of chrome between them).
    [[ "$png" == "$x_geometry" ]] ||
        ux_die "frame is $png but the X window is $x_geometry: derive the offset before clicking"
    renderer=$(ux_renderer_evidence "$app_pid")

    cat >"$evidence/ENVIRONMENT.md" <<EOF
| Field | Value |
|---|---|
| Commit SHA | \`$(git -C "$repository_root" rev-parse --short=12 HEAD)$([[ -n "$(git -C "$repository_root" status --short -- crates)" ]] && echo '+dirty-crates')\` |
| Platform | Linux, niri $(niri --version | awk '{print $2}'), nested |
| Window size (requested, host-logical container) | ${width}x${height} |
| Window size (measured, nested-logical) | ${logical_w}x${logical_h} @ scale ${logical_scale} |
| Application scale factor (set by the rig, X11) | ${host_scale} |
| Window size (measured, physical) | ${physical_w}x${physical_h} |
| X window / PNG size | $x_geometry / $png (click offset 0) |
| Input method | xdotool, keys and pointer, on the nested X server |
| Backend | X11 (XWayland, $x_display) |
| X server | $(pacman -Q xorg-xwayland xwayland-satellite 2>/dev/null | paste -sd, | sed 's/,/, /g') |
| Renderer (measured) | $renderer |
| Entry state at launch | First boot (mode picker, Light, English) |
| Harness warm-up | one bare Shift press before step 0 (the first injected key after launch is dropped on this backend) |

These are XWayland frames and are **not comparable** with tasks 037–043's, which
were all Wayland. A layout or clipping finding made on them is provisional until
its surface is captured once on the Wayland rig (task 044 §6b).
EOF

    cat >"$session/state.env" <<EOF
X_DISPLAY=$x_display
NESTED_SOCK=$nested_sock
APP_WIN_ID=$app_win_id
APP_X_WINDOW=$app_x_window
APP_PID=$app_pid
FRAME_W=${png%x*}
FRAME_H=${png#*x}
EVIDENCE=$evidence
SHIELD_PID=$shield_pid
SHIELD_LOG=$shield_log
TIMING_BEGIN="$timing_begin"
EOF
    load_session "$session"
    focus_check
    x key Shift_L
    # Task 117 (D-86): replaces `sleep 0.5`. The warm-up key has no effect to wait for, so
    # what is waited for is the thing that matters before the first frame of record: that
    # the screen is still, again, after the key (3 polls). A wrong signal is a late repaint
    # the key causes AFTER three still polls; nothing from outside would see it, and
    # take_frame's own stillness check below is the same signal at the same weakness (D-96).
    UX_SETTLE_POLLS=3 ux_await_frame "$NESTED_SOCK" "$APP_WIN_ID" "$session/_checkpoints/warm-up.png" prev_hash \
        "the screen holding still after the warm-up key" quiet
    take_frame "launch" >&2
    ux_log "ready: $session"

    while [[ ! -e "$session/stop" ]] && ux_process_alive "$app_pid"; do
        sleep 1
    done
    ux_assert_isolation "$session/scratch"
    rm -r -- "${session:?}/scratch"
}

# ── Manifests ───────────────────────────────────────────────────────────────

# One manifest per theme present, over the frames of record. A frame with no
# tag is compared as light, the entry theme; `tag` it if it is anything else.
manifests() {
    local record theme_tag themes=() overlays=()
    declare -A tag_of=()
    if [[ -f "$session/tags.tsv" ]]; then
        while IFS=$'\t' read -r record theme_tag; do tag_of[$record]=$theme_tag; done < "$session/tags.tsv"
    fi
    declare -A by_theme=()
    while IFS= read -r record; do
        theme_tag=${tag_of[$record]:-light}
        if [[ "$theme_tag" == overlay ]]; then
            overlays+=("$EVIDENCE/frames/$record@overlay")
        else
            by_theme[$theme_tag]+="$record "
        fi
    done < <(cut -f4 "$session/steps.tsv" | sort -u)
    themes=("${!by_theme[@]}")
    (( ${#themes[@]} > 0 )) || themes=(light)
    local theme status=0 first=yes args
    for theme in "${themes[@]}"; do
        args=()
        for record in ${by_theme[$theme]:-}; do args+=("$EVIDENCE/frames/$record"); done
        [[ "$first" == yes ]] && args+=("${overlays[@]}")
        first=no
        (( ${#args[@]} > 0 )) || continue
        bash "$script_dir/manifest.sh" --theme "$theme" --renderer wgpu \
            --machine "$EVIDENCE/machine.env" \
            --pointer "$EVIDENCE/POINTER.txt" \
            --key-repeat "$EVIDENCE/KEYS.txt" \
            --timing "$EVIDENCE/TIMING.txt" \
            --out "$EVIDENCE/MANIFEST-$theme.md" "${args[@]}" || status=1
    done
    return "$status"
}

# ── Commands ────────────────────────────────────────────────────────────────

command=${1:-}
[[ -n "$command" && $# -ge 2 ]] || { sed -n '2,30p' "${BASH_SOURCE[0]}" >&2; exit 2; }
shift

case "$command" in
    serve) serve "$@" ;;
    frame) load_session "$1"; take_frame "none (capture only)" ;;
    key)
        load_session "$1"
        [[ -n "${2:-}" ]] || ux_die "key: which chord?"
        act "key $2" key "$2"
        ;;
    type)
        load_session "$1"
        [[ -n "${2:-}" ]] || ux_die "type: what text?"
        act "type '$2'" type --delay 60 -- "$2"
        ;;
    click)
        load_session "$1"
        [[ "${2:-}" =~ ^[0-9]+$ && "${3:-}" =~ ^[0-9]+$ ]] && (( $2 < FRAME_W && $3 < FRAME_H )) ||
            ux_die "click: need x y inside the ${FRAME_W}x${FRAME_H} frame"
        act "click $2 $3" mousemove "$2" "$3" click 1
        ;;
    scroll)
        load_session "$1"
        [[ "${4:-}" == up || "${4:-}" == down ]] && [[ "${5:-}" =~ ^[0-9]+$ ]] ||
            ux_die "scroll: need x y up|down notches"
        button=5
        [[ "$4" == up ]] && button=4
        act "scroll $4 $5 at $2 $3" mousemove "$2" "$3" click --repeat "$5" --delay 60 "$button"
        ;;
    aim)
        load_session "$1"
        [[ "${2:-}" =~ ^[0-9]+$ && "${3:-}" =~ ^[0-9]+$ ]] && (( $2 < FRAME_W && $3 < FRAME_H )) ||
            ux_die "aim: need x y inside the ${FRAME_W}x${FRAME_H} frame"
        command -v magick >/dev/null 2>&1 || ux_die "required utility not found: magick"
        mkdir -p -- "$EVIDENCE/aim"
        out=$(printf '%s/aim/step-%02d-at-%s-%s.png' "$EVIDENCE" "$(( $(cat "$session/next-step") - 1 ))" "$2" "$3")
        # Padded first, so the crop stays centred on the point at a frame edge.
        magick "$session/capture.png" -bordercolor '#808080' -border 160x100 \
            -crop "320x200+$2+$3" +repage -resize 300% \
            -fill none -stroke '#ff00ff' -strokewidth 2 \
            -draw 'line 444,300 468,300 line 492,300 516,300 line 480,264 480,288 line 480,312 480,336' \
            -draw 'circle 480,300 480,312' "$out" || ux_die "aim: magick failed"
        printf 'AIM=%s\n' "$out"
        ;;
    tag)
        load_session "$1"
        case "${3:-}" in light|dark|hclight|hcdark|overlay) ;; *) ux_die "tag: need <step> light|dark|hclight|hcdark|overlay" ;; esac
        record=$(awk -F'\t' -v s="$2" '$1 == s { print $4 }' "$session/steps.tsv")
        [[ -n "$record" ]] || ux_die "tag: no step $2"
        printf '%s\t%s\n' "$record" "$3" >> "$session/tags.tsv"
        ;;
    stop)
        load_session "$1"
        status=0
        # Task 101: every frame is captured, so the shield stops here (which hands
        # the pointer back to the application, harmlessly) and its summary says
        # what the pointer did. With the shield off, the file says "uncontrolled".
        shield_summary_log=
        if [[ -n "${SHIELD_PID:-}" ]]; then
            ux_stop_pointer_shield "$SHIELD_PID" "$SHIELD_LOG"
            shield_summary_log=$SHIELD_LOG
        fi
        ux_pointer_provenance "$shield_summary_log" > "$EVIDENCE/POINTER.txt"
        ux_key_repeat_provenance "$session/nested-niri.kdl" > "$EVIDENCE/KEYS.txt"
        # A session started before task 110 has no begin line: say so, never a zero.
        if [[ -n "${TIMING_BEGIN:-}" ]]; then
            ux_timing_write "$TIMING_BEGIN" > "$EVIDENCE/TIMING.txt"
        else
            printf 'timing: not recorded (this session was started before the timing record existed)\n' > "$EVIDENCE/TIMING.txt"
        fi
        manifests || status=1
        touch "$session/stop"
        for _ in $(seq 1 30); do [[ -f "$session/state.env" ]] || break; sleep 0.5; done
        [[ ! -f "$session/state.env" ]] || ux_die "the serving process did not exit"
        exit "$status"
        ;;
    *) ux_die "unknown command: $command" ;;
esac
