#!/usr/bin/env bash
# Self-test for the safety properties of scripts/ux/lib.sh that need no
# display: the focus guard cannot be skipped, the repeat limit cannot be
# reset by deleting a directory, the source check notices a new file or
# environment access, and the nested window is never chosen without a pid.
# Run: bash scripts/ux/rig-selftest.sh
set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

fail=0
# expect <ok|fail> <label> <command...>  — runs in a subshell so a ux_die
# (which exits) is observed as a status, not the end of this script.
expect() {
    local want=$1 label=$2; shift 2
    ( "$@" ) >"$work/out" 2>&1
    local got=$?
    if [[ "$want" == ok && "$got" == 0 ]] || [[ "$want" == fail && "$got" != 0 ]]; then
        printf 'ok    %s\n' "$label"
    else
        printf 'WRONG %s: wanted %s, got exit %s\n%s\n' "$label" "$want" "$got" "$(cat "$work/out")"
        fail=1
    fi
}
says() { # says <substring> <label> — the last run's output must contain it
    if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"; else printf 'WRONG %s: output lacked %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi
}

# The display tools are stubbed for the whole self-test, always: it must run on
# a CI runner that has none of them, and on a desktop it must never be able to
# reach the real session (a broken guard would otherwise type into it). Any
# call is recorded, and section 6 fails if there was one. `jq` and `file` are
# only needed to satisfy lib.sh's startup check.
mkdir -p "$work/stubs"
for tool in niri wtype jq file; do
    printf '#!/bin/sh\necho "%s $*" >> "%s"\nexit 99\n' "$tool" "$work/stub-calls" > "$work/stubs/$tool"
    chmod +x "$work/stubs/$tool"
done
export PATH="$work/stubs:$PATH"

# No 2>/dev/null: if lib.sh cannot load, the reason must reach the output, and
# every expected refusal below also names the reason it must refuse FOR — a
# library that failed to load would otherwise "refuse" everything and pass.
lib() { source "$script_dir/lib.sh"; "$@"; }

# 1. A key cannot be sent before an instance is bound (wtype types into
#    whatever holds focus).
expect fail "ux_wtype_key refuses with no instance bound" lib ux_wtype_key wayland-9 Tab
says "no instance bound" "…and says why"
expect fail "ux_wtype_text refuses with no instance bound" lib ux_wtype_text wayland-9 hello
says "no instance bound" "…for that reason"
expect fail "ux_wtype_ctrl_key refuses with no instance bound" lib ux_wtype_ctrl_key wayland-9 k
says "no instance bound" "…for that reason"
expect fail "ux_wtype_shift_key refuses with no instance bound" lib ux_wtype_shift_key wayland-9 Tab
says "no instance bound" "…for that reason"

# 2. The nested window is never "the first window found".
expect fail "ux_nested_window_id refuses without a pid" lib ux_nested_window_id /nonexistent.sock 1
says "the application pid is required" "…for that reason"

# 3. The repeat limit: 1st silent, 2nd a notice, 3rd refused, and approval
#    is recorded. The ledger is a file, so deleting an evidence directory
#    does not reset it.
ledger="$work/ledger"
expect ok "1st run of a capture set passes" lib ux_note_capture_set "$ledger" "dir|set"
expect ok "2nd run passes" lib ux_note_capture_set "$ledger" "dir|set"
says "SECOND run" "…with a notice to say so in the review request"
expect fail "3rd run is refused" lib ux_note_capture_set "$ledger" "dir|set"
says "ask the architect" "…naming the architect"
expect ok "a different capture set is unaffected" lib ux_note_capture_set "$ledger" "dir|other"
expect ok "3rd run passes when approved" env UX_RERUN_APPROVED="architect, test" bash -c "source '$script_dir/lib.sh' 2>/dev/null; ux_note_capture_set '$ledger' 'dir|set'"
says "approved: architect, test" "…and the approval is logged"

# 4. The source check passes a clean tree and fails on a new file read.
tree="$work/tree"
mkdir -p "$tree/crates/app/src/app" "$tree/crates/model/src" "$tree/crates/i18n/src"
echo 'fn ok() {}' > "$tree/crates/app/src/lib.rs"
expect ok "source check passes a tree with no file access" lib ux_assert_app_reads_no_files "$tree"
echo 'fn bad() { let _ = std::fs::read_to_string("x"); }' > "$tree/crates/model/src/bad.rs"
expect fail "source check fails when production code reads a file" lib ux_assert_app_reads_no_files "$tree"
says "now touches files or the environment" "…for that reason"
echo 'fn bad() { let _ = std::env::var("HOME"); }' > "$tree/crates/model/src/bad.rs"
expect fail "…or reads the environment" lib ux_assert_app_reads_no_files "$tree"
says "now touches files or the environment" "…for that reason"

# 5. Isolation: an application-owned path under the XDG dirs is an error;
#    third-party entries are only reported.
iso="$work/iso"
expect ok "isolation env creates four directories" lib ux_isolation_env "$iso"
mkdir -p "$iso/xdg/cache/mesa_shader_cache"
expect ok "a third-party cache entry is reported, not failed" lib ux_assert_isolation "$iso"
mkdir -p "$iso/xdg/config/apimokka"
expect fail "an application-owned path fails the run" lib ux_assert_isolation "$iso"
says "its own path under the isolated XDG directories" "…for that reason"

# 5b. Task 086: the rig refuses to capture when the window is not the size it
#     asked for. The host's answer is replaced by a function, so this needs no
#     display (and `niri` here is a shell function that succeeds and changes
#     nothing, which is exactly the failure being guarded: three actions that
#     return 0 and leave the window tiled).
geom() { # geom '<geometry the host reports>' <command...> — runs with that answer
    local reported=$1; shift
    bash -c 'source "$1/lib.sh"; shift; reported=$1; shift
             ux_host_window_geometry() { echo "$reported"; }
             ux_host_hide_window() { return 0; }   # 5b is about the size; 5c about the move
             niri() { return 0; }
             UX_HOST_SETTLE_TICKS=2
             "$@"' _ "$script_dir" "$reported" "$@"
}
expect fail "a tiled host window is refused (the 1042x1144 of task 077)" geom 'tiled 1042 1144' ux_assert_host_window_size 7 1280 720
says "host window 7 is 'tiled 1042 1144'" "…naming what it found"
says "nothing was captured" "…and that nothing was captured"
expect fail "floating at the right width but the wrong height is refused" geom 'floating 1280 1144' ux_assert_host_window_size 7 1280 720
expect fail "a window that has gone is refused" geom 'gone' ux_assert_host_window_size 7 1280 720
expect ok "floating at exactly the size asked for passes" geom 'floating 1280 720' ux_assert_host_window_size 7 1280 720
expect fail "float-and-resize with actions that return 0 and do nothing dies" geom 'tiled 1042 1144' ux_host_float_and_resize 7 1280 720
says "not 'floating 1280 720'" "…for that reason"
expect ok "float-and-resize passes when the read-back agrees" geom 'floating 1280 720' ux_host_float_and_resize 7 1280 720
says "read back" "…and logs the read-back"
# Task 092: the static (tiled) window has the same guard, with "tiled" in the answer.
expect fail "a tiled window of the wrong height is refused" geom 'tiled 1280 1144' ux_assert_host_tiled_size 7 1280 720
says "not 'tiled 1280 720'" "…naming both"
says "nothing was captured" "…and that nothing was captured"
expect fail "a floating window is not what the tiled path asked for" geom 'floating 1280 720' ux_assert_host_tiled_size 7 1280 720
expect fail "a window that has gone is refused (tiled path)" geom 'gone' ux_assert_host_tiled_size 7 1280 720
expect ok "tiled at exactly the size asked for passes" geom 'tiled 1280 720' ux_assert_host_tiled_size 7 1280 720
expect fail "tile-and-resize with actions that do nothing dies" geom 'tiled 1042 1144' ux_host_tile_and_resize 7 1280 720
expect ok "tile-and-resize passes when the read-back agrees, and logs it" geom 'tiled 1280 720' ux_host_tile_and_resize 7 1280 720
says "is tiled at 1280x720" "…the read-back is logged"
# Task 101 (D-97): the default is TILED. The first case is the old "defaults to
# floating" case inverted (not deleted): with nothing set, the host answers
# 'tiled' and the read-back says so; a host that answers 'floating' now fails.
expect ok "place_window defaults to the tiled (static) window" env -u UX_HOST_WINDOW bash -c 'source "$1/lib.sh"; ux_host_window_geometry() { echo "tiled 1280 720"; }; niri() { return 0; }; UX_HOST_SETTLE_TICKS=2; ux_host_place_window 7 1280 720' _ "$script_dir"
says "is tiled at 1280x720" "…reading back tiled"
expect fail "…and a window that came back floating is refused on the default path" env -u UX_HOST_WINDOW bash -c 'source "$1/lib.sh"; ux_host_window_geometry() { echo "floating 1280 720"; }; niri() { return 0; }; UX_HOST_SETTLE_TICKS=2; ux_host_place_window 7 1280 720' _ "$script_dir"
expect ok "UX_HOST_WINDOW=tiled takes the tiled path" env UX_HOST_WINDOW=tiled bash -c 'source "$1/lib.sh"; ux_host_window_geometry() { echo "tiled 1280 720"; }; niri() { return 0; }; UX_HOST_SETTLE_TICKS=2; ux_host_place_window 7 1280 720' _ "$script_dir"
says "is tiled at 1280x720" "…reading back tiled"
expect ok "UX_HOST_WINDOW=floating names the 086 path explicitly" env UX_HOST_WINDOW=floating bash -c 'source "$1/lib.sh"; ux_host_window_geometry() { echo "floating 1280 720"; }; niri() { return 0; }; UX_HOST_SETTLE_TICKS=2; ux_host_place_window 7 1280 720' _ "$script_dir"
says "is floating at 1280x720" "…and reads back floating"
expect fail "an unknown UX_HOST_WINDOW is refused" env UX_HOST_WINDOW=sideways bash -c 'source "$1/lib.sh"; ux_host_place_window 7 1280 720' _ "$script_dir"
expect fail "hidden mode is refused with the tiled window" env UX_HOST_HIDE=1 bash -c 'source "$1/lib.sh"; niri() { return 0; }; ux_host_tile_and_resize 7 1280 720' _ "$script_dir"
says "opt-in on top of an opt-in" "…and says what it is: an opt-in on top of an opt-in"
expect fail "hidden mode with nothing else set (the default is tiled) is refused" env -u UX_HOST_WINDOW UX_HOST_HIDE=1 bash -c 'source "$1/lib.sh"; niri() { return 0; }; ux_host_place_window 7 1280 720' _ "$script_dir"
for f in run-configuration.sh probe.sh discover-tab-order.sh; do
    expect ok "$f places its window through ux_host_place_window" grep -q 'ux_host_place_window "\$host_win_id"' "$script_dir/$f"
done
# Task 101: the walkthrough is an evidence entry point (it writes a manifest) and had
# been the one that floated the host window by calling the 086 helper directly.
expect ok "walkthrough.sh places its window through ux_host_place_window" grep -q 'ux_host_place_window "\$host_win"' "$script_dir/walkthrough.sh"
expect fail "…and never calls ux_host_float_and_resize itself" grep -v '^ *#' "$script_dir/walkthrough.sh" | grep -q 'ux_host_float_and_resize'
expect ok "walkthrough.sh asks ux_pointer_shield_wanted before it starts the shield" grep -q 'if ux_pointer_shield_wanted; then' "$script_dir/walkthrough.sh"
expect ok "…stops it before its manifest and passes --pointer" grep -q -e '--pointer "\$EVIDENCE/POINTER.txt"' "$script_dir/walkthrough.sh"
for f in probe.sh discover-tab-order.sh; do
    expect fail "$f writes no manifest and does NOT start the shield (no C toolchain to explore)" grep -q 'ux_start_pointer_shield\|ux_pointer_shield_wanted' "$script_dir/$f"
