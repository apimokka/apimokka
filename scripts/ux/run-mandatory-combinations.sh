#!/usr/bin/env bash
# RFC MK-056 layer L2 — the four mandatory combinations named in decision
# 7, resolved 2026-11-04 to be L2 work in full (dev-team task 037).
#
#   1. Japanese at the smallest supported window (the floor)     — Guided,
#      the mode carrying the most text, so expansion is exercised where it
#      bites hardest (not confounded with density by also using Expert).
#   2. High-contrast theme, keyboard-only input                  — run
#      twice, HC Light and HC Dark, since decision 7 does not name one;
#      --show-cursor on both, since "focus against high-contrast borders"
#      is the thing this combination exists to check.
#   3. Guided mode at 200% scale                                 — 200% of
#      this host's own 1.2 baseline is 2.4; see §3 below for why the host
#      output's own mode must be switched first, and is restored after.
#   4. Expert mode at the smallest supported window (the floor)  — English,
#      so density is the only variable.
#
# Usage: bash scripts/ux/run-mandatory-combinations.sh <evidence-root-dir>
#          [--only 1,4] [--renderer software]
#   --only      run just these combination numbers (2 = both HC runs)
#   --renderer  passed to every run; software is for when wgpu cannot run
#               and is NOT comparable evidence for combination 2 or 3
#   e.g. bash scripts/ux/run-mandatory-combinations.sh \
#          .git-exclude/release-evidence/2026-11-07-task037-m6-l2-mandatory

set -uo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || {
    printf '[ux] ERROR: cannot determine script directory\n' >&2
    exit 2
}
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"

