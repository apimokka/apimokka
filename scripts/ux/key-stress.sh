#!/usr/bin/env bash
# Task 097 (D-96) — make the rig's "a key did not do what it should" happen on
# demand, and record what the APPLICATION actually received when it does.
# DIAGNOSTIC, NOT EVIDENCE: it keeps no frame for a reference, uses fixed waits
# on purpose (it is measuring, not driving), and is not an entry point for the
# baselines.
#
# SOLVED (task 103): D-96 was a Tab held past the compositor's repeat delay, which
# winit repeats client-side (never on the wire). The nested compositor now disables
# key repeat. Belt (task 104, D-99): if the application is ever told that repeat is
# on, this probe waits the advertised delay plus 100 ms after each Tab, and stops
# before capturing any frame if the key was released after at least the delay OR is
# still down at that point (a lower bound: time since the press, no release needed),
# or if no press has reached the application's log at all (an unaccounted keystroke:
# it is asked about again for 2 s, then stops the run). With repeat off it cannot fire.
#
# The rig's own failures were of two shapes (task 096, task 098's tiled run):
#   S1  a Tab landed on the WRONG stop (the Dashboard's third Tab, from the search
#       field, showed "Create new workspace" focused, and Return then opened the
#       Create wizard: the application's cursor really was there, not a stale
#       paint);
#   S2  a key changed nothing for 15 s ("the frame never left X").
# Waiting for a frame to change cannot tell those apart from the key being lost,
# late, doubled, or read with the wrong modifier. This presses Tab many times
# around the Dashboard's four-stop cycle (Create, Search, Workspaces, Pins), and
# after EACH press waits a fixed settle, captures, and classifies the frame
# against the four known states. Each press is also bracketed in the
# application's own WAYLAND_DEBUG=client log, so every anomaly comes with the
# key presses, releases, modifier events, commits and frame callbacks the
# application received for that one key, and a second capture 3 s later with no
# input (late, or never?).
#
# Runs with the pointer shield OFF by default (task 097's addendum: diagnose the
# path the deaths happened on) and the window TILED (the owner's instruction).
#
# Usage: bash scripts/ux/key-stress.sh --out-dir DIR [--tabs N] [--settle S]
#                                       [--max-anomalies N]

set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
repository_root=$(cd -- "$script_dir/../.." 2>/dev/null && pwd -P) || exit 2
# shellcheck source=scripts/ux/lib.sh
source "$script_dir/lib.sh"
# shellcheck source=scripts/ux/app-nav.sh
source "$script_dir/app-nav.sh"

export UX_HOST_WINDOW=${UX_HOST_WINDOW:-tiled}
export UX_POINTER_SHIELD=${UX_POINTER_SHIELD:-0}
scale=1.2 width=1280 height=720
out_dir= tabs=200 settle=0.5 max_anomalies=5
while (( $# > 0 )); do
    case "$1" in
        --out-dir) out_dir=$2; shift 2 ;;
        --tabs) tabs=$2; shift 2 ;;
        --settle) settle=$2; shift 2 ;;
        --max-anomalies) max_anomalies=$2; shift 2 ;;
        *) ux_die "unknown argument: $1" ;;
    esac
done
[[ -n "$out_dir" ]] || ux_die "--out-dir is required"
mkdir -p -- "$out_dir"
out_dir=$(cd -- "$out_dir" && pwd -P)
mkdir -p -- "$out_dir/_checkpoints" "$out_dir/refs" "$out_dir/anomalies"

ux_machine_guard "$out_dir/stress-MACHINE.env"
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

wl_log="$out_dir/_app-wayland.log"
: >"$wl_log"
export UX_APP_STDERR="$wl_log"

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

if ux_pointer_shield_wanted; then
    read -r shield_pid shield_log < <(ux_start_pointer_shield "$nested_display" "$out_dir")
    pointer_note="controlled (shield on)"
else
    pointer_note="uncontrolled (UX_POINTER_SHIELD=0), as task 097's addendum instructs"
fi

mapfile -t xdg_env < <(ux_isolation_env "$out_dir/_scratch")
app_pid=$(ux_launch_app "$binary" -u DISPLAY "WAYLAND_DISPLAY=$nested_display" WAYLAND_DEBUG=client "${xdg_env[@]}")
app_win_id=$(ux_nested_window_id "$nested_sock" 10 "$app_pid") || ux_die "no nested window for the application"
ux_bind_instance "$nested_sock" "$app_pid"
ux_assert_focus "$nested_sock" "$app_pid"