done
# Task 119 (D-77): the rig asks for the application's window floor by reading it from where it
# is defined, and no script or README line types it out. A typed copy stayed at 880x700 for a
# month after the floor rose to 1040x700; the carried run would have asked for a window the
# application refuses.
floorlib() { # floorlib <main.rs content or NONE> -> runs ux_app_min_size against a throwaway tree
    local t="$work/floortree"; rm -rf "$t"; mkdir -p "$t/scripts/ux" "$t/crates/app/src"
    [[ $1 == NONE ]] || printf '%s\n' "$1" > "$t/crates/app/src/main.rs"
    bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2/scripts/ux; ux_app_min_size' _ "$script_dir" "$t"
}
expect ok "ux_app_min_size reads W and H from main.rs's MIN_SIZE" floorlib 'const MIN_SIZE: iced::Size = iced::Size::new(1234.0, 567.0);'
says "1234 567" "…and prints them as whole pixels"
expect ok "…the real tree's answer is the numbers main.rs defines (read independently)" bash -c 'source "$1/lib.sh"; want=$(python3 -I - "$1/../../crates/app/src/main.rs" <<PY
import re,sys
m=re.search(r"^const MIN_SIZE: iced::Size = iced::Size::new\(([0-9.]+), *([0-9.]+)\);", open(sys.argv[1]).read(), re.M)
print(int(float(m.group(1))), int(float(m.group(2))))
PY
); [[ "$(ux_app_min_size)" == "$want" ]]' _ "$script_dir"
expect fail "…no MIN_SIZE line is a death, not a default" floorlib 'const LAUNCH_SIZE: iced::Size = iced::Size::new(1280.0, 720.0);'
says "the window floor cannot be read, and is not guessed" "…saying so"
expect fail "…fractional pixels are refused, not rounded" floorlib 'const MIN_SIZE: iced::Size = iced::Size::new(1040.5, 700.0);'
says "not whole pixels" "…saying so"
expect fail "…an unreadable main.rs is a death" floorlib NONE
says "cannot read" "…saying so"
nolit() { # nolit <label-less> <files...> -> exit 0 when no non-comment line holds the retired or stale floor
    ! grep -vhE '^[[:space:]]*#' "$@" | grep -E '(^|[^0-9.])(880|1760)([^0-9]|$)'
}
# (this file is left out of its own scan: its rows hold the numbers in quotes, by necessity)
expect ok "no rig script types the retired floor (880, or 1760 = twice it) outside a comment" bash -c "$(declare -f nolit); nolit \$(ls '$script_dir'/*.sh | grep -v rig-selftest.sh)"
expect fail "…and that check can see one (a line holding 880 is found)" bash -c "$(declare -f nolit); printf 'x=\$((880))\n' > '$work/lit.sh'; nolit '$work/lit.sh'"
expect ok "the README documents no window size as 880 or 1760" bash -c '! grep -E "(^|[^0-9.])(880|1760)([^0-9]|$)" "$1/README.md"' _ "$script_dir"
expect ok "run-mandatory-combinations.sh reads the floor, and names its evidence directories from it" bash -c 'grep -q "read -r floor_w floor_h < <(ux_app_min_size)" "$1/run-mandatory-combinations.sh" && grep -q "combo1-japanese-\${floor_w}x\${floor_h}" "$1/run-mandatory-combinations.sh" && grep -q "combo4-expert-\${floor_w}x\${floor_h}" "$1/run-mandatory-combinations.sh"' _ "$script_dir"
expect ok "…and combination 3 derives its host window from it and refuses a host mode too small for it" bash -c 'grep -q "host_win_w=" "$1/run-mandatory-combinations.sh" && grep -q "need_phys_w" "$1/run-mandatory-combinations.sh" && grep -q -e "--width \"\$host_win_w\"" "$1/run-mandatory-combinations.sh"' _ "$script_dir"

# Task 117 (D-86): the walkthrough driver waits on states, not durations. Three bare
# `sleep`s there (after every action, after the window appeared, after the warm-up key)
# were the defect task 090 removed from the other driver. `sleep` is allowed ONLY inside a
# loop (a poll interval; each of today's is reviewed and listed below), so a pause cannot
# come back at any of the three sites or a fourth. The check is awk over the file's text:
# it counts loop openers and closers, flags a `sleep` at depth 0, and reports a file whose
# loops do not balance as unreadable rather than clean. What it cannot see: that a loop
# which sleeps re-reads state (review does that), so the SET of sleeps is pinned too.
bare_sleeps() { # bare_sleeps <file> -> prints "line: text" for each sleep outside a loop; exit 3 if loops do not balance
    awk '
        { line = $0; sub(/^[ \t]*#.*/, "", line); sub(/[ \t]#[^"\047]*$/, "", line) }
        { opens = 0; closes = 0; tmp = line
          while (match(tmp, /(^[ \t]*|[;&|][ \t]*)(while|for|until)[ \t]/)) { opens++; tmp = substr(tmp, RSTART + RLENGTH) }
          tmp = line
          while (match(tmp, /(^[ \t]*|;[ \t]*)done([ \t;)<&|]|$)/)) { closes++; tmp = substr(tmp, RSTART + RLENGTH) } }
        line ~ /(^|[ \t;&|(])sleep[ \t]+[0-9]/ { if (depth == 0 && !(opens > 0 && line ~ /;[ \t]*do[ \t]/)) print NR ": " $0 }
        { depth += opens - closes }
        END { if (depth != 0) exit 3 }
    ' "$1"
}
loops_sleeps() { # the sleeps that ARE in loops, as text, in order
    grep -vE '^[ \t]*#' "$1" | grep -oE '(^|[ \t;&|(])sleep[ \t]+[0-9.]+' | sed -E 's/^[ \t;&|(]+//'
}
printf 'while :; do\n    sleep 0.5\ndone\n' > "$work/sl-poll.sh"
printf 'act() {\n    x "$@"\n    sleep 1.0\n    take_frame\n}\n' > "$work/sl-pause.sh"
printf 'for _ in 1 2 3; do [[ -f f ]] || break; sleep 0.5; done\nsleep 2\n' > "$work/sl-oneliner.sh"
printf 'while :; do\n    sleep 0.5\n' > "$work/sl-unbalanced.sh"
printf '# sleep 2 in a comment\nx=1 # sleep 3 trailing\n' > "$work/sl-comment.sh"
expect ok "bare-sleep check: a sleep inside a loop is a poll interval, not a pause" bash -c "$(declare -f bare_sleeps); [[ -z \$(bare_sleeps '$work/sl-poll.sh') ]]"
expect fail "…a sleep in a function body is a pause" bash -c "$(declare -f bare_sleeps); [[ -z \$(bare_sleeps '$work/sl-pause.sh') ]]"
expect fail "…a one-line loop does not excuse a bare sleep after it" bash -c "$(declare -f bare_sleeps); [[ -z \$(bare_sleeps '$work/sl-oneliner.sh') ]]"
expect ok "…a one-line loop's own sleep is a poll interval" bash -c "$(declare -f bare_sleeps); [[ \$(bare_sleeps '$work/sl-oneliner.sh' | wc -l) == 1 ]]"
expect fail "…a file whose loops do not balance is unreadable, not clean" bash -c "$(declare -f bare_sleeps); bare_sleeps '$work/sl-unbalanced.sh'"
expect ok "…a sleep in a comment is not a sleep" bash -c "$(declare -f bare_sleeps); [[ -z \$(bare_sleeps '$work/sl-comment.sh') ]]"
expect ok "walkthrough.sh has no sleep outside a loop (task 117: no pause after an action, after the window, after the warm-up key)" bash -c "$(declare -f bare_sleeps); [[ -z \$(bare_sleeps '$script_dir/walkthrough.sh') ]]"
expect ok "…and its loops balance, so that is not a parse failure" bash -c "$(declare -f bare_sleeps); bare_sleeps '$script_dir/walkthrough.sh' >/dev/null"
expect ok "…and its sleeps are exactly the five poll intervals reviewed (a new one is a decision)" bash -c "$(declare -f loops_sleeps); [[ \$(loops_sleeps '$script_dir/walkthrough.sh' | paste -sd'|') == 'sleep 0.4|sleep 0.5|sleep 0.25|sleep 1|sleep 0.5' ]]"
expect ok "…and take_frame/act/serve ask for an effect and wait on states (ux_await_effect, ux_await_frame)" bash -c 'grep -q "take_frame \"\$description\" effect" "$1/walkthrough.sh" && grep -q "ux_await_effect" "$1/walkthrough.sh" && [[ $(grep -c "^    UX_SETTLE_POLLS=[0-9] ux_await_frame" "$1/walkthrough.sh") == 2 ]]' _ "$script_dir"

# Task 103 (D-96): one keystroke must be one keystroke. Every nested compositor is
# configured with repeat-rate 0, so nothing can synthesise a held key; the belt in
# ux_start_nested_compositor refuses a config without it; the manifest says so only
# where the config says so.
for f in run-configuration.sh probe.sh discover-tab-order.sh hidden-paint-proof.sh pointer-shield-proof.sh key-stress.sh walkthrough.sh; do
    expect ok "$f disables key repeat in the config it writes" grep -q '^ *ux_nested_disable_key_repeat ' "$script_dir/$f"
done
kdl="$work/repeat.kdl"
printf 'output "winit" {\n    scale 1.2\n}\n' > "$kdl"
expect fail "a config that says nothing about key repeat is not 'disabled'" bash -c 'source "$1/lib.sh"; ux_nested_config_disables_key_repeat "$2"' _ "$script_dir" "$kdl"
expect fail "…and the nested compositor is not started with it" bash -c 'source "$1/lib.sh"; ux_start_nested_compositor "$2" "$3"' _ "$script_dir" "$kdl" "$work/n.log"
says "does not disable key repeat" "…and the refusal says why"
bash -c 'source "$1/lib.sh"; ux_nested_disable_key_repeat "$2"' _ "$script_dir" "$kdl"
expect ok "after ux_nested_disable_key_repeat the config disables it" bash -c 'source "$1/lib.sh"; ux_nested_config_disables_key_repeat "$2"' _ "$script_dir" "$kdl"
printf 'output "winit" {\n    scale 1.2\n}\nrepeat-rate 0\n' > "$work/repeat-bare.kdl"
expect fail "a bare 'repeat-rate 0' outside input { keyboard { } } is not 'disabled' (task 104)" bash -c 'source "$1/lib.sh"; ux_nested_config_disables_key_repeat "$2"' _ "$script_dir" "$work/repeat-bare.kdl"
printf '// repeat-rate 0\ninput { keyboard { repeat-rate 25 } }\n' > "$work/repeat-comment.kdl"
expect fail "a commented-out or non-zero repeat-rate is not 'disabled'" bash -c 'source "$1/lib.sh"; ux_nested_config_disables_key_repeat "$2"' _ "$script_dir" "$work/repeat-comment.kdl"
expect ok "the manifest's key repeat line is read from the config: disabled" bash -c 'source "$1/lib.sh"; ux_key_repeat_provenance "$2" | grep -q "^key repeat: disabled"' _ "$script_dir" "$kdl"
expect ok "…and says 'not controlled' for a config that does not" bash -c 'source "$1/lib.sh"; ux_key_repeat_provenance "$2" | grep -q "^key repeat: not controlled"' _ "$script_dir" "$work/repeat-comment.kdl"
for f in run-configuration.sh walkthrough.sh; do
    expect ok "$f passes --key-repeat to its manifest" grep -q -e '--key-repeat ' "$script_dir/$f"
done
# The detector: the arithmetic the rig gates on, with the holds recorded in task 097's run.
kp() { python3 "$script_dir/key-stress.py" "$@"; }
expect ok "a 652.6 ms hold at repeat_info(25, 600) is 2 repeats" bash -c '[[ $(python3 "$1/key-stress.py" repeats 652.6 25 600) == 2 ]]' _ "$script_dir"
expect ok "a 997.3 ms hold is 10 repeats" bash -c '[[ $(python3 "$1/key-stress.py" repeats 997.3 25 600) == 10 ]]' _ "$script_dir"
expect ok "the longest clean hold, 582.9 ms, is 0 repeats" bash -c '[[ $(python3 "$1/key-stress.py" repeats 582.9 25 600) == 0 ]]' _ "$script_dir"
expect ok "a hold of exactly the delay has had its first repeat (convention)" bash -c '[[ $(python3 "$1/key-stress.py" repeats 600 25 600) == 1 ]]' _ "$script_dir"
expect ok "with repeat disabled (rate 0) no hold repeats" bash -c '[[ $(python3 "$1/key-stress.py" repeats 5000 0 600) == 0 ]]' _ "$script_dir"
# Task 104 (D-99): the detector is judged on the window it is really given: a press
# whose release has NOT arrived yet. (Task 103's rows all carried both ends, which the
# in-situ call cannot supply, and passed for a reason it could not.) `now` is the log's
# own clock, passed explicitly so the rows are exact.
kv() { python3 "$script_dir/key-stress.py" void "$1" 0 "$(stat -c %s "$1")" "$2" "$3" "$4"; }
fake="$work/wl.log"
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(25, 600)\n[10:00:03.000000] wl_keyboard#19.key(9, 3000, 15, 1)\n' > "$fake"
expect ok "a press with NO release, 700 ms ago, past the delay, is VOID as a floor (3 repeats)" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:03.700000) == "void 700.0 3 floor" ]]' _ "$script_dir" "$fake" "$(stat -c %s "$fake")"
expect ok "…the same press 500 ms ago, under the delay, is pending (undecided)" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:03.500000) == "pending 500.0 floor" ]]' _ "$script_dir" "$fake" "$(stat -c %s "$fake")"
expect ok "…with repeat disabled (rate 0) it is not void however long it is down" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 0 600 10:00:09.000000) == "ok 6000.0 floor" ]]' _ "$script_dir" "$fake" "$(stat -c %s "$fake")"
printf '[10:00:03.653000] wl_keyboard#19.key(10, 3653, 15, 0)\n' >> "$fake"
expect ok "a 653 ms Tab WITH its release is VOID, exact, with its repeats counted" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:04.000000) == "void 653.0 2 exact" ]]' _ "$script_dir" "$fake" "$(stat -c %s "$fake")"
printf '[10:00:05.000000] wl_keyboard#19.key(11, 5000, 15, 1)\n[10:00:05.100000] wl_keyboard#19.key(12, 5100, 15, 0)\n' > "$work/wl-short.log"
expect ok "a 100 ms Tab with its release is ok, exact" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:05.500000) == "ok 100.0 exact" ]]' _ "$script_dir" "$work/wl-short.log" "$(stat -c %s "$work/wl-short.log")"
# Task 105 (D-99): a window with NOTHING in it. The press can be read by the
# application well after the send (1.6 s in two of task 097's five anomalies), so an
# empty window is "cannot see", never "ok": pending with repeat on; ok with repeat off,
# so the evidence path can never false-stop.
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(25, 600)\n' > "$work/wl-empty.log"
expect ok "an EMPTY window with repeat on is pending (unaccounted), not ok" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:00.700000) == "pending 0.0 none" ]]' _ "$script_dir" "$work/wl-empty.log" "$(stat -c %s "$work/wl-empty.log")"
expect ok "…with repeat off (rate 0) it is ok however long nothing was seen" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 0 600 10:00:09.000000) == "ok 0.0 exact" ]]' _ "$script_dir" "$work/wl-empty.log" "$(stat -c %s "$work/wl-empty.log")"
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(25, 600)\n[10:00:03.000000] wl_keyboard#19.key(9, 3000, 15, 0)\n' > "$work/wl-relonly.log"
expect ok "a release with no press in the window is unaccounted too (pending)" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:04.000000) == "pending 0.0 none" ]]' _ "$script_dir" "$work/wl-relonly.log" "$(stat -c %s "$work/wl-relonly.log")"
expect ok "key-stress.sh words the unaccounted stop as what it is" grep -q 'UNACCOUNTED KEYSTROKE' "$script_dir/key-stress.sh"
# Boundary convention (a release at exactly the delay is a race, so this is not a
# measurement): held for exactly the delay is void, as `repeats` says it has had its
# first repeat. Without this row `>=` and `>` in the detector are the same.
printf '[10:00:03.000000] wl_keyboard#19.key(9, 3000, 15, 1)\n[10:00:03.600000] wl_keyboard#19.key(10, 3600, 15, 0)\n' > "$work/wl-edge.log"
expect ok "a Tab held for exactly the delay is void (convention)" bash -c '[[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 10:00:04.000000) == "void 600.0 1 exact" ]]' _ "$script_dir" "$work/wl-edge.log" "$(stat -c %s "$work/wl-edge.log")"
# The repeat_info in force is the LAST one in the log, not the first.
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(25, 600)\n[10:00:01.000000] wl_keyboard#19.repeat_info(0, 600)\n' > "$work/wl-two.log"
expect ok "repeat-info reports the last repeat_info in the log (the one in force)" bash -c '[[ $(python3 "$1/key-stress.py" repeat-info "$2") == "0 600" ]]' _ "$script_dir" "$work/wl-two.log"
printf '[10:00:00.000000] wl_display#1.get_registry()\n' > "$work/wl-none.log"
expect ok "…and says unknown for a log that never advertised one" bash -c '[[ $(python3 "$1/key-stress.py" repeat-info "$2") == unknown ]]' _ "$script_dir" "$work/wl-none.log"
# The call site: rate and delay read once, before the loop; the wait covers the delay;
# the run dies on an unknown; the stop happens before the capture.
expect ok "key-stress.sh reads repeat_info once, before its loop" bash -c '[[ $(grep -c "key-stress.py\" repeat-info" "$1/key-stress.sh") == 1 ]]' _ "$script_dir"
expect ok "…and passes the rate and delay to every void check" grep -q 'void "\$wl_log" "\$before" "\$(stat -c %s "\$wl_log")" "\$krate" "\$kdelay"' "$script_dir/key-stress.sh"
expect ok "…and takes its wait from key-stress.py wait" grep -q 'key-stress.py" wait "\$settle" "\$krate" "\$kdelay"' "$script_dir/key-stress.sh"
# The in-situ sequence, end to end in the arithmetic: a Tab is sent, the probe waits as
# long as `wait` says, and looks at a log that holds the press and NO release (a key
# held for good). With repeat on, that must already be void; with repeat off, the
# ordinary settle stands and it is ok.
expect ok "the wait with repeat on (settle 0.5, 25, 600) is 0.7 s" bash -c '[[ $(python3 "$1/key-stress.py" wait 0.5 25 600) == 0.7 ]]' _ "$script_dir"
expect ok "…and with repeat off is the settle, 0.5 s" bash -c '[[ $(python3 "$1/key-stress.py" wait 0.5 0 600) == 0.5 ]]' _ "$script_dir"
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(25, 600)\n[10:00:03.000000] wl_keyboard#19.key(9, 3000, 15, 1)\n' > "$work/wl-insitu.log"
expect ok "press, wait as told, look: a Tab that never releases is already VOID" bash -c '
    w=$(python3 "$1/key-stress.py" wait 0.5 25 600)
    now=$(python3 -c "print(\"10:00:%09.6f\" % (3.0 + $w))")
    [[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 "$now") == void* ]]' _ "$script_dir" "$work/wl-insitu.log" "$(stat -c %s "$work/wl-insitu.log")"
