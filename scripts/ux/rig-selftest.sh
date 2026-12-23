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
expect fail "the guard refuses at a load above the line" guard "15.3 14.1 9.0 3/900 123" "$work/rec-refused"
says "load average 15.3" "…naming what was measured"
says "needs <= 8.0" "…and the line"
says "provisional" "…saying the line is a guess"
says "GPU busy 40%" "…with the GPU reading"
says "2 process(es) on the render node" "…and the render-node holders"
says "UX_IGNORE_LOAD=1" "…and the way past it"
says "Nothing was launched" "…and that it stopped"
expect ok "…and the refusal still recorded the machine" grep -q '^MACHINE_VERDICT=refused$' "$work/rec-refused"
expect ok "…with the load" grep -q '^MACHINE_LOAD_1MIN=15.3$' "$work/rec-refused"
expect ok "…the GPU" grep -q '^MACHINE_GPU_BUSY_PERCENT=40$' "$work/rec-refused"
expect ok "…and the holders" grep -q '^MACHINE_RENDER_HOLDERS=2$' "$work/rec-refused"
expect ok "UX_IGNORE_LOAD=1 runs anyway" env UX_IGNORE_LOAD=1 bash -c "$(declare -f guard); loadfile='$loadfile'; gpufile='$gpufile'; script_dir='$script_dir'; work='$work'; guard '15.3 14.1 9.0 3/900 123' '$work/rec-override'"
says "UX_IGNORE_LOAD=1: running although" "…and says it did"
expect ok "…recording that it was overridden" grep -q '^MACHINE_VERDICT=overridden$' "$work/rec-override"
expect ok "a load of exactly the line passes" guard "8.00 7.0 5.0 1/900 1" "$work/rec-line"
expect ok "…and is recorded ok" grep -q '^MACHINE_VERDICT=ok$' "$work/rec-line"
expect fail "a load just above the line is refused" guard "8.01 7.0 5.0 1/900 1"
expect ok "a quiet machine passes" guard "2.87 3.0 3.0 1/900 1" "$work/rec-quiet"
expect ok "an absent GPU reading is unknown, not zero" env UX_GPU_BUSY_FILE=/nonexistent UX_LOADAVG_FILE="$loadfile" UX_RENDER_NODE=/nonexistent bash -c "source '$script_dir/lib.sh'; ux_machine_guard '$work/rec-unknown'"
expect ok "…recorded as unknown" grep -q '^MACHINE_GPU_BUSY_PERCENT=unknown$' "$work/rec-unknown"
expect ok "…and so are the holders" grep -q '^MACHINE_RENDER_HOLDERS=unknown$' "$work/rec-unknown"
expect fail "an unreadable load average is refused, not assumed idle" env UX_LOADAVG_FILE=/nonexistent bash -c "source '$script_dir/lib.sh'; ux_machine_guard"
says "could not be read" "…for that reason"

# …and at the entry point, the refusal comes BEFORE the repeat-limit ledger, so
# a refused run does not use up one of a capture set's two. Run in a copy of
# the scripts so the real ledger is out of reach whatever the guard does.
mkdir -p "$work/repo/scripts"
cp -r "$script_dir" "$work/repo/scripts/ux"
echo "15.3 14.1 9.0 3/900 123" > "$loadfile"
expect fail "run-configuration.sh refuses on a busy machine" env UX_LOADAVG_FILE="$loadfile" UX_GPU_BUSY_FILE="$gpufile" bash "$work/repo/scripts/ux/run-configuration.sh" --name busy --width 10 --height 10 --out-dir "$work/busy-out"
says "load average 15.3" "…with the number"
expect ok "…before the ledger was touched" test ! -e "$work/repo/.git-exclude/release-evidence/.capture-runs"
expect ok "…with the machine recorded for the run" grep -q '^MACHINE_VERDICT=refused$' "$work/busy-out/busy-MACHINE.env"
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

# The guard and its refusals never reached a display tool either.
if [[ -e "$work/stub-calls" ]]; then
    printf 'WRONG a display tool was invoked by the machine guard: %s\n' "$(cat "$work/stub-calls")"; fail=1
else
    printf 'ok    the machine guard invoked no display tool\n'
fi

if (( fail )); then printf 'rig self-test FAILED\n'; exit 1; fi
printf 'rig self-test passed\n'