# What the host says about OUR window only (never the owner's other windows:
# filtered by id before anything is written), the workspaces' active flags (no
# titles), the session's idle/lock hints, and the load.
host_state() {
    {
        niri msg -j windows 2>/dev/null | jq -c --argjson id "$host_win_id" \
            '[.[]|select(.id==$id)|{host_window_focused:.is_focused,floating:.is_floating,workspace:.workspace_id,layout:(.layout // null)}]' 2>/dev/null
        niri msg -j workspaces 2>/dev/null | jq -c '[.[]|{id,is_active,is_focused}]' 2>/dev/null
        loginctl show-session "${XDG_SESSION_ID:-self}" -p IdleHint -p LockedHint 2>/dev/null | tr '\n' ' '
        printf 'load=%s\n' "$(cut -d' ' -f1-3 /proc/loadavg)"
    } | sed 's/^/    /'
}

{
    printf 'pointer: %s\nwindow: tiled %sx%s\nsettle: %s s after each Tab (a fixed wait, on purpose: this measures, it does not drive)\n' \
        "$pointer_note" "$width" "$height" "$settle"
    printf 'host state at start:\n'; host_state
} >"$out_dir/summary.txt"

prev=
ux_app_select_mode "$nested_display" "$nested_sock" "$app_win_id" "$out_dir" prev guided
ux_app_step "$nested_display" "$nested_sock" "$app_win_id" "$out_dir/_checkpoints/stress-welcome.png" prev key Tab "Welcome's Open workspace focused"
ux_app_step "$nested_display" "$nested_sock" "$app_win_id" "$out_dir/_checkpoints/stress-dashboard.png" prev key Return "the Dashboard"

# The four states, learned from the first four Tabs with the rig's ordinary wait.
for k in 1 2 3 4; do
    ux_app_step "$nested_display" "$nested_sock" "$app_win_id" "$out_dir/_checkpoints/stress-ref-$k.png" prev key Tab "Dashboard Tab $k of the reference cycle"
    cp -- "$out_dir/_checkpoints/stress-ref-$k.png" "$out_dir/refs/ref-$(( k - 1 )).png"
done
for a in 0 1 2 3; do for b in 0 1 2 3; do
    (( a < b )) || continue
    cmp -s "$out_dir/refs/ref-$a.png" "$out_dir/refs/ref-$b.png" && ux_die "reference states $a and $b are identical: the four-stop cycle is not what this expects"
done; done
ux_log "reference cycle learned (4 states); stressing: $tabs further Tabs"