expect fail "…and with only the 0.5 s settle (the task 103 call site) it is NOT yet void" bash -c '
    now=$(python3 -c "print(\"10:00:%09.6f\" % (3.0 + 0.5))")
    [[ $(python3 "$1/key-stress.py" void "$2" 0 "$3" 25 600 "$now") == void* ]]' _ "$script_dir" "$work/wl-insitu.log" "$(stat -c %s "$work/wl-insitu.log")"
expect ok "…and dies on a log that never advertised repeat_info" grep -q 'carries no repeat_info' "$script_dir/key-stress.sh"
expect ok "key-stress.sh checks for a void keystroke BEFORE it captures" bash -c 'v=$(grep -n "key-stress.py\" void" "$1/key-stress.sh" | head -1 | cut -d: -f1); c=$(grep -n "ux_capture \"\$nested_sock\" \"\$app_win_id\" \"\$cur\"" "$1/key-stress.sh" | head -1 | cut -d: -f1); (( v < c ))' _ "$script_dir"
expect ok "key-stress.sh stops on a void keystroke before it captures" grep -q 'VOID KEYSTROKE' "$script_dir/key-stress.sh"
# A resize that lands late (it did, on a busy machine) is waited for, not refused.
printf 0 > "$work/polls"
expect ok "a resize that lands on the third read is waited for" bash -c '
    source "$1/lib.sh"; work=$2
    ux_host_window_geometry() { n=$(<"$work/polls"); printf %s $((n+1)) > "$work/polls"; if (( n >= 2 )); then echo "floating 1280 720"; else echo "floating 1280 1144"; fi; }
    ux_host_hide_window() { return 0; }
    niri() { return 0; }
    UX_HOST_SETTLE_TICKS=10
    ux_host_float_and_resize 7 1280 720' _ "$script_dir" "$work"
# A frame of the wrong size is deleted and the run dies; nothing is left to hash.
printf 'x' > "$work/frame.png"
expect fail "a frame of the wrong size is refused" bash -c '
    source "$1/lib.sh"; export UX_EXPECT_PNG=1536x864
    ux_png_physical_size() { echo 1250x1373; }
    ux_assert_png_size "$2"' _ "$script_dir" "$work/frame.png"
says "1250x1373 but this run's window is 1536x864" "…naming both"
if [[ -e "$work/frame.png" ]]; then printf 'WRONG the wrong-sized frame was left on disk\n'; fail=1; else printf 'ok    …and the wrong-sized frame was deleted\n'; fi
printf 'x' > "$work/frame.png"
expect ok "a frame of the asked-for size passes" bash -c '
    source "$1/lib.sh"; export UX_EXPECT_PNG=1536x864
    ux_png_physical_size() { echo 1536x864; }
    ux_assert_png_size "$2"' _ "$script_dir" "$work/frame.png"

# 5a'. Layer 2 of task 086 (D-83, task 116): the nested compositor's own output must be
#      the requested size in PHYSICAL pixels (host-logical × the host output's scale,
#      within 1 px). Until this section nothing exercised ux_expect_requested_geometry at
#      all: a version that read its expectation from the very output it was checking could
#      never fail and the self-test stayed green. Both of its inputs are replaced
#      (no display here): the host's scale and the nested output's read-back.
#      **Which function therefore stays unexercised here: `ux_measure_nested_output`.** Its field
#      order (logical w h, scale, mode w h) is a copy in the stub, and nothing below would notice
#      the real `jq` changing it. That is tolerable because `ux_png_physical_size` reads the frame
#      back with `file` at capture time (`ux_assert_png_size`), so a wrong producer dies on the
#      first real frame (task 116's review; task 117).
#      UX_HOST_SETTLE_TICKS=2 only shortens the poll (0.5 s instead of 10 s) so that a
#      case that is supposed to die does not wait out the loop; the loop still runs, and
#      the "lands on the third read" row below is what shows it does.
geom() { # geom <host-scale> <nested-physical-w> <nested-physical-h> <req-w> <req-h> -> runs the check, prints the export
    bash -c 'source "$1/lib.sh"; stub_scale=$2 stub_w=$3 stub_h=$4   # not `scale`/`pw`/`ph`: the function under test has locals of those names
             ux_host_scale_for_window() { echo "$stub_scale"; }
             ux_measure_nested_output() { echo "1280 720 $stub_scale $stub_w $stub_h"; }
             UX_HOST_SETTLE_TICKS=2; unset UX_EXPECT_PNG
             ux_expect_requested_geometry 7 /nonexistent.sock "$5" "$6" &&
             echo "UX_EXPECT_PNG=${UX_EXPECT_PNG:-unset}"' _ "$script_dir" "$@"
}
# the control, both directions: an agreeing output passes AND exports; a disagreeing one dies
expect ok "geometry: a nested output of the asked-for size passes (scale 1)" geom 1 1280 720 1280 720
exports() { # exports <WxH> <label> — the whole line, not a substring: UX_EXPECT_PNG=1280x720x would contain it
    if grep -qxF -- "UX_EXPECT_PNG=$1" "$work/out"; then printf 'ok    %s\n' "$2"; else printf 'WRONG %s: no line exactly UX_EXPECT_PNG=%s\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi
}
exports 1280x720 "…and exports the size every frame must be"
expect fail "geometry: a nested output of another size dies (scale 1)" geom 1 1042 1144 1280 720
says "the nested output is 1042x1144 physical but 1280x720 host-logical at host scale 1 should give 1280x720" "…naming the read-back, the request, the scale and the expectation"
# scale: this is the confusion the guard exists for
expect ok "geometry: 1280x720 host-logical at host scale 2 expects 2560x1440, and that passes" geom 2 2560 1440 1280 720
exports 2560x1440 "…exporting the physical size"
expect fail "geometry: …so a nested output that reads back 1280x720 physical at scale 2 DIES" geom 2 1280 720 1280 720
says "the nested output is 1280x720 physical but 1280x720 host-logical at host scale 2 should give 2560x1440" "…saying what it expected instead"
expect ok "geometry: a fractional scale is multiplied (1280x720 at 1.5 is 1920x1080)" geom 1.5 1920 1080 1280 720
expect fail "geometry: …and a nested output that ignored it dies" geom 1.5 1280 720 1280 720
# the tolerance, at its boundary, on each axis and in each direction
expect ok "geometry: one pixel wide is within the tolerance" geom 2 2561 1440 1280 720
exports 2561x1440 "…and the frames must then be what was READ BACK (2561), not what was asked"
expect ok "geometry: one pixel narrow is within the tolerance" geom 2 2559 1440 1280 720
expect ok "geometry: one pixel tall is within the tolerance" geom 2 2560 1441 1280 720
expect ok "geometry: one pixel short is within the tolerance" geom 2 2560 1439 1280 720
expect fail "geometry: two pixels wide dies" geom 2 2562 1440 1280 720
says "the nested output is 2562x1440 physical" "…naming the read-back"
expect fail "geometry: two pixels narrow dies" geom 2 2558 1440 1280 720
expect fail "geometry: two pixels tall dies" geom 2 2560 1442 1280 720
expect fail "geometry: two pixels short dies" geom 2 2560 1438 1280 720
# the other two inputs
expect fail "geometry: an unreadable host scale dies" bash -c 'source "$1/lib.sh"; ux_host_scale_for_window() { return 1; }; ux_expect_requested_geometry 7 /nonexistent.sock 1280 720' _ "$script_dir"
says "could not read the host output's scale for window 7" "…for that reason"
printf 0 > "$work/nested-polls"
expect ok "geometry: a nested output that lands on the third read is waited for" bash -c '
    source "$1/lib.sh"; work=$2
    ux_host_scale_for_window() { echo 2; }
    ux_measure_nested_output() { n=$(<"$work/nested-polls"); printf %s $((n+1)) > "$work/nested-polls"; if (( n >= 2 )); then echo "1280 720 2 2560 1440"; else echo "1280 720 2 1280 720"; fi; }
    UX_HOST_SETTLE_TICKS=10
    ux_expect_requested_geometry 7 /nonexistent.sock 1280 720' _ "$script_dir" "$work"