if (( $# < 1 )); then
    printf 'Usage: %s <evidence-root-dir> [--only 1,4] [--renderer software]\n' "${0##*/}" >&2
    exit 2
fi
evidence_root=$1
shift
only=1,2,3,4
renderer_args=()
while (( $# > 0 )); do
    case "$1" in
        --only) only=$2; shift 2 ;;
        --renderer) renderer_args=(--renderer "$2"); shift 2 ;;
        *) ux_die "unknown argument: $1" ;;
    esac
done
wanted() { [[ ",$only," == *",$1,"* ]]; }
# The window floor, read from where the application defines it (task 119, D-77): 1, 3 and 4 are
# "at the smallest supported window", and a retyped size is how this script came to ask for one
# the application refuses.
read -r floor_w floor_h < <(ux_app_min_size)
[[ -n "${floor_w:-}" && -n "${floor_h:-}" ]] || ux_die "could not read the application's window floor"
mkdir -p -- "$evidence_root"

run_one() {
    local combo_dir=$1
    shift
    mkdir -p -- "$combo_dir"
    bash "$script_dir/run-configuration.sh" --out-dir "$combo_dir" "${renderer_args[@]}" "$@" ||
        ux_die "run-configuration.sh failed for $combo_dir (see its own output above) — stopping rather than silently continuing to the next combination"
}

if wanted 1; then
    ux_log "=== combination 1: Japanese at ${floor_w}x${floor_h}, Guided ==="
    run_one "$evidence_root/combo1-japanese-${floor_w}x${floor_h}" \
        --name combo1 --width "$floor_w" --height "$floor_h" --mode guided --locale ja --theme light

fi

if wanted 2; then
    ux_log "=== combination 2: high contrast, keyboard-only — HC Light ==="
    run_one "$evidence_root/combo2-high-contrast-keyboard" \
        --name combo2-hclight --width 1280 --height 800 --mode guided --locale en \
        --theme hclight --show-cursor

    ux_log "=== combination 2: high contrast, keyboard-only — HC Dark ==="
    run_one "$evidence_root/combo2-high-contrast-keyboard" \
        --name combo2-hcdark --width 1280 --height 800 --mode guided --locale en \
        --theme hcdark --show-cursor

fi
# ── combination 3: Guided at 200% scale ─────────────────────────────────────
#
# 200% of this host's baseline scale (1.2 when this was written) is nested output scale 2.4.
# A nested-logical window of the FLOOR's size at nested scale 2.4 needs a host-logical window of
# floor × 2.4 ÷ host scale (nested physical = host logical × host scale; nested logical = nested
# physical ÷ nested scale): 2080x1400 for a 1040x700 floor at host scale 1.2. That is taller than
# this host's current 1200-logical-px-tall mode, the exact trap the session pack's own §2.4
# names. Its own fix: switch the host output to a taller mode first, run the segment, switch
# back — `niri msg output` changes are temporary and not written to config, so a crash mid-run
# still reverts on the next login, but this script restores it explicitly and verifies the
# restore rather than relying on that alone. (Until task 119 this asked for 880x700 nested-logical,
# 1760x1400 on the host: below the floor, which the application refuses.)
if wanted 3; then
    ux_log "=== combination 3: Guided at 200% scale (${floor_w}x${floor_h} nested-logical) ==="

    host_output=$(niri msg --json outputs | jq -r 'keys[0]')
    [[ -n "$host_output" ]] || ux_die "could not determine the host's own output name"

    read -r orig_mode_w orig_mode_h orig_mode_rate orig_scale < <(
        niri msg --json outputs | jq -r --arg o "$host_output" '
            .[$o] | .modes[.current_mode] as $m |
            "\($m.width) \($m.height) \($m.refresh_rate / 1000) \(.logical.scale)"'
    )
    ux_log "host output $host_output: current mode ${orig_mode_w}x${orig_mode_h}@${orig_mode_rate}, scale $orig_scale"

    tall_mode=$(niri msg --json outputs | jq -r --arg o "$host_output" '
        .[$o].modes | map(select(.height >= 2000)) | sort_by(-.width) | .[0] |
        if . == null then empty else "\(.width)x\(.height)@\(.refresh_rate / 1000)" end')
    [[ -n "$tall_mode" ]] ||
        ux_die "host output $host_output has no mode tall enough (>=2000px) for the 200% segment — pick a window that fits the current mode instead and say so in the write-up"

    # The window this segment needs, host-logical, and the mode's width it needs in physical
    # pixels (host logical × the host's scale). The old 1760-wide window fitted whatever tall
    # mode there was; the floor-sized one is wider, so this is asked, not assumed.
    host_win_w=$(awk -v n="$floor_w" -v s="$orig_scale" 'BEGIN { printf "%d", n * 2.4 / s + 0.5 }')
    host_win_h=$(awk -v n="$floor_h" -v s="$orig_scale" 'BEGIN { printf "%d", n * 2.4 / s + 0.5 }')
    need_phys_w=$(awk -v n="$host_win_w" -v s="$orig_scale" 'BEGIN { printf "%d", n * s + 0.5 }')
    need_phys_h=$(awk -v n="$host_win_h" -v s="$orig_scale" 'BEGIN { printf "%d", n * s + 0.5 }')
    tall_w=${tall_mode%%x*}; tall_h=${tall_mode#*x}; tall_h=${tall_h%%@*}
    (( tall_w >= need_phys_w && tall_h >= need_phys_h )) ||
        ux_die "host output $host_output's tallest mode is ${tall_w}x${tall_h}, but the 200% segment needs a ${host_win_w}x${host_win_h} host-logical window (${need_phys_w}x${need_phys_h} physical at scale $orig_scale) for a ${floor_w}x${floor_h} nested-logical one — nothing was changed or captured"

    ux_log "switching host output $host_output to $tall_mode for the 200% segment"
    niri msg output "$host_output" mode "$tall_mode" ||
        ux_die "failed to switch host output mode to $tall_mode"
    sleep 0.5

    restore_host_mode() {
        ux_log "restoring host output $host_output to ${orig_mode_w}x${orig_mode_h}@${orig_mode_rate}, scale $orig_scale"
        niri msg output "$host_output" mode "${orig_mode_w}x${orig_mode_h}@${orig_mode_rate}"
        niri msg output "$host_output" scale "$orig_scale"
        sleep 0.5
        read -r now_w now_h now_rate now_scale < <(
            niri msg --json outputs | jq -r --arg o "$host_output" '
                .[$o] | .modes[.current_mode] as $m |
                "\($m.width) \($m.height) \($m.refresh_rate / 1000) \(.logical.scale)"')
        if [[ "$now_w" == "$orig_mode_w" && "$now_h" == "$orig_mode_h" && "$now_scale" == "$orig_scale" ]]; then
            ux_log "host output restored and verified: ${now_w}x${now_h}, scale $now_scale"
        else
            ux_log "WARNING: host output restore did not verify — now ${now_w}x${now_h}@${now_scale}, expected ${orig_mode_w}x${orig_mode_h}@${orig_scale}. Re-run manually: niri msg output $host_output mode ${orig_mode_w}x${orig_mode_h}@${orig_mode_rate} && niri msg output $host_output scale $orig_scale"
        fi
    }
    trap restore_host_mode EXIT

    # run-configuration.sh's own --width/--height are HOST-logical (passed straight to the
    # host placement, which sizes the HOST container window) — not nested-logical. At nested
    # scale 2.4 against the host's own scale, a nested-logical window of the floor's size needs
    # a host-logical container of floor × 2.4 ÷ host scale (the session pack's §2.4 worked
    # example). Passing the floor's size directly was tried first, in the 880x700 days, and
    # produced a measured nested-logical of only half of it — a real harness bug, caught by
    # the RESULTS.md measurement itself disagreeing with the request, not trusted from the
    # command alone (task 033's own "measure the window before believing the frame" lesson).
    run_one "$evidence_root/combo3-guided-200pct-scale" \
        --name combo3 --width "$host_win_w" --height "$host_win_h" --scale 2.4 --mode guided --locale en --theme light

    restore_host_mode
    trap - EXIT
fi

if wanted 4; then
    ux_log "=== combination 4: Expert at ${floor_w}x${floor_h}, English ==="
    run_one "$evidence_root/combo4-expert-${floor_w}x${floor_h}" \
        --name combo4 --width "$floor_w" --height "$floor_h" --mode expert --locale en --theme light
fi

ux_log "requested combinations ($only) run; see $evidence_root/*/RESULTS.md-named files"