tsv="$out_dir/iterations.tsv"
printf 'k\texpected\tgot\tdiff_px\tt_send_ms\thost_focused\twire\n' >"$tsv"
updates="$out_dir/updates.txt"; : >"$updates"
cur="$out_dir/_cur.png"
expected=0 anomalies=0 done_tabs=0
# Task 104 (D-99): what the compositor advertised is read ONCE, here, from the log
# (the last repeat_info in it; the nested compositor's config does not change during
# a run), and passed to every check. A log that never advertised one cannot be called
# safe, so that is a death, not a pass.
read -r krate kdelay < <(python3 "$script_dir/key-stress.py" repeat-info "$wl_log")
[[ "$krate" =~ ^[0-9]+$ ]] || ux_die "the application's wire log carries no repeat_info: the probe cannot say whether a key can repeat, so it will not run"
# With repeat on, a keystroke can only be certified once the delay has passed, so the
# wait before looking is at least the delay plus 100 ms (a fixed wait, on purpose:
# this measures, it does not drive). With repeat off (rate 0, the default) nothing
# can be synthesised and the ordinary settle stands.
wait_s=$(python3 "$script_dir/key-stress.py" wait "$settle" "$krate" "$kdelay")
ux_log "key repeat as the application was told: rate $krate, delay $kdelay ms; waiting $wait_s s after each Tab"
for (( k = 5; k < 5 + tabs; k++ )); do
    before=$(stat -c %s "$wl_log")
    t0=$(date +%s%3N)
    ux_wtype_key "$nested_display" Tab
    sleep "$wait_s"
    # Tasks 103/104 (D-96, D-99): a keystroke held for as long as the compositor's
    # advertised repeat delay is VOID (winit repeats it client-side, off the wire, and
    # the application treats each repeat as a fresh Tab). A key whose release is in the
    # window has an exact hold; a key still DOWN has only a floor (elapsed since its
    # press), and if the floor already reaches the delay it is void without waiting for
    # a release. Said and stopped before any frame is captured. With repeat disabled
    # (the default) it cannot fire; it is the belt for a config that someone changes.
    # `pending` is a key still down below the delay (the press was read late): re-asked
    # for up to two seconds, then treated as undecided, which also stops the run.
    vtry=0
    while :; do
        read -r vstate vhold vrest < <(python3 "$script_dir/key-stress.py" void "$wl_log" "$before" "$(stat -c %s "$wl_log")" "$krate" "$kdelay" "$(date -u +%T.%6N)")
        [[ "$vstate" == pending ]] && (( vtry < 10 )) || break
        vtry=$(( vtry + 1 ))
        sleep 0.2
    done
    if [[ "$vstate" != ok ]]; then
        {
            if [[ "$vstate" == void ]]; then
                printf '\nVOID KEYSTROKE at Tab %s: held %s ms (%s); the application would have received ~%s repeated Tab(s).\n' "$k" "$vhold" "${vrest#* }" "${vrest%% *}"
            elif [[ "${vrest:-}" == none ]]; then
                printf '\nUNACCOUNTED KEYSTROKE at Tab %s: no key press had reached the application'"'"'s log after the wait and 2 s of asking, so what the key did cannot be certified.\n' "$k"
            else
                printf '\nUNDECIDED KEYSTROKE at Tab %s: still down after %s ms (a floor) and below the %s ms delay after 2 s of asking; the press was read very late.\n' "$k" "$vhold" "$kdelay"
            fi
            printf 'A "floor" is the time since the press with no release yet, a lower bound, not a measurement.\n'
            printf 'Stopped before any frame was captured: a held key is not a keystroke (tasks 103/104, D-96).\n'
        } | tee -a "$out_dir/summary.txt" >&2
        exit 5
    fi
    ux_capture "$nested_sock" "$app_win_id" "$cur" >/dev/null
    after=$(stat -c %s "$wl_log")
    read -r got diff < <(python3 "$script_dir/key-stress.py" classify "$out_dir/refs" "$cur")
    wire=$(python3 "$script_dir/key-stress.py" wire "$wl_log" "$before" "$after")
    hf=$(niri msg -j windows 2>/dev/null | jq -r --argjson id "$host_win_id" '[.[]|select(.id==$id)|.is_focused][0]' 2>/dev/null)
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$k" "$expected" "$got" "$diff" "$t0" "$hf" "$wire" >>"$tsv"
    # The application's own account of the same key (only present in a build
    # carrying task 097's temporary diagnostic; absent otherwise).
    { printf '== Tab %s (expected %s, got %s)\n' "$k" "$expected" "$got"
      tail -c +$(( before + 1 )) "$wl_log" | head -c $(( after - before )) | grep -a '097-update' | cut -c1-200; } >>"$updates"
    done_tabs=$(( done_tabs + 1 ))
    if [[ "$got" == "$expected" ]]; then
        expected=$(( (expected + 1) % 4 ))
        continue
    fi

    anomalies=$(( anomalies + 1 ))
    ux_log "ANOMALY $anomalies at Tab $k: expected state $expected, the frame is state $got ($diff px from it); wire: $wire"
    cp -- "$cur" "$out_dir/anomalies/tab-$k-expected-$expected-got-$got.png"
    before2=$after
    sleep 3
    ux_capture "$nested_sock" "$app_win_id" "$cur" >/dev/null
    after2=$(stat -c %s "$wl_log")
    read -r late late_diff < <(python3 "$script_dir/key-stress.py" classify "$out_dir/refs" "$cur")
    wire2=$(python3 "$script_dir/key-stress.py" wire "$wl_log" "$before2" "$after2")
    cp -- "$cur" "$out_dir/anomalies/tab-$k-3s-later-got-$late.png"
    {
        printf '\nANOMALY %s at Tab %s (t=%s ms): expected state %s, frame was %s (%s px)\n' "$anomalies" "$k" "$t0" "$expected" "$got" "$diff"
        printf '  the application received for that key:           %s\n' "$wire"
        printf '  3 s later with no input the frame is state %s (%s px); the application received: %s\n' "$late" "$late_diff" "$wire2"
        printf '  host state now:\n'; host_state
    } >>"$out_dir/summary.txt"
    # Resynchronise on what the application really shows, so one anomaly does not
    # make every later press look wrong.
    if [[ "$late" != -1 ]]; then expected=$(( (late + 1) % 4 )); elif [[ "$got" != -1 ]]; then expected=$(( (got + 1) % 4 )); else break; fi
    (( anomalies < max_anomalies )) || break
done

{
    printf '\nTabs pressed after the reference cycle: %s; anomalies: %s\n' "$done_tabs" "$anomalies"
    printf 'host state at end:\n'; host_state
    printf 'application events received in total: key presses %s, releases %s, modifier events %s\n' \
        "$(grep -c 'wl_keyboard#[0-9]*\.key(.*, 1)$' "$wl_log")" "$(grep -c 'wl_keyboard#[0-9]*\.key(.*, 0)$' "$wl_log")" "$(grep -c 'wl_keyboard#[0-9]*\.modifiers(' "$wl_log")"
} >>"$out_dir/summary.txt"
ux_log "done: $done_tabs Tabs, $anomalies anomalies; see $out_dir/summary.txt"
cat "$out_dir/summary.txt" >&2
(( anomalies == 0 )) || exit 4