# 5b'. Hiding is OPT-IN: without UX_HOST_HIDE=1 the helper never moves the window.
hidecalls() { # hidecalls <UX_HOST_HIDE value or "unset"> -> prints how many times hide ran
    bash -c 'source "$1/lib.sh"; v=$2
             ux_host_window_geometry() { echo "floating 1280 720"; }
             n=0; ux_host_hide_window() { n=$((n+1)); }
             niri() { return 0; }
             UX_HOST_SETTLE_TICKS=2
             if [[ $v == unset ]]; then unset UX_HOST_HIDE; else export UX_HOST_HIDE=$v; fi
             ux_host_float_and_resize 7 1280 720 >/dev/null 2>&1
             echo "hide-calls=$n"' _ "$script_dir" "$1"
}
expect ok "hiding is off by default (the rig keeps producing evidence)" bash -c "$(declare -f hidecalls); script_dir='$script_dir'; [[ \$(hidecalls unset) == hide-calls=0 ]]"
expect ok "…and runs once when UX_HOST_HIDE=1" bash -c "$(declare -f hidecalls); script_dir='$script_dir'; [[ \$(hidecalls 1) == hide-calls=1 ]]"

# A move that silently changes the geometry is caught by the size assertion that
# follows it (task 088; mutation H7 survived until this case existed).
expect fail "a move that leaves the window the wrong size is refused" bash -c '
    source "$1/lib.sh"; export UX_HOST_HIDE=1; moved=no
    ux_host_window_geometry() { if [[ $moved == yes ]]; then echo "tiled 1042 1144"; else echo "floating 1280 720"; fi; }
    ux_host_hide_window() { moved=yes; }
    niri() { return 0; }
    UX_HOST_SETTLE_TICKS=2
    ux_host_float_and_resize 7 1280 720' _ "$script_dir"
says "'tiled 1042 1144'" "…naming what it found after the move"

# 5c. Task 088: the container window is moved out of the owner's sight, and the
#     rig refuses rather than disturb the owner. The host's answers are three
#     functions, replaced here; `niri` is a function that records what it was
#     asked to do. Nothing reaches a display.
hide() { # hide <window-ws-line> <last-empty-idx> <focus-before> <focus-after> <idx-after-move> -> runs ux_host_hide_window 7
    local wsline=$1 empty=$2 fbefore=$3 fafter=$4 idxafter=$5
    bash -c 'source "$1/lib.sh"; shift
             wsline=$1 empty=$2 fbefore=$3 fafter=$4 idxafter=$5 calls=$6
             moved=no
             ux_host_window_workspace() { if [[ $moved == yes ]]; then echo "9 $idxafter DP-5"; else echo "$wsline"; fi; }
             ux_host_last_empty_workspace() { echo "$empty"; }
             ux_host_focus_state() { if [[ $moved == yes ]]; then echo "$fafter"; else echo "$fbefore"; fi; }
             niri() { echo "niri $*" >> "$calls"; moved=yes; return 0; }
             UX_HOST_SETTLE_TICKS=2
             ux_host_hide_window 7' _ "$script_dir" "$wsline" "$empty" "$fbefore" "$fafter" "$idxafter" "$work/niri-calls"
}
: > "$work/niri-calls"
expect ok "the window is moved to the trailing empty workspace" hide "5 1 DP-5" 2 "178 5" "178 5" 2
if grep -q -- "move-window-to-workspace --window-id 7 --focus false 2$" "$work/niri-calls"; then
    printf 'ok    …by id, with --focus false, to that workspace index and nothing else\n'
else printf 'WRONG the move was not "--window-id 7 --focus false 2": %s\n' "$(cat "$work/niri-calls")"; fail=1; fi
says "the owner's workspace is unchanged" "…and it logs the read-back"
: > "$work/niri-calls"
expect fail "no empty workspace to use: refuses, and does not move anything" hide "5 1 DP-5" "" "178 5" "178 5" 2
says "no empty workspace on DP-5" "…for that reason"
if [[ -s "$work/niri-calls" ]]; then printf 'WRONG the window was moved anyway: %s\n' "$(cat "$work/niri-calls")"; fail=1; else printf 'ok    …and nothing was moved\n'; fi
expect fail "the only empty workspace is its own: refuses" hide "5 2 DP-5" 2 "178 5" "178 5" 2
says "the only empty workspace" "…for that reason"
expect fail "a move that returns 0 and does nothing is refused" hide "5 1 DP-5" 2 "178 5" "178 5" 1
says "returned 0 and did nothing" "…for that reason"
expect fail "the owner's workspace changing is refused before anything is captured" hide "5 1 DP-5" 2 "178 5" "178 9" 2
says "focused workspace changed" "…for that reason"
expect fail "focus left on the hidden window itself is refused" hide "5 1 DP-5" 2 "7 5" "7 5" 2
says "still on the hidden window" "…for that reason"
# A new window takes focus when it maps; after the move focus goes to another window
# on the SAME workspace. That is correct, and logged rather than refused (found live, task 088).
expect ok "focus handed back to another window on the owner's workspace passes" hide "5 1 DP-5" 2 "7 5" "9 5" 2
says "focused window before '7', after '9'" "…and both are logged"
expect fail "a window on no workspace is refused" bash -c 'source "$1/lib.sh"; ux_host_window_workspace() { return 1; }; ux_host_hide_window 7' _ "$script_dir"
says "it is on no workspace" "…for that reason"

# 6. None of the refusals above got as far as a display tool.
if [[ -e "$work/stub-calls" ]]; then
    printf 'WRONG a display tool was invoked: %s\n' "$(cat "$work/stub-calls")"; fail=1
else
    printf 'ok    no display tool was invoked\n'
fi

# 7. The CPU budget: the rig's build takes CARGO_BUILD_JOBS, with the same
#    default as the release gate. A stub cargo reports what it was given; no
#    build happens.
printf '#!/bin/sh\necho "jobs=$CARGO_BUILD_JOBS args=$*"\n' > "$work/stubs/cargo"
chmod +x "$work/stubs/cargo"
gate_default=$(sed -n 's/^CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-\([0-9]*\)}$/\1/p' "$script_dir/../check-release-gates.sh")
expect ok "the rig's build runs" env -u CARGO_BUILD_JOBS bash -c "source '$script_dir/lib.sh'; ux_build_app '$work'"
says "jobs=${gate_default:-<gate default not found>} args=build -p apimokka --locked" "…capped at the gate's own default"
expect ok "an explicit value is honoured" env CARGO_BUILD_JOBS=3 bash -c "source '$script_dir/lib.sh'; ux_build_app '$work'"
says "jobs=3 " "…as given"

# 8. The walkthrough driver (L2c) sends nothing without a live session, nor
#    when the focus check cannot confirm the window. `xdotool` is stubbed too,
#    and must never be reached.
printf '#!/bin/sh\necho "xdotool $*" >> "%s"\nexit 99\n' "$work/x-calls" > "$work/stubs/xdotool"
chmod +x "$work/stubs/xdotool"
walk="$script_dir/walkthrough.sh"
expect fail "walkthrough refuses input with no session" bash "$walk" key "$work/nowhere" Tab
says "no session at" "…for that reason"
mkdir -p "$work/session"
printf 'X_DISPLAY=:99\nNESTED_SOCK=/nonexistent\nAPP_WIN_ID=1\nAPP_X_WINDOW=1\nAPP_PID=1\nFRAME_W=10\nFRAME_H=10\nEVIDENCE=%s\n' "$work/session" > "$work/session/state.env"
expect fail "walkthrough refuses a key when focus is unconfirmed" bash "$walk" key "$work/session" Tab
says "focus check failed" "…for that reason"
expect fail "…and a click" bash "$walk" click "$work/session" 1 1
says "focus check failed" "…for that reason"
expect fail "…and a click outside the frame" bash "$walk" click "$work/session" 10 1
says "inside the 10x10 frame" "…for that reason"
if [[ -e "$work/x-calls" ]]; then
    printf 'WRONG xdotool was invoked: %s\n' "$(cat "$work/x-calls")"; fail=1
else
    printf 'ok    xdotool was never invoked\n'
fi

# 9. The L2c subject: its startup command is the isolation, so a dropped flag
#    must fail here rather than yield a subject that has read the tree. A stub
#    `claude` records what it was started with; no model is reached.
printf '#!/bin/sh\necho "$*" > "%s"\n' "$work/claude-args" > "$work/stubs/claude"
chmod +x "$work/stubs/claude"
subj="$script_dir/subject.sh"
home=$(mktemp -d /tmp/rig-subject.XXXXXX)
trap 'rm -rf -- "$work" "$home"' EXIT
mkdir -p "$home/frames"
expect ok "subject starts in a frames-only directory" env UX_SUBJECT_HOME="$home" bash "$subj" serve "$work/s1" t1
cp "$work/claude-args" "$work/out"
says "--restricted" "…restricted"
says "--tools Read -n t1" "…with Read as its only tool"
says "--strict-mcp-config" "…with no MCP servers"
if grep -qE -- '--resume|--continue|--add-dir|--dangerously|--allow' "$work/claude-args"; then
    printf 'WRONG a widening or resuming flag was passed: %s\n' "$(cat "$work/claude-args")"; fail=1
else
    printf 'ok    …and no resuming or widening flag\n'
fi
echo notes > "$home/log.md"
expect fail "subject refuses a directory holding anything but frames" env UX_SUBJECT_HOME="$home" bash "$subj" serve "$work/s2" t2
says "holds more than frames" "…for that reason"
rm "$home/log.md"
expect fail "subject refuses to reuse a state directory" env UX_SUBJECT_HOME="$home" bash "$subj" serve "$work/s1" t3
says "a fresh subject gets a fresh directory" "…for that reason"

