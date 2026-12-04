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

if (( fail )); then printf 'rig self-test FAILED\n'; exit 1; fi
printf 'rig self-test passed\n'
