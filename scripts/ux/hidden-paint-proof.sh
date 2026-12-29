#!/usr/bin/env bash
# Task 088 — does the nested compositor still PAINT while its host window is on
# a workspace nobody is looking at?
#
# A Wayland surface that is not visible can stop receiving frame callbacks and
# stop drawing; a screenshot of it is then stale, not failed — a PNG that looks
# exactly like evidence. One successful screenshot proves nothing about that.
# This runs the app in the hidden container and captures a state that CHANGES
# between captures, each capture preceded by a check that the window really is
# on a workspace that is not on screen, with an idle stretch in the middle
# (starvation can need time to start). Fails if two consecutive frames are
# identical.
#
# Usage: bash scripts/ux/hidden-paint-proof.sh --out-dir DIR [--idle SECONDS]

set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
repository_root=$(cd -- "$script_dir/../.." 2>/dev/null && pwd -P) || exit 2
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"
# shellcheck source=scripts/ux/app-nav.sh
source "$script_dir/app-nav.sh"

out_dir= idle=30
while (( $# > 0 )); do
    case "$1" in
        --out-dir) out_dir=$2; shift 2 ;;
        --idle) idle=$2; shift 2 ;;
        *) ux_die "unknown argument: $1" ;;
    esac
done
[[ -n "$out_dir" ]] || ux_die "--out-dir is required"
mkdir -p -- "$out_dir"
out_dir=$(cd -- "$out_dir" && pwd -P)
mkdir -p -- "$out_dir/_checkpoints"

ux_machine_guard "$out_dir/proof-MACHINE.env"
ux_assert_session_unlocked
binary="$repository_root/target/debug/apimokka"
ux_build_app "$repository_root"
[[ -x "$binary" ]] || ux_die "binary not found after the build: $binary"

cfg="$out_dir/_nested-niri.kdl"
cat >"$cfg" <<'KDL'
output "winit" {
    scale 1.2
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
KDL
# Task 103 (D-96): no key repeat in the nested compositor.
ux_nested_disable_key_repeat "$cfg"

export UX_HOST_HIDE=${UX_HOST_HIDE:-1}   # this script is the hidden one; UX_HOST_HIDE=0 is its visible control
cleanup() {
    ux_kill_app "${app_pid:-}" 2>/dev/null || true
    ux_stop_nested_compositor "${nested_pid:-}" 2>/dev/null || true
}
trap cleanup EXIT

read -r nested_pid nested_display nested_sock < <(ux_start_nested_compositor "$cfg" "$out_dir/_nested-niri.log")
host_win_id=$(ux_host_window_id_for_pid "$nested_pid" 10) || ux_die "host niri never reported a window for the nested compositor"
ux_host_float_and_resize "$host_win_id" 1280 720
ux_expect_requested_geometry "$host_win_id" "$nested_sock" 1280 720

mapfile -t xdg_env < <(ux_isolation_env "$out_dir/_scratch")
app_pid=$(ux_launch_app "$binary" -u DISPLAY "WAYLAND_DISPLAY=$nested_display" "${xdg_env[@]}")
app_win_id=$(ux_nested_window_id "$nested_sock" 10 "$app_pid") || ux_die "no nested window for the application"
ux_bind_instance "$nested_sock" "$app_pid"
ux_assert_focus "$nested_sock" "$app_pid"

hashes=() labels=()
hidden_expected=yes
[[ "${UX_HOST_HIDE:-1}" == 0 ]] && hidden_expected=no   # the visible control run (UX_HOST_HIDE=0)
check_hidden() {
    [[ "$hidden_expected" == no ]] && return 0
    ux_host_window_is_hidden "$host_win_id" ||
        ux_die "$1: host window $host_win_id is on the workspace that is on screen — this is not a hidden-window proof"
}
shoot() { # shoot <label> — checks hidden, captures, records
    check_hidden "before capture '$1'"
    local h; h=$(ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-$1.png")
    hashes+=("$h"); labels+=("$1")
    ux_log "captured $1 (hidden: $hidden_expected) sha256 ${h:0:12}"
}
prev=
shoot "1-mode-picker"
ux_app_select_mode "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev guided
shoot "2-after-choosing-a-mode"
ux_log "idle for ${idle}s with the window hidden"
sleep "$idle"
ux_app_open_first_workspace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev
shoot "3-workspace-after-idle"
# The state that changes: the command palette opens and closes, six times, each
# toggle followed by ONE capture taken after the rig's usual 0.3 s settle, and
# no retry (a retry would hide exactly what is being measured). A frame that is
# identical to the one before although the palette was toggled is recorded as
# STALE, then re-captured after 3 s with no input to see whether it was late
# (the paint arrives on its own) or never (it needs another event).
stale_then_late=0 stale_never=0 live_first_time=0
for t in 1 2 3 4 5 6; do
    ux_assert_focus "$nested_sock" "$app_pid"
    ux_wtype_ctrl_key "$nested_display" k
    ux_pause 0.3
    check_hidden "toggle $t"
    h=$(ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-5-toggle-$t.png")
    if [[ "$h" != "${hashes[-1]}" ]]; then
        live_first_time=$((live_first_time + 1))
        hashes+=("$h"); labels+=("5-toggle-$t")
        ux_log "toggle $t: fresh frame at once (sha256 ${h:0:12})"
    else
        sleep 3
        h2=$(ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-5-toggle-$t-after-3s.png")
        if [[ "$h2" != "$h" ]]; then
            stale_then_late=$((stale_then_late + 1))
            ux_log "toggle $t: STALE at 0.3 s, changed by itself within 3 s (late paint)"
            hashes+=("$h2"); labels+=("5-toggle-$t-late")
        else
            stale_never=$((stale_never + 1))
            ux_log "toggle $t: STALE and still identical after 3 s with no input (never painted, or the key was lost)"
            hashes+=("$h2"); labels+=("5-toggle-$t-never")
        fi
    fi
done
ux_log "palette toggles: fresh at once $live_first_time, late $stale_then_late, never $stale_never (of 6)"

fail=0
for (( i = 1; i < ${#hashes[@]}; i++ )); do
    if [[ "${hashes[i]}" == "${hashes[i-1]}" ]]; then
        ux_log "FAIL: '${labels[i]}' is byte-identical to '${labels[i-1]}' although the application state changed between them — a STALE frame, not evidence"
        fail=1
    else
        ux_log "ok: '${labels[i]}' differs from '${labels[i-1]}'"
    fi
done
(( fail == 0 )) || { printf 'HIDDEN_PAINT=stale\n'; exit 1; }
printf 'HIDDEN_PAINT=live\n'
