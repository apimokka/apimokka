#!/usr/bin/env bash
# Pins that scripts/check-ci-queue-shape.sh can fail, in each direction (task 116, D-105).
# A check that has only been seen to pass has not been seen to check.
set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
checker="$script_dir/check-ci-queue-shape.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/check-ci-queue-shape-self-test.XXXXXX") || exit 2
trap 'rm -rf -- "$work"' EXIT
fail=0

expect() { # expect <ok|fail|die> <label> <file>
    local want=$1 label=$2; shift 2
    bash "$checker" "$@" >"$work/out" 2>&1
    local rc=$? got
    case $rc in 0) got=ok ;; 1) got=fail ;; *) got=die ;; esac
    if [[ "$got" == "$want" ]]; then printf 'ok    %s\n' "$label"
    else printf 'WRONG %s: wanted %s, got %s (exit %s)\n%s\n' "$label" "$want" "$got" "$rc" "$(cat "$work/out")"; fail=1; fi
}
says() { if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"; else printf 'WRONG %s: output lacked %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi; }

# workflow <file> <line for the four-leg strategy, or empty> <line for the macOS strategy, or empty> <os list of the four-leg job>
workflow() {
    cat >"$1" <<YML
# max-parallel: 1 in a comment up here must count for nothing
jobs:
  build-and-test:
    runs-on: \${{ matrix.os }}
    strategy:
      fail-fast: false
$2
      matrix:
        os: $4
    steps:
      - run: cargo test

  build-and-test-macos:
    runs-on: \${{ matrix.os }}
    strategy:
      fail-fast: false
$3
      matrix:
        os: [macos-latest]
    steps:
      - run: cargo test
YML
}
LINE='      max-parallel: 1'

workflow "$work/good.yml" "" "$LINE" "[ubuntu-latest, windows-latest]"
expect ok "the shape as shipped passes" "$work/good.yml"
says "serialised" "…and says what it found"

workflow "$work/deleted.yml" "" "" "[ubuntu-latest, windows-latest]"
expect fail "max-parallel: 1 DELETED from the macOS job fails" "$work/deleted.yml"
says "build-and-test-macos has no \`max-parallel: 1\`" "…naming the job and the line"
says "901 s" "…and carries the reason (the ceiling)"
says "not contending" "…including the half that makes the line look useless and is not"
says "1,144 s" "…with the measurement that corrected it"

workflow "$work/moved.yml" "$LINE" "" "[ubuntu-latest, windows-latest]"
expect fail "…MOVED to the four-leg job fails" "$work/moved.yml"
says "build-and-test has \`max-parallel: 1\`" "…saying it is the wrong job"
says "build-and-test-macos has no" "…and that the right one lost it (both are reported)"

workflow "$work/both.yml" "$LINE" "$LINE" "[ubuntu-latest, windows-latest]"
expect fail "…ADDED to the four-leg job as well fails" "$work/both.yml"
says "serialise the four legs that were never in trouble" "…for that reason"

workflow "$work/commented.yml" "" "      # max-parallel: 1" "[ubuntu-latest, windows-latest]"
expect fail "…a COMMENTED-OUT line does not count" "$work/commented.yml"

workflow "$work/two.yml" "" "      max-parallel: 2" "[ubuntu-latest, windows-latest]"
expect fail "…max-parallel: 2 does not count" "$work/two.yml"

workflow "$work/back.yml" "" "$LINE" "[ubuntu-latest, macos-latest, windows-latest]"
expect fail "a macOS runner back in the four-leg job fails" "$work/back.yml"
says "names a macOS runner" "…for that reason"

printf 'jobs:\n  build-and-test:\n    runs-on: x\n' > "$work/nomac.yml"
expect die "a file with no macOS job is a death, not a pass" "$work/nomac.yml"
says "build-and-test-macos" "…naming the job"
printf 'jobs:\n  build-and-test-macos:\n    runs-on: x\n' > "$work/nofour.yml"
expect die "a file with no four-leg job is a death, not a pass" "$work/nofour.yml"
expect die "an unreadable file is a death" "$work/missing.yml"

(cd "$script_dir/.." && bash "$checker" >"$work/out" 2>&1); rc=$?
if (( rc == 0 )); then printf 'ok    the repository'"'"'s own ci.yml has the shape\n'; else printf 'WRONG the real ci.yml: exit %s\n%s\n' "$rc" "$(cat "$work/out")"; fail=1; fi

if (( fail )); then printf 'ci-queue-shape self-test FAILED\n'; exit 1; fi
printf 'ci-queue-shape self-test passed\n'