# 10. The machine guard (task 072). The readings come from seams, so nothing
#     here loads the machine: a file for the load average, one for the GPU, and
#     a stub `fuser` for the render node.
rm -f "$work/stub-calls"   # sections 6 and 8 recorded their own; this section is checked on its own
printf '#!/bin/sh\necho "4242 4343"\n' > "$work/stubs/fuser"
chmod +x "$work/stubs/fuser"
touch "$work/render-node"
loadfile="$work/loadavg"
gpufile="$work/gpu"
echo 40 > "$gpufile"
guard() { # guard <load line text> [record] — runs the guard against injected readings
    printf '%s\n' "$1" > "$loadfile"
    UX_LOADAVG_FILE="$loadfile" UX_GPU_BUSY_FILE="$gpufile" UX_RENDER_NODE="$work/render-node" \
        bash -c "source '$script_dir/lib.sh'; ux_machine_guard ${2:+'$2'}"
}
# Task 092: the guard WARNS, it never refuses - the deadline of ux_await_frame
# is the correctness guard.
expect ok "the guard does not refuse at a load above the line" guard "15.3 14.1 9.0 3/900 123" "$work/rec-warned"
says "load 15.3" "…naming what was measured"
says "warning line 8.0" "…and the line"
says "WARNING" "…as a warning"
says "GPU busy 40%" "…with the GPU reading"
says "render-node holders 2" "…and the render-node holders"
says "Running anyway" "…saying it carries on"
expect ok "…recording the verdict as a warning" grep -q '^MACHINE_VERDICT=warning$' "$work/rec-warned"
expect ok "…with the load" grep -q '^MACHINE_LOAD_1MIN=15.3$' "$work/rec-warned"
expect ok "…the GPU" grep -q '^MACHINE_GPU_BUSY_PERCENT=40$' "$work/rec-warned"
expect ok "…and the holders" grep -q '^MACHINE_RENDER_HOLDERS=2$' "$work/rec-warned"
expect ok "a load of exactly the line is ok" guard "8.00 7.0 5.0 1/900 1" "$work/rec-line"
expect ok "…and is recorded ok" grep -q '^MACHINE_VERDICT=ok$' "$work/rec-line"
expect ok "a load just above the line passes with a warning" guard "8.01 7.0 5.0 1/900 1" "$work/rec-above"
expect ok "…recorded as a warning" grep -q '^MACHINE_VERDICT=warning$' "$work/rec-above"
expect ok "a quiet machine passes" guard "2.87 3.0 3.0 1/900 1" "$work/rec-quiet"
expect ok "an absent GPU reading is unknown, not zero" env UX_GPU_BUSY_FILE=/nonexistent UX_LOADAVG_FILE="$loadfile" UX_RENDER_NODE=/nonexistent bash -c "source '$script_dir/lib.sh'; ux_machine_guard '$work/rec-unknown'"
expect ok "…recorded as unknown" grep -q '^MACHINE_GPU_BUSY_PERCENT=unknown$' "$work/rec-unknown"
expect ok "…and so are the holders" grep -q '^MACHINE_RENDER_HOLDERS=unknown$' "$work/rec-unknown"
expect ok "an unreadable load average warns, it is not assumed idle and not a refusal" env UX_LOADAVG_FILE=/nonexistent bash -c "source '$script_dir/lib.sh'; ux_machine_guard '$work/rec-noload'"
says "could not be read" "…for that reason"
expect ok "…recorded as a warning" grep -q '^MACHINE_VERDICT=warning$' "$work/rec-noload"
expect ok "the guard has no ux_die in it" bash -c '! sed -n "/^ux_machine_guard()/,/^}/p" "$1" | grep -q ux_die' _ "$script_dir/lib.sh"

# Task 092: a run that wrote no frame is not a repeat of its capture set.
mkdir -p "$work/emptyrun" "$work/fullrun"
touch "$work/fullrun/set-00-launch.png"
printf 'k1\nk1\n' > "$work/ledger-forget"
expect ok "an empty run is forgotten" lib ux_forget_empty_capture_set "$work/ledger-forget" k1 "$work/emptyrun" set
says "not counted" "…and it says so"
expect ok "…one line of the key is gone" bash -c '[[ $(grep -c "^k1$" "$1") == 1 ]]' _ "$work/ledger-forget"
expect ok "a run that wrote a frame stays counted" lib ux_forget_empty_capture_set "$work/ledger-forget" k1 "$work/fullrun" set
expect ok "…the ledger is unchanged" bash -c '[[ $(grep -c "^k1$" "$1") == 1 ]]' _ "$work/ledger-forget"

# The manifest carries the three numbers, pass or fail.
mkpng_rec="$work/rec-quiet"
expect ok "the manifest lists the machine readings" bash -c "python3 - '$work/f.png' <<'PY'
import sys, zlib, struct
w = h = 8
rows = b''.join(b'\x00' + bytes([244, 244, 250]) * w for _ in range(h))
def chunk(k, d): return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
open(sys.argv[1], 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b''))
PY
bash '$script_dir/manifest.sh' --theme light --renderer wgpu --machine '$work/rec-quiet' --out '$work/man.md' '$work/f.png'"
expect ok "…the load" grep -q 'MACHINE_LOAD_1MIN` = 2.87' "$work/man.md"
expect ok "…the GPU" grep -q 'MACHINE_GPU_BUSY_PERCENT` = 40' "$work/man.md"
expect ok "…the holders" grep -q 'MACHINE_RENDER_HOLDERS` = 2' "$work/man.md"

# 7. Task 090: the rig waits for a state, never for a duration. All of it runs
#    on a stubbed `ux_capture` that plays back a script of frame hashes.
await() { # await <want> <prev-hash> -> runs ux_await_frame against the stub
    bash -c '
        source "$1/lib.sh"; wk=$2
        ux_capture() { # <sock> <win> <target>
            local i; i=$(cat "$wk/frame-index"); echo $((i + 1)) > "$wk/frame-index"
            local n; n=$(wc -l < "$wk/frames"); if [[ -n ${CYCLE:-} ]]; then i=$((i % n)); elif (( i >= n )); then i=$((n - 1)); fi
            mkdir -p "$(dirname "$3")"
            local h; h=$(sed -n "$((i + 1))p" "$wk/frames"); printf "%s" "$h" > "$3"; echo "$h"
        }
        # the stub frame is its own hash; two frames are "alike" when equal, or (ALIKE=1) when they start with the same letter
        _ux_alike() { if [[ -n ${ALIKE:-} ]]; then [[ "$(head -c1 "$1")" == "$(head -c1 "$2")" ]]; else [[ "$(cat "$1")" == "$(cat "$2")" ]]; fi; }
        UX_SETTLED_FRAME="$wk/settled-frame"; rm -f "$UX_SETTLED_FRAME"; [[ -n ${PREV_FRAME:-} ]] && printf "%s" "$PREV_FRAME" > "$UX_SETTLED_FRAME"
        prev=$4
        UX_SETTLE_POLLS=3 ux_await_frame sock 1 "$wk/ckpt.png" prev "the thing the key does" "$3"
        echo "settled-on=$prev ckpt=$([[ -e "$wk/ckpt.png" ]] && echo kept || echo removed)"
    ' _ "$script_dir" "$work" "$1" "$2"
}
frames() { # frames <hash>... — the script ux_capture plays back, one per poll, then repeats the last
    printf '%s\n' "$@" > "$work/frames"; echo 0 > "$work/frame-index"
}
frames A A B B B
expect ok "a frame that leaves the previous one and holds still is taken" await change A
says "settled-on=B ckpt=kept" "…and is what the wait settles on (checkpoint kept)"
frames B B B
expect ok "quiet mode needs only stillness" await quiet A
says "settled-on=B" "…whatever it was"
expect ok "a caret blinking between two phases of one screen is taken as still" env ALIKE=1 bash -c "$(declare -f await frames); work='$work'; script_dir='$script_dir'; frames B1 B2 B1 B2 B1 B2; await change A"
says "settled-on=B" "…whichever phase it ends on"
expect ok "after a blink, the other phase is not a change and a new screen is" env ALIKE=1 PREV_FRAME=B1 bash -c "$(declare -f await frames); work='$work'; script_dir='$script_dir'; frames B2 B1 B2 D D D; await change B1"
says "settled-on=D" "…the old screen's phases are skipped, the new screen is settled on"
expect fail "a frame that never leaves the previous one dies at the deadline" env UX_WAIT_DEADLINE=1 bash -c "$(declare -f await frames); work='$work'; script_dir='$script_dir'; frames A; await change A"
says "waiting for: the thing the key does" "…naming the state it waited for"
says "never left" "…and what it saw instead (the old frame)"
says "Captured nothing" "…and that nothing was captured"
says "does not tell the two apart and does not replay" "…and that it did not replay"
expect ok "…the checkpoint is gone" test ! -e "$work/ckpt.png"
expect fail "a frame that keeps changing never counts as held still" env CYCLE=1 UX_WAIT_DEADLINE=1 bash -c "$(declare -f await frames); work='$work'; script_dir='$script_dir'; frames B C D; await change A"
says "never held still" "…and says the frame changed but did not settle"
expect fail "a change that goes back to the previous frame is not a new state" env UX_WAIT_DEADLINE=1 bash -c "$(declare -f await frames); work='$work'; script_dir='$script_dir'; frames B A; await change A"
says "never left" "…it did not settle on the old frame"
expect fail "the deliverable capture must reproduce the settled frame" bash -c '
    source "$1/lib.sh"; ux_capture() { echo png > "$3"; echo OTHER; }
    prev=SETTLED; ux_evidence_capture sock 1 "$2/evidence.png" prev' _ "$script_dir" "$work"
says "window moved after it held still" "…naming why"
expect ok "…and the file was deleted" test ! -e "$work/evidence.png"
expect ok "the deliverable capture of the settled frame passes" bash -c '
    source "$1/lib.sh"; ux_capture() { echo png > "$3"; echo SETTLED; }
    prev=SETTLED; ux_evidence_capture sock 1 "$2/evidence.png" prev; [[ -e "$2/evidence.png" ]]' _ "$script_dir" "$work"
# The caret tolerance, on real PNGs (skipped, and said so, without Pillow).
if python3 -c 'import PIL' 2>/dev/null; then
    python3 -I - "$work" <<'PY'
import sys, zlib, struct
w, h = 200, 120
def png(path, boxes):
    rows = []
    for y in range(h):
        row = bytearray([244, 244, 250] * w)
        for (x0, y0, x1, y1) in boxes:
            if y0 <= y < y1:
                for x in range(x0, x1):
                    row[x*3:x*3+3] = bytes([20, 20, 20])
        rows.append(b'\x00' + bytes(row))
    def chunk(k, d): return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(b''.join(rows))) + chunk(b'IEND', b''))
