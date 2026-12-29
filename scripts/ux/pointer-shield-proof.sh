#!/usr/bin/env bash
# Task 099 (D-90, D-91) — does the pointer shield actually keep the owner's
# pointer away from the application, and does the pointer reach the application
# when the shield is not there?
#
# A frame that matches its baseline proves nothing about the pointer unless the
# pointer was over the window. This is an A/B inside ONE run, so the same pointer
# and the same application state are on both sides:
#
#   1. the shield is up; Settings is scrolled so a text input (which paints the
#      stock hover border) is under where the pointer rests; capture S1, then
#      S1b one second later
#        - S1b must equal S1 where the pointer is: nothing there moves on its own
#   2. the shield is stopped; one second later capture S2
#        - if the pointer was over the window, the application now receives it
#          and the row under it paints its hover style: S2 differs from S1 at
#          the pointer, and nowhere else that matters
#
# It exits 0 only if the shield logged a pointer enter (the pointer WAS over the
# window) AND S1 == S1b at the pointer AND S2 != S1 at the pointer. If the
# pointer was not over the window it exits 3, "not discriminating": a pass
# there would be a coincidence, and is reported as one.
#
# The window is tiled (static): this script never floats the host window.
#
# Its two fixed waits (1 s for "later", 1.5 s for the compositor to hand the
# pointer back) are not a settle for a state: a wait that is too short can only
# make the result FAIL (no difference seen), never PASS, so they cannot turn a
# failure into a pass. (D-96: no wait was lengthened in the drive path.)
#
# Usage: bash scripts/ux/pointer-shield-proof.sh --out-dir DIR

set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
repository_root=$(cd -- "$script_dir/../.." 2>/dev/null && pwd -P) || exit 2
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"
# shellcheck source=scripts/ux/app-nav.sh
source "$script_dir/app-nav.sh"

export UX_HOST_WINDOW=tiled
scale=1.2
width=1280 height=720
out_dir=
while (( $# > 0 )); do
    case "$1" in
        --out-dir) out_dir=$2; shift 2 ;;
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
cat >"$cfg" <<EOF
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
ux_nested_disable_key_repeat "$cfg"

cleanup() {
    ux_kill_app "${app_pid:-}" 2>/dev/null || true
    ux_stop_pointer_shield "${shield_pid:-}" "${shield_log:-}" 2>/dev/null || true
    ux_stop_nested_compositor "${nested_pid:-}" 2>/dev/null || true
}
trap cleanup EXIT

read -r nested_pid nested_display nested_sock < <(ux_start_nested_compositor "$cfg" "$out_dir/_nested-niri.log")
host_win_id=$(ux_host_window_id_for_pid "$nested_pid" 10) || ux_die "host niri never reported a window for the nested compositor"
ux_host_place_window "$host_win_id" "$width" "$height"
ux_expect_requested_geometry "$host_win_id" "$nested_sock" "$width" "$height"

read -r shield_pid shield_log < <(ux_start_pointer_shield "$nested_display" "$out_dir")

mapfile -t xdg_env < <(ux_isolation_env "$out_dir/_scratch")
app_pid=$(ux_launch_app "$binary" -u DISPLAY "WAYLAND_DISPLAY=$nested_display" "${xdg_env[@]}")
app_win_id=$(ux_nested_window_id "$nested_sock" 10 "$app_pid") || ux_die "no nested window for the application"
ux_bind_instance "$nested_sock" "$app_pid"
ux_assert_focus "$nested_sock" "$app_pid"

prev=
ux_app_select_mode "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev guided
ux_app_open_first_workspace "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev
# The state: Settings, Guided, with the region cursor walked to "Port". The
# cursor's snap scrolls the page by 84 px (the D-5 linear position, 0.67 of a
# 126 px overflow at 1280 x 720), which puts the "Host" text input under logical
# (521, 572), where the pointer rests today. A text input paints the stock hover
# border, so it is a control whose hover can be SEEN. The state was chosen on
# paper by `scroll_snap_target` and the input's bounds, then checked by frame.
ux_app_open_settings "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev en
ux_app_tab_times "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev 9 "to-port"
cp -- "$out_dir/_checkpoints/to-port-9.png" "$out_dir/proof-1-settings-shield-up.png" 2>/dev/null ||
    ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-1-settings-shield-up.png" >/dev/null
ux_pause 1
ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-2-settings-shield-up-later.png" >/dev/null

# Where the pointer is, as the shield saw it (logical px, the window's own
# coordinates: the overlay covers the whole nested output).
enter=$(grep -m1 '^pointer-enter' "$shield_log" || true)
enters_before=$(grep -c '^pointer-enter' "$shield_log" || true)

ux_log "stopping the shield: from here the application, not the shield, is under the pointer"
ux_stop_pointer_shield "$shield_pid" "$shield_log"
shield_pid=
ux_pause 1.5
ux_capture "$nested_sock" "$app_win_id" "$out_dir/proof-3-settings-shield-down.png" >/dev/null

if [[ -z "$enter" ]]; then
    ux_log "RESULT: NOT DISCRIMINATING — the shield logged no pointer enter, so the host's pointer was not over the window. Nothing here proves anything about the pointer. Move the mouse over the window and run again."
    exit 3
fi
read -r _ px py <<<"$enter"

python3 - "$out_dir" "$px" "$py" "$scale" "$enters_before" <<'PY'
import sys
from PIL import Image, ImageChops
out, px, py, scale, enters = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
a = Image.open(f"{out}/proof-1-settings-shield-up.png").convert("RGB")
b = Image.open(f"{out}/proof-2-settings-shield-up-later.png").convert("RGB")
c = Image.open(f"{out}/proof-3-settings-shield-down.png").convert("RGB")
cx, cy = round(px * scale), round(py * scale)
box = (max(cx - 60, 0), max(cy - 40, 0), min(cx + 60, a.width), min(cy + 40, a.height))
def region_diff(x, y):
    bb = ImageChops.difference(x.crop(box), y.crop(box)).getbbox()
    return bb
stable = region_diff(a, b)
moved = region_diff(a, c)
print(f"pointer at logical ({px:.0f},{py:.0f}) = physical ({cx},{cy}); {enters} enter(s) logged by the shield")
print(f"shield up, 1 s apart, at the pointer: {'IDENTICAL' if stable is None else 'DIFFERENT ' + str(stable)}")
print(f"shield up vs shield down, at the pointer: {'IDENTICAL' if moved is None else 'DIFFERENT ' + str(moved)}")
if stable is not None:
    print("RESULT: FAIL — the region moves with the shield up, so it is not a clean comparison"); sys.exit(1)
if moved is None:
    print("RESULT: FAIL — nothing changed when the shield came down: either the pointer is not over a hoverable control in this state, or taking the shield down does not return the pointer to the application"); sys.exit(1)
print("RESULT: PASS — with the shield up the region under the pointer is still; with it down the application paints there")
PY
