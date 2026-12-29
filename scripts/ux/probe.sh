#!/usr/bin/env bash
# RFC MK-056 layer L2 — rig smoke test.
#
# Confirms the nested-niri-plus-wtype recipe works end to end on this
# host, before trusting it for a real run: starts a small nested
# compositor, launches apimokka inside it, sends one Tab, captures two
# frames and asserts they differ (proof the keystroke reached the app and
# the screenshot discipline landed), then tears everything down.
#
# Usage: bash scripts/ux/probe.sh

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

# Task 072: a smoke test that fails on a busy machine says so, not "no window".
ux_machine_guard
ux_assert_session_unlocked

binary="$repository_root/target/debug/apimokka"
ux_build_app "$repository_root"
[[ -x "$binary" ]] || ux_die "binary not found after the build: $binary"

work_dir=$(mktemp -d) || ux_die "mktemp -d failed"
cleanup() {
    ux_kill_app "${app_pid:-}" 2>/dev/null || true
    ux_stop_nested_compositor "${nested_pid:-}" 2>/dev/null || true
    rm -rf -- "$work_dir"
}
trap cleanup EXIT

cfg="$work_dir/nested-niri.kdl"
cat >"$cfg" <<'EOF'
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
EOF
# Task 103 (D-96): no key repeat in the nested compositor.
ux_nested_disable_key_repeat "$cfg"

ux_log "compositor: $(niri --version 2>&1 | head -1)"
read -r nested_pid nested_display nested_sock < <(ux_start_nested_compositor "$cfg" "$work_dir/niri.log")

host_win_id=$(ux_host_window_id_for_pid "$nested_pid" 10) ||
    ux_die "host niri never reported a window for the nested compositor"
ux_host_place_window "$host_win_id" 1280 720
ux_expect_requested_geometry "$host_win_id" "$nested_sock" 1280 720

mapfile -t xdg_env < <(ux_isolation_env "$work_dir")
app_pid=$(ux_launch_app "$binary" -u DISPLAY "WAYLAND_DISPLAY=$nested_display" "${xdg_env[@]}")
app_win_id=$(ux_nested_window_id "$nested_sock" 10 "$app_pid") ||
    ux_die "nested compositor never reported a window for application pid $app_pid within 10s"
ux_bind_instance "$nested_sock" "$app_pid"
ux_assert_focus "$nested_sock" "$app_pid"
ux_log "backend: $(ux_backend_evidence "$nested_sock" "$app_pid")"
ux_log "app pid=$app_pid, nested window id=$app_win_id, renderer: $(ux_renderer_evidence "$app_pid")"

hash_before=
ux_await_frame "$nested_sock" "$app_win_id" "$work_dir/before.png" hash_before "the first frame holding still" quiet
ux_wtype_key "$nested_display" Tab
hash_after=$hash_before
# A Tab that makes no visible change is this probe's FAIL; the wait's own
# deadline (loud, nothing captured) is how it says so.
UX_WAIT_DEADLINE=${UX_WAIT_DEADLINE:-8} ux_await_frame "$nested_sock" "$app_win_id" "$work_dir/after.png" hash_after "a visible change after one Tab"

if [[ "$hash_before" == "$hash_after" ]]; then
    ux_log "RESULT: FAIL — a Tab keystroke produced no visible change; see $work_dir before cleanup runs"
    printf 'PROBE_RESULT=fail\n'
    exit 1
fi

ux_log "RESULT: pass — nested rig, wtype, and the capture-with-proof discipline all work on this host"
printf 'PROBE_RESULT=pass\n'
printf 'NESTED_GEOMETRY=%s\n' "$(ux_measure_nested_output "$nested_sock")"