d = sys.argv[1]
png(d + '/p-plain.png', [])
png(d + '/p-caret.png', [(80, 40, 81, 61)])
png(d + '/p-ring.png', [(60, 30, 140, 70)])
png(d + '/p-stem.png', [(80, 40, 82, 54)])
png(d + '/p-caret2.png', [(80, 40, 82, 61)])
# task 123: the same shapes at the 200% combination (nested scale 2.4: 2 x 42 and 4 x 42 carets, a 4 x 28 stem)
png(d + '/p-caret24a.png', [(80, 40, 82, 82)])
png(d + '/p-caret24b.png', [(80, 40, 84, 82)])
png(d + '/p-stem24.png', [(80, 40, 84, 68)])
png(d + '/p-caret-wide.png', [(80, 40, 84, 61)])
PY
    expect ok "a caret-sized difference is alike (scale 1.2)" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-caret.png" 1.2) == "alike 1 21" ]]' _ "$script_dir" "$work"
    expect ok "…a focus-ring-sized one is not" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-ring.png" 1.2) == different* ]]' _ "$script_dir" "$work"
    expect ok "…a caret on a fractional x (2 wide) is alike" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-caret2.png" 1.2) == "alike 2 21" ]]' _ "$script_dir" "$work"
    expect ok "…the 2 x 14 stem of a typed l is not a caret" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-stem.png" 1.2) == "different 2 14" ]]' _ "$script_dir" "$work"
    expect ok "…and identical frames are the same" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-plain.png" 1.2) == same ]]' _ "$script_dir" "$work"
    # Task 123 (D-110): the same tolerance at the nested scale of the 200% combination. Rows below say which
    # mistake each one catches.
    d24() { bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/$3" "$4") == "$5" ]]' _ "$script_dir" "$work" "$@"; }
    expect ok "scale 2.4: a 2 x 42 difference is a caret (alike 2 42)" d24 p-caret24a.png 2.4 "alike 2 42"
    expect ok "scale 2.4: a 4 x 42 difference is a caret (alike 4 42)  [fails if the width is not scaled]" d24 p-caret24b.png 2.4 "alike 4 42"
    expect ok "scale 2.4: a 4 x 28 stem of a typed l is NOT a caret  [fails if only the width is scaled]" d24 p-stem24.png 2.4 "different 4 28"
    expect ok "…and the same 4 x 42 at scale 1.2 is not a caret (the bound moved with the scale, both ways)" d24 p-caret24b.png 1.2 "different 4 42"
    expect ok "…and the 1.2-sized 2 x 21 caret at 2.4 is not (the height floor moved too)" bash -c '[[ $(python3 -I "$1/frame-probe.py" diff "$2/p-plain.png" "$2/p-caret2.png" 2.4) == "different 2 21" ]]' _ "$script_dir" "$work"
    expect ok "…a 4 x 21 difference at 1.2 is not a caret either (width bound at 1.2 is still 2)" d24 p-caret-wide.png 1.2 "different 4 21"
    expect ok "a fractional scale works exactly (1.5: bounds 2.5 / 20 / 60; a 2 x 21 caret is alike)" d24 p-caret2.png 1.5 "alike 2 21"
    # No scale, or a bad one: the probe refuses, even for identical frames, and says what it wanted.
    expect fail "the probe with NO scale refuses" python3 -I "$script_dir/frame-probe.py" diff "$work/p-plain.png" "$work/p-caret.png"
    says "needs the nested output's scale" "…saying what it needed"
    expect fail "…and identical frames do not excuse it" python3 -I "$script_dir/frame-probe.py" diff "$work/p-plain.png" "$work/p-plain.png"
    for bad in 0 -1 abc "" nan inf 1.2x; do
        expect fail "the probe with scale '$bad' refuses" python3 -I "$script_dir/frame-probe.py" diff "$work/p-plain.png" "$work/p-caret.png" "$bad"
    done
    # The rig's side, through the REAL _ux_alike and the REAL ux_expect_requested_geometry with the two outputs
    # stubbed to DIFFER: host 1.2, nested 2.4 (task 122's 200% combination: 2080x1400 host-logical is 2496x1680
    # nested-physical). Nothing here can pass if the scale is read from the host's output.
    nested() { # nested <plain-frame-vs> <frame> -> "rc=<_ux_alike's exit code>" after the geometry check has run
        bash -c 'source "$1/lib.sh"; w=$2; stub_host=$3; stub_nested=$4
                 ux_host_scale_for_window() { echo "$stub_host"; }
                 ux_measure_nested_output() { echo "1040 700 $stub_nested 2496 1680"; }
                 unset UX_NESTED_SCALE; UX_HOST_SETTLE_TICKS=2
                 ux_expect_requested_geometry 7 /nonexistent.sock 2080 1400 >/dev/null 2>&1 || { echo "geometry-died"; exit 0; }
                 _ux_alike "$w/p-plain.png" "$w/$5"; echo "rc=$? scale=$UX_NESTED_SCALE"' _ "$script_dir" "$work" "$@"
    }
    expect ok "host 1.2, nested 2.4: the geometry check exports the NESTED scale (2.4), not the host's" bash -c "$(declare -f nested); script_dir='$script_dir'; work='$work'; [[ \$(nested 1.2 2.4 p-caret24b.png) == 'rc=0 scale=2.4' ]]"
    expect ok "…so a 4 x 42 caret is alike there  [fails if the scale was read from the host]" bash -c "$(declare -f nested); script_dir='$script_dir'; work='$work'; [[ \$(nested 1.2 2.4 p-caret24b.png) == rc=0* ]]"
    expect ok "…and the 4 x 28 stem of a typed l is not  [fails if only the width was scaled]" bash -c "$(declare -f nested); script_dir='$script_dir'; work='$work'; [[ \$(nested 1.2 2.4 p-stem24.png) == rc=1* ]]"
    expect ok "control: host 1.2 and nested 1.2 (every other configuration) still call the 4 x 42 difference not a caret" bash -c "$(declare -f nested); script_dir='$script_dir'; work='$work'; [[ \$(nested 1.2 1.2 p-caret24b.png) == 'rc=1 scale=1.2' ]]"
    # The nested scale unreadable: the geometry check dies, naming it, before anything is captured.
    for bad in null 0 2.4x; do
        expect fail "an unreadable nested scale ('$bad') dies in the geometry check" bash -c 'source "$1/lib.sh"; stub_nested=$2
            ux_host_scale_for_window() { echo 1.2; }
            ux_measure_nested_output() { echo "1040 700 $stub_nested 2496 1680"; }
            UX_HOST_SETTLE_TICKS=2; unset UX_NESTED_SCALE
            ux_expect_requested_geometry 7 /nonexistent.sock 2080 1400' _ "$script_dir" "$bad"
        says "could not read the nested output's scale" "…naming what it could not read"
    done
else
    printf 'skip  the caret tolerance on real PNGs (Pillow is not installed)\n'
fi
# A locked session is refused by name, before anything is launched.
printf '#!/bin/sh\necho "$LOCKED_STUB"\n' > "$work/stubs/loginctl"; chmod +x "$work/stubs/loginctl"
expect fail "a locked session is refused" env LOCKED_STUB=yes bash -c 'source "$1/lib.sh"; ux_assert_session_unlocked' _ "$script_dir"
says "session is locked" "…saying so, not 'the actions returned 0'"
expect ok "an unlocked session passes" env LOCKED_STUB=no bash -c 'source "$1/lib.sh"; ux_assert_session_unlocked' _ "$script_dir"
expect ok "an unreadable hint is unknown, not locked" env LOCKED_STUB= bash -c 'source "$1/lib.sh"; ux_assert_session_unlocked' _ "$script_dir"
rm -f "$work/stubs/loginctl"
# A die inside a command substitution used to end only the substitution.
expect fail "a die inside \$(...) ends the whole run, not just the substitution" bash -c '
    source "$1/lib.sh"; f() { ux_die "boom"; }; h=$(f); echo CONTINUED-AFTER-DIE'  _ "$script_dir"
expect ok "…and the run did not continue" bash -c '! grep -q CONTINUED-AFTER-DIE "$1"' _ "$work/out"
# Typing is one character at a time, each waited for.
expect ok "text is typed one character per wait" bash -c '
    source "$1/lib.sh"; source "$1/app-nav.sh"
    log=$2/typed; : > "$log"
    ux_wtype_text() { echo "type:$2" >> "$log"; }
    ux_await_frame() { echo "wait:$5" >> "$log"; }
    prev=x; ux_app_type_text d s 1 "$2/dir" prev "設定へ" lbl
    [[ $(grep -c "^type:" "$log") == 3 ]] && [[ $(grep -c "^wait:" "$log") == 3 ]] &&
    [[ $(sed -n 1p "$log") == "type:設" && $(sed -n 2p "$log") == wait:* && $(sed -n 3p "$log") == "type:定" ]]' _ "$script_dir" "$work"
expect ok "a space rides with the next visible character" bash -c '
    source "$1/lib.sh"; source "$1/app-nav.sh"
    log=$2/typed2; : > "$log"
    ux_wtype_text() { echo "type:$2" >> "$log"; }
    ux_await_frame() { echo "wait" >> "$log"; }
    prev=x; ux_app_type_text d s 1 "$2/dir" prev "a b" lbl
    [[ $(printf "%s\n" "$(cat "$log")") == $(printf "type:a\nwait\ntype: b\nwait") ]]' _ "$script_dir" "$work"
expect fail "typing text that ends in a space dies (nothing to wait for)" bash -c '
    source "$1/lib.sh"; source "$1/app-nav.sh"; prev=x; ux_app_type_text d s 1 d prev "ab " l' _ "$script_dir"
expect ok "a key is sent first and its state waited for after" bash -c '
    source "$1/lib.sh"; source "$1/app-nav.sh"
    log=$2/step; : > "$log"
    ux_wtype_key() { echo "key:$2" >> "$log"; }
    ux_await_frame() { echo "wait:$5" >> "$log"; }
    prev=x; ux_app_step d s 1 ckpt prev key Return "the dashboard"
    [[ $(cat "$log") == $(printf "key:Return\nwait:the dashboard") ]]' _ "$script_dir" "$work"
# Task 110: a typing death says WHERE the character was lost, when there is a wire
# log to say it from, and says nothing it cannot see otherwise (D-99).
printf '[10:00:00.000000] wl_keyboard#19.repeat_info(0, 600)\n[10:00:01.000000] wl_keyboard#19.key(7, 1000, 30, 1)\n' > "$work/tw-before.log"
tw_size=$(stat -c %s "$work/tw-before.log")
typing_death() { # typing_death <log-or-empty> <append-after-start-or-empty> [never-left|no-hash|changing]
    # The REAL ux_await_frame, on a stubbed ux_capture, so the death is the one the real
    # call site emits (task 111): never-left = the frame stays the one it was; no-hash =
    # the screenshot pipeline failed; changing = a frame that never holds still.
    UX_WAIT_DEADLINE=1 bash -c '
        source "$1/lib.sh"; source "$1/app-nav.sh"
        log=$2; extra=$3; mode=${4:-never-left}; wk=$5; rm -f "$wk/capture-count"
        if [[ -n "$log" ]]; then export UX_APP_WAYLAND_DEBUG=1 UX_APP_STDERR=$log; fi
        UX_SETTLED_FRAME=$5/settled-frame; rm -f "$UX_SETTLED_FRAME"
        _ux_alike() { [[ "$(cat "$1")" == "$(cat "$2")" ]]; }   # the stub frame is its own hash
        ux_capture() { # <sock> <win> <target>
            local c; c=$(cat "$wk/capture-count" 2>/dev/null || echo 0); echo $((c + 1)) > "$wk/capture-count"   # a file: this runs in a $(...)
            mkdir -p "$(dirname "$3")"
            local h=A
            case "$mode" in no-hash) h= ;; changing) h=F$c ;; esac
            printf "%s" "$h" > "$3"; printf "%s\n" "$h"
        }
        ux_wtype_text() { [[ -z "$extra" ]] || printf "%s\n" "$extra" >> "$log"; }
        prev=A; ux_app_type_text d s 1 "$5/dir" prev "あ" lbl
        echo CONTINUED-AFTER-DEATH' _ "$script_dir" "$1" "$2" "${3:-never-left}" "$work"
}
cp "$work/tw-before.log" "$work/tw-none.log"
expect fail "a typing death with a wire log and NO press since the character: dies" typing_death "$work/tw-none.log" ""
says "never received it" "…and says the application never received the character (upstream: wtype or the compositor)"
says "upstream of it" "…naming where to look"
cp "$work/tw-before.log" "$work/tw-press.log"
expect fail "a typing death with a wire log and a press since the character: dies" typing_death "$work/tw-press.log" '[10:00:02.000000] wl_keyboard#19.key(8, 2000, 31, 1)'
says "received it and did not show it" "…and says the application received it and did not show it"
says "the palette" "…naming where to look"
expect fail "a typing death with NO wire log: dies" typing_death "" ""
says "is not known" "…and says only that it does not know"
says "kept no wire log" "…because there is no wire log (not because one could not be read)"
# Task 111: the conclusion belongs to ONE death. At any other death in the armed region
# the count is printed and the conclusion is not (and with no log, nothing is).
expect fail "a screenshot that returns no hash, with a log and no press: dies" typing_death "$work/tw-none.log" "" no-hash
says "the capture returned no hash" "…naming its own death"
says "holds 0 key press" "…and prints what was counted"
if grep -qF -e "never received" -e "did not show" -e "upstream" -e "palette" "$work/out"; then printf 'WRONG a screenshot failure must not carry the conclusion about the key\n'; fail=1; else printf 'ok    …but not the conclusion (no "never received", no "upstream")\n'; fi
expect fail "a frame that never holds still, with a log and a press: dies" typing_death "$work/tw-press.log" '[10:00:02.000000] wl_keyboard#19.key(8, 2000, 31, 1)' changing
says "never held still" "…naming its own death"
says "holds 1 key press" "…and prints what was counted"
if grep -qF -e "never received" -e "did not show" -e "upstream" -e "palette" "$work/out"; then printf 'WRONG the frame DID change: "did not show it" would contradict the death\n'; fail=1; else printf 'ok    …and does not say "did not show it" under a death that means the frame changed\n'; fi
expect fail "a screenshot failure with NO wire log: dies" typing_death "" "" no-hash
if grep -qF -e "is not known" -e "wire log" "$work/out"; then printf 'WRONG nothing was counted, so a death that is not the key'"'"'s must say nothing about the log\n'; fail=1; else printf 'ok    …and says nothing about a log it does not have\n'; fi
expect fail "the real dropped-character death still carries its conclusion (the call site, not a stub)" typing_death "$work/tw-none.log" "" never-left
says "the frame never left" "…and it is the real wording of ux_await_frame"
says "never received it" "…with the conclusion"
expect fail "a UX_DIE_EXPLAIN naming something that is not a function: still one death, the run ends" bash -c '
    source "$1/lib.sh"; UX_DIE_EXPLAIN=no_such_function ux_die "boom"; echo CONTINUED' _ "$script_dir"
says "not a function" "…and the typo is said, not skipped silently"
if grep -qF CONTINUED "$work/out"; then printf 'WRONG a missing explanation must not let the run continue\n'; fail=1; else printf 'ok    …and does not let the run continue\n'; fi
expect ok "walkthrough.sh does not read TIMING_BEGIN unguarded (an older session)" bash -c '
    ! grep -n "ux_timing_write \"\$TIMING_BEGIN\"" "$1/walkthrough.sh" | grep -v "TIMING_BEGIN:-" >/dev/null || grep -q "TIMING_BEGIN:-" "$1/walkthrough.sh"' _ "$script_dir"

if grep -qF -e "never received" -e "did not show" "$work/out"; then printf 'WRONG no log: it must not guess either way\n'; fail=1; else printf 'ok    …and does not guess either way\n'; fi
if grep -qF CONTINUED-AFTER-DEATH "$work/out"; then printf 'WRONG a death with an explanation must still end the run\n'; fail=1; else printf 'ok    …the explanation does not let the run continue\n'; fi
expect ok "an old press BEFORE the character does not count (the window starts at the send)" bash -c '
    [[ $(python3 "$1/key-stress.py" typed "$2" "$3" "$3") == "presses 0" ]]' _ "$script_dir" "$work/tw-before.log" "$tw_size"
expect ok "…and the whole log holds its one press" bash -c '
    [[ $(python3 "$1/key-stress.py" typed "$2" 0 "$3") == "presses 1" ]]' _ "$script_dir" "$work/tw-before.log" "$tw_size"
expect ok "a log that exists but whose flag is off is not used as a wire log" env UX_APP_STDERR="$work/tw-none.log" bash -c '
    source "$1/lib.sh"; unset UX_APP_WAYLAND_DEBUG; [[ -z $(ux_app_wire_log) ]]' _ "$script_dir"
expect ok "a log that is on and readable is the wire log" env UX_APP_WAYLAND_DEBUG=1 UX_APP_STDERR="$work/tw-none.log" bash -c '
    source "$1/lib.sh"; [[ $(ux_app_wire_log) == "$UX_APP_STDERR" ]]' _ "$script_dir"
expect ok "the explanation is cleared after a typing that succeeds (a later death carries none)" bash -c '
    source "$1/lib.sh"; source "$1/app-nav.sh"
    ux_wtype_text() { :; }; ux_await_frame() { :; }
    prev=x; ux_app_type_text d s 1 d prev "あ" lbl
    [[ -z "${UX_DIE_EXPLAIN:-}" ]]' _ "$script_dir"
# Task 110: the timing record is a record. It has the shape the manifest copies in,
# says the wire log's state, and cannot be written from a begin line that is not one.
expect ok "ux_timing_begin is an ISO time, an epoch in ms and the wire-log value" env UX_APP_WAYLAND_DEBUG=1 bash -c '
    source "$1/lib.sh"; [[ $(ux_timing_begin) =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z\ [0-9]{13}\ 1$ ]]' _ "$script_dir"
expect ok "ux_timing_write: started, ended and elapsed, and the log on" bash -c '
    source "$1/lib.sh"; out=$(ux_timing_write "2026-01-01T00:00:00Z $(( $(date -u +%s%3N) - 12345 )) 1")
    [[ $(sed -n 1p <<<"$out") =~ ^timing:\ started\ 2026-01-01T00:00:00Z,\ ended\ [0-9T:Z-]+,\ elapsed\ 1[2-9]\.[0-9]{3}\ s$ ]] &&
    [[ $(sed -n 2p <<<"$out") == "application wire log: on (UX_APP_WAYLAND_DEBUG=1)" ]]' _ "$script_dir"
expect ok "…and the log off says the value, unset included" bash -c '
    source "$1/lib.sh"; unset UX_APP_WAYLAND_DEBUG; b=$(ux_timing_begin)
    [[ $(ux_timing_write "$b" | sed -n 2p) == "application wire log: off (UX_APP_WAYLAND_DEBUG=unset)" ]]' _ "$script_dir"
expect fail "ux_timing_write refuses a begin line that is not one" bash -c 'source "$1/lib.sh"; ux_timing_write "not a begin line"' _ "$script_dir"
says "no valid begin line" "…saying so"
expect ok "both writers take the begin before launching and pass --timing to the manifest" bash -c '
    cd "$1"; for f in run-configuration.sh walkthrough.sh; do
        b=$(grep -n "ux_timing_begin" "$f" | head -1 | cut -d: -f1); l=$(grep -n "ux_launch_app" "$f" | grep -v "^[0-9]*:#" | head -1 | cut -d: -f1)
        [[ -n "$b" && -n "$l" && $b -lt $l ]] && grep -q -e "--timing" "$f" || exit 1
    done' _ "$script_dir"
# The drive path contains no fixed pause and no replay.
for f in app-nav.sh run-configuration.sh discover-tab-order.sh probe.sh; do
    expect ok "$f has no sleep, ux_pause or ux_capture_step" bash -c '! grep -nE "^[^#]*\b(sleep|ux_pause|ux_capture_step)\b" "$1"' _ "$script_dir/$f"
done

# Task 099: the pointer shield must not let a run that has no shield look like a
# run that has one. A shield that never mapped, or died, or said it cannot, is a
# run with an uncontrolled pointer.
printf '#!/bin/sh\necho "READY 1x1" > "$1"\nsleep 5\n' > "$work/shield-ok"
printf '#!/bin/sh\nexit 1\n' > "$work/shield-dies"
printf '#!/bin/sh\necho "error: compositor lacks wlr-layer-shell" > "$1"\nsleep 5\n' > "$work/shield-errors"
printf '#!/bin/sh\n: > "$1"\nsleep 5\n' > "$work/shield-silent"
chmod +x "$work"/shield-*
shield_run() { # shield_run <fake-binary-name>
    bash -c 'source "$1/lib.sh"; export UX_SHIELD_SETTLE_TICKS=3; fake="$2/$3"
        ux_build_pointer_shield() { printf "%s\n" "$fake"; }
        out=$(ux_start_pointer_shield wayland-9 "$2") || exit 1
        read -r pid _ <<<"$out"; kill "$pid" 2>/dev/null; echo "$out"' _ "$script_dir" "$work" "$1"
}
expect ok "a shield that maps is accepted" shield_run shield-ok
expect fail "a shield that exits before it maps is refused" shield_run shield-dies
says "exited before it mapped" "…for that reason"
expect fail "a shield that reports an error is refused" shield_run shield-errors
says "the pointer shield failed" "…for that reason"
expect fail "a shield that never maps is refused" shield_run shield-silent
says "did not map within" "…for that reason"
expect ok "the proof script never floats the host window" grep -q '^export UX_HOST_WINDOW=tiled' "$script_dir/pointer-shield-proof.sh"
# Task 100: the shield is the DEFAULT, and the escape is pinned in both directions
# (the guard's job is unchanged: the setting must be what we think it is).
shield_wanted() { env "$@" bash -c 'source "$1/lib.sh"; ux_pointer_shield_wanted' _ "$script_dir"; }
expect ok "the shield is the default (UX_POINTER_SHIELD unset)" shield_wanted -u UX_POINTER_SHIELD
expect ok "UX_POINTER_SHIELD=1 starts it" shield_wanted UX_POINTER_SHIELD=1
expect fail "UX_POINTER_SHIELD=0 turns it off" shield_wanted UX_POINTER_SHIELD=0
expect fail "an unknown UX_POINTER_SHIELD value is refused, not guessed" shield_wanted UX_POINTER_SHIELD=maybe
says "must be 1 (the default) or 0" "…naming the two values"
expect ok "run-configuration.sh asks ux_pointer_shield_wanted (not a bare variable test)" grep -q 'if ux_pointer_shield_wanted' "$script_dir/run-configuration.sh"
# A refusal names how to stand it down, and says what that costs.
#
# The fake must say every OTHER tool is present, not only that this one is
# absent: `ux_build_pointer_shield` checks wayland-scanner, gcc and pkg-config
# in that order and dies on the first missing one, so a fake that only hides
# gcc names gcc here (where all three are installed) and names wayland-scanner
# on a CI runner (where none of them is). That made the case pass for the wrong
# reason on this machine and fail on CI; the `says` check is what caught it.
no_tool() { # no_tool <tool-to-hide>
    bash -c 'source "$1/lib.sh"
        command() {
            if [[ "$1" == -v ]]; then [[ "$2" == "$MISSING_TOOL" ]] && return 1; return 0; fi
            builtin command "$@"
        }
        ux_build_pointer_shield "$2"' _ "$script_dir" "$work"
}
for _tool in wayland-scanner gcc pkg-config; do
    MISSING_TOOL=$_tool
    export MISSING_TOOL
    expect fail "a missing $_tool kills the run" no_tool
    says "needs $_tool to build" "…naming the tool that is missing, on any host"
    says "UX_POINTER_SHIELD=0" "…and the escape"
    says "not evidence-grade" "…and what the escape costs"
done
unset MISSING_TOOL
expect fail "a shield that never maps still kills the run" shield_run shield-silent
says "UX_POINTER_SHIELD=0" "…and names the escape too"
# What the manifest is told about the pointer.
printf 'READY 1280x720\npointer-enter 521 572\nsummary enters=1 leaves=0 motions=0 buttons=0 axes=0\n' > "$work/ptr-enter"
printf 'READY 1280x720\nsummary enters=0 leaves=0 motions=0 buttons=0 axes=0\n' > "$work/ptr-none"
prov() { bash -c 'source "$1/lib.sh"; ux_pointer_provenance "${@:2}"' _ "$script_dir" "$@"; }
expect ok "provenance with the shield off says uncontrolled" prov
says "pointer: uncontrolled (UX_POINTER_SHIELD=0)" "…exactly"
expect ok "provenance carries the shield's own enter and summary" prov "$work/ptr-enter"
says "pointer: controlled" "…controlled"
says "pointer-enter 521 572" "…the enter"
says "summary enters=1" "…the summary"
expect ok "a shield that saw no enter says so as a fact" prov "$work/ptr-none"
says "no pointer-enter: the host pointer was not over the window" "…not as a failure"
cp "$work/out" "$work/ptr-none-out" # `expect` truncates $work/out before it runs anything
expect fail "…and it does not read like a failure (no fail/error/warn in it)" grep -qiE "fail|error|warn" "$work/ptr-none-out"
printf 'READY 1280x720\n' > "$work/ptr-nosummary"
expect ok "a shield that wrote no summary says that" prov "$work/ptr-nosummary"
says "summary: not written" "…rather than leaving it out"

# Task 117 (D-86): ux_await_effect — the walkthrough's replacement for a pause after an action.
# It waits for the frame to LEAVE the previous step's, and says so (exit 0) or says that nothing
# did within the window (exit 3, not a failure). ux_capture plays back a script of frames, one
# per poll; a frame "is" its own hash; two frames are alike when equal.
effect() { # effect <previous-frame-content or NONE> <window> -> prints "rc=<n> hash=<h> polls=<k>" (timeout 20: a window that bounds nothing must fail the row, not hang the gate)
    timeout 20 bash -c '
        source "$1/lib.sh"; wk=$2; prev=$3; window=$4
        ux_capture() { local i; i=$(cat "$wk/frame-index"); echo $((i + 1)) > "$wk/frame-index"
            local n; n=$(wc -l < "$wk/frames"); (( i >= n )) && i=$((n - 1))
            local h; h=$(sed -n "$((i + 1))p" "$wk/frames"); mkdir -p "$(dirname "$3")"; printf "%s" "$h" > "$3"; echo "$h"; }
        _ux_alike() { [[ "$(cat "$1")" == "$(cat "$2")" ]]; }
        if [[ $prev == NONE ]]; then rm -f "$wk/prev-frame"; else printf "%s" "$prev" > "$wk/prev-frame"; fi
        out=$(ux_await_effect sock 1 "$wk/target.png" "$wk/prev-frame" "$window"); rc=$?
        echo "rc=$rc hash=$out polls=$(cat "$wk/frame-index")"' _ "$script_dir" "$work" "$1" "$2"
}
frames A A B B
expect ok "an action whose frame leaves the previous one is taken as soon as it does (third poll)" effect A 5
says "rc=0 hash=B polls=3" "…exit 0, the new frame's hash, and it stopped polling there"
frames B B B
expect ok "an action whose frame never leaves the previous one ends at the window, not at the deadline" effect B 0.3
says "rc=3 hash=B" "…exit 3 (nothing seen), and the hash of what it did see"
frames A
expect ok "the first poll already differs: one poll, no waiting" effect B 5
says "rc=0 hash=A polls=1" "…taken at once"
frames A A
expect ok "with no previous frame there is nothing to compare with: UNKNOWN (exit 5), never 'seen'" effect NONE 5
says "rc=5 hash=A polls=1" "…the first capture is taken and the caller is told it could not look"
frames A A A A A A A A A A A A A A A A A A A A
expect ok "the window is a real bound: a frame that never leaves does not poll forever" effect A 0.5
says "rc=3" "…and ends with exit 3"
expect fail "…a capture failure is not 'no effect'" bash -c 'source "$1/lib.sh"; ux_capture() { exit 1; }; ux_await_effect sock 1 "$2/t.png" "$2/p.png" 1; [[ $? == 3 ]]' _ "$script_dir" "$work"

# From here the rows' subject is the comparison's three answers, not the scale it is given: they run at the rig's
# own 1.2 (task 123 made the scale an input; the rows after the next block say what happens without it).
export UX_NESTED_SCALE=1.2

# Task 118 (D-106): a comparator that cannot compare must not say "seen". These rows use the REAL
# _ux_alike and a stand-in frame-probe.py (UX_LIB_DIR points at it), so the folding of "could not
# look" into "differs" that task 117 shipped is exercised, not stubbed away.
probe() { # probe <mode> -> a directory whose frame-probe.py behaves as <mode>
    local d="$work/probe-$1"; mkdir -p "$d"
    case $1 in
        same)        printf 'print("same")\n' ;;
        alike)       printf 'print("alike 1 21")\n' ;;
        different)   printf 'print("different 5 40")\n' ;;
        unavailable) printf 'import sys\nsys.exit(3)\n' ;;     # what frame-probe.py does without Pillow
        broken)      printf 'import sys\nsys.exit("not a PNG")\n' ;;
        garbage)     printf 'print("wat")\n' ;;
    esac > "$d/frame-probe.py"
    case $1 in unavailable) printf 'import sys\nsys.exit(3)\n' > "$d/frame-probe.py" ;; esac
    printf '%s' "$d"
}
alike_rc() { # alike_rc <mode> -> the exit code of the real _ux_alike with that probe
    bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; printf a > "$3/fa"; printf b > "$3/fb"; _ux_alike "$3/fa" "$3/fb"; echo "alike_rc=$?"' _ "$script_dir" "$(probe "$1")" "$work" 2>/dev/null
}
for m in same:0 alike:0 different:1 unavailable:2 broken:2 garbage:2; do
    expect ok "_ux_alike with a probe that says '${m%%:*}' exits ${m##*:}" bash -c "$(declare -f alike_rc probe); script_dir='$script_dir'; work='$work'; [[ \$(alike_rc ${m%%:*}) == 'alike_rc=${m##*:}' ]]"
done
# Task 123: _ux_alike without a scale dies, naming it; with one, it hands the probe exactly that scale.
for bad in "" 0 -1 abc 2.4x; do
    expect fail "_ux_alike with UX_NESTED_SCALE='$bad' dies  [fails if it falls back to 1.2]" bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; UX_NESTED_SCALE=$4; printf a > "$3/fa"; printf b > "$3/fb"; _ux_alike "$3/fa" "$3/fb"; echo "survived rc=$?"' _ "$script_dir" "$(probe same)" "$work" "$bad"
    says "never read" "…saying the nested scale was never read"
done
expect fail "_ux_alike with UX_NESTED_SCALE unset dies" bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; unset UX_NESTED_SCALE; printf a > "$3/fa"; printf b > "$3/fb"; _ux_alike "$3/fa" "$3/fb"; echo "survived rc=$?"' _ "$script_dir" "$(probe same)" "$work"
says "UX_NESTED_SCALE is ''" "…naming the variable it could not read"
mkdir -p "$work/probe-argv"; printf 'import sys, pathlib\npathlib.Path(__file__).with_name("argv").write_text(" ".join(sys.argv[1:]))\nprint("same")\n' > "$work/probe-argv/frame-probe.py"
expect ok "_ux_alike passes the probe the scale it holds (2.4, not the rig's 1.2)" bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; UX_NESTED_SCALE=2.4; printf a > "$3/fa"; printf b > "$3/fb"; _ux_alike "$3/fa" "$3/fb"; [[ $(awk "{print \$NF}" "$2/argv") == 2.4 ]]' _ "$script_dir" "$work/probe-argv" "$work"
effect_real() { # effect_real <probe mode> <previous> <frames...> -> "rc=<n>" through the REAL comparator
    local mode=$1 prev=$2; shift 2
    frames "$@"
    timeout 20 bash -c '
        source "$1/lib.sh"; wk=$2; UX_LIB_DIR=$3; prev=$4
        ux_capture() { local i; i=$(cat "$wk/frame-index"); echo $((i + 1)) > "$wk/frame-index"
            local n; n=$(wc -l < "$wk/frames"); (( i >= n )) && i=$((n - 1))
            local h; h=$(sed -n "$((i + 1))p" "$wk/frames"); mkdir -p "$(dirname "$3")"; printf "%s" "$h" > "$3"; echo "$h"; }
        printf "%s" "$prev" > "$wk/prev-frame"
        out=$(ux_await_effect sock 1 "$wk/target.png" "$wk/prev-frame" 0.3); echo "rc=$?"' _ "$script_dir" "$work" "$(probe "$mode")" "$prev" 2>/dev/null
}
# THE A/B, from the fixture: the same two byte-IDENTICAL frames, with a probe and without one.
# Identical bytes need no comparator, so both honestly say "nothing seen" (3) — neither says seen.
expect ok "A/B, identical frames, a probe that works: nothing seen (exit 3)" bash -c "$(declare -f effect_real probe frames); script_dir='$script_dir'; work='$work'; [[ \$(effect_real different A A A A) == rc=3 ]]"
expect ok "A/B, identical frames, a probe that cannot run: still nothing seen (3), not 'seen' and not unknown" bash -c "$(declare -f effect_real probe frames); script_dir='$script_dir'; work='$work'; [[ \$(effect_real unavailable A A A A) == rc=3 ]]"
# Frames whose BYTES differ: this is where the comparator is needed, and where it used to lie.
expect ok "bytes differ, probe says different: the frame left (exit 0)" bash -c "$(declare -f effect_real probe frames); script_dir='$script_dir'; work='$work'; [[ \$(effect_real different A B B) == rc=0 ]]"
expect ok "bytes differ, probe says alike (a caret): nothing seen (3)" bash -c "$(declare -f effect_real probe frames); script_dir='$script_dir'; work='$work'; [[ \$(effect_real alike A B B) == rc=3 ]]"
for m in unavailable broken garbage; do
    expect ok "bytes differ, probe '$m': UNKNOWN (exit 4), not 'seen'" bash -c "$(declare -f effect_real probe frames); script_dir='$script_dir'; work='$work'; [[ \$(effect_real $m A B B) == rc=4 ]]"
done
# ux_await_frame's change mode with an absent comparator, on purpose: bytes differ => changed.
await_real() { # await_real <probe mode> <mode> <prev> <frames...> -> settled-on / died
    local pm=$1 wm=$2 pv=$3; shift 3
    frames "$@"
    timeout 30 bash -c '
        source "$1/lib.sh"; wk=$2; UX_LIB_DIR=$3; wm=$4; prev=$5
        ux_capture() { local i; i=$(cat "$wk/frame-index"); echo $((i + 1)) > "$wk/frame-index"
            local n; n=$(wc -l < "$wk/frames"); (( i >= n )) && i=$((n - 1))
            local h; h=$(sed -n "$((i + 1))p" "$wk/frames"); mkdir -p "$(dirname "$3")"; printf "%s" "$h" > "$3"; echo "$h"; }
        UX_SETTLED_FRAME="$wk/settled-frame"; printf "%s" "$prev" > "$UX_SETTLED_FRAME"
        UX_SETTLE_POLLS=3 UX_WAIT_DEADLINE=1 ux_await_frame sock 1 "$wk/ckpt.png" prev "the thing" "$wm"
        echo "settled-on=$prev"' _ "$script_dir" "$work" "$(probe "$pm")" "$wm" "$pv" 2>&1
}
expect ok "ux_await_frame (change) with NO comparator: a frame whose bytes differ counts as changed, and settles (on purpose)" bash -c "$(declare -f await_real probe frames); script_dir='$script_dir'; work='$work'; await_real unavailable change A A A B B B B"
says "settled-on=B" "…on B"
expect fail "…and a caret that alternates two byte-different frames never holds still without one (it dies, it does not guess)" bash -c "$(declare -f await_real probe frames); script_dir='$script_dir'; work='$work'; await_real unavailable change A B1 B2 B1 B2 B1 B2 B1 B2 B1 B2 B1 B2"
says "never held still" "…saying why"
expect ok "…the same caret WITH a comparator that says alike is taken as still (quiet mode)" bash -c "$(declare -f await_real probe frames); script_dir='$script_dir'; work='$work'; await_real alike quiet A B1 B2 B1 B2 B1 B2 B1 B2"
# the preflight
expect fail "the walkthrough's preflight dies when the comparator cannot run" bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; ux_require_frame_comparator' _ "$script_dir" "$(probe unavailable)"
says "needs Pillow" "…naming the cause"
says "Nothing was started" "…and that nothing was"
expect ok "…and passes when it can" bash -c 'source "$1/lib.sh"; UX_LIB_DIR=$2; ux_require_frame_comparator' _ "$script_dir" "$(probe same)"
expect ok "serve runs the preflight BEFORE the machine guard (a refusal is not a run, and a participant is not in the room)" bash -c 'p=$(grep -n "ux_require_frame_comparator" "$1/walkthrough.sh" | grep -v "^[0-9]*:[ ]*#" | head -1 | cut -d: -f1); g=$(grep -n "ux_machine_guard \"" "$1/walkthrough.sh" | head -1 | cut -d: -f1); [[ -n $p && -n $g ]] && (( p < g ))' _ "$script_dir"
expect ok "the real frame-probe.py answers 'check' (exit 0 with Pillow, 3 without)" bash -c 'python3 -I "$1/frame-probe.py" check; rc=$?; if python3 -c "import PIL" 2>/dev/null; then [[ $rc == 0 ]]; else [[ $rc == 3 ]]; fi' _ "$script_dir"

# take_frame itself (task 117): extracted from walkthrough.sh's text (the file is a script with
# a dispatcher, not sourceable) and run against stubs, so the wiring between ux_await_effect's
# exit codes and the steps.tsv `effect` column is exercised, not only grepped for.
take() { # take <step> <await-effect-rc> <expect: effect|none> -> prints take_frame's output, then the tsv line
    bash -c '
        source "$1/lib.sh"; wk=$2; step=$3; erc=$4; expect=$5
        eval "$(sed -n "/^take_frame() {/,/^}/p" "$1/walkthrough.sh")"
        session=$wk/sess; handover=$wk/handover; EVIDENCE=$wk/evidence; NESTED_SOCK=s; APP_WIN_ID=1
        rm -rf "$session" "$handover" "$EVIDENCE"; mkdir -p "$session" "$handover" "$EVIDENCE/frames"
        printf "%s" "$step" > "$session/next-step"; : > "$session/steps.tsv"
        ux_capture() { printf "frame-X" > "$3"; echo frameX; }
        ux_await_effect() { printf "frame-Y" > "$3"; echo frameY; return "$erc"; }
        if [[ $expect == effect ]]; then take_frame "act" effect; else take_frame "act"; fi
        echo "TSV=$(cat "$session/steps.tsv" | tr "\t" "|" | cut -d"|" -f1,2,5,6,7)"' _ "$script_dir" "$work" "$1" "$2" "$3"
}
expect ok "take_frame: an action whose frame left the previous one files effect=seen" take 3 0 effect
says "EFFECT=seen" "…printed"
says "TSV=3|act|changed|yes|seen" "…and in steps.tsv's seventh column"
expect ok "take_frame: an action after which nothing was seen files none-seen-in-<window>s, never 'seen'" take 3 3 effect
says "EFFECT=none-seen-in-1.5s" "…printed, with the window"
says "|none-seen-in-1.5s" "…and in steps.tsv"
expect ok "take_frame: a comparator that could not look files unknown-no-comparator (exit 4), never 'seen'" take 3 4 effect
says "EFFECT=unknown-no-comparator" "…printed"
says "|unknown-no-comparator" "…and in steps.tsv"
expect ok "take_frame: a missing previous frame files unknown-no-previous-frame (exit 5), never 'seen'" take 3 5 effect
says "EFFECT=unknown-no-previous-frame" "…printed"
expect ok "take_frame: the launch frame (step 0) is a plain capture with effect n/a" take 0 0 effect
says "EFFECT=n/a" "…printed"
expect ok "take_frame: no effect asked for (the \`frame\` command) is n/a too" take 3 0 none
says "EFFECT=n/a" "…printed"
expect fail "take_frame: a failed capture inside the effect wait ends the run" take 3 1 effect

# The guard and its refusals never reached a display tool either.
if [[ -e "$work/stub-calls" ]]; then
    printf 'WRONG a display tool was invoked by the machine guard: %s\n' "$(cat "$work/stub-calls")"; fail=1
else
    printf 'ok    the machine guard invoked no display tool\n'
fi

if (( fail )); then printf 'rig self-test FAILED\n'; exit 1; fi
printf 'rig self-test passed\n'
