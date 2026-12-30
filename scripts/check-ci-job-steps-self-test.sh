#!/usr/bin/env bash
# Pins that scripts/check-ci-job-steps.sh can fail (task 115).
set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
checker="$script_dir/check-ci-job-steps.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/check-ci-job-steps-self-test.XXXXXX") || exit 2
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
says() {
    if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"
    else printf 'WRONG %s: output lacked %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi
}

workflow() { # workflow <file> <second job's extra step, or empty>
    cat >"$1" <<YML
jobs:
  build-and-test:
    runs-on: \${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest]
    steps:
      - name: Check out
        uses: actions/checkout@v4
      - name: cargo test
        run: cargo test --workspace --locked

  build-and-test-macos:
    runs-on: \${{ matrix.os }}
    strategy:
      max-parallel: 1
      matrix:
        os: [macos-latest]
    steps:
      - name: Check out
        uses: actions/checkout@v4
      - name: cargo test
        run: cargo test --workspace --locked
$2
YML
}

workflow "$work/same.yml" ""
expect ok "identical steps pass" "$work/same.yml"
says "identical steps" "…and says what it compared"

workflow "$work/drift.yml" "      - name: only here
        run: echo drift"
expect fail "a step in one job and not the other fails" "$work/drift.yml"
says "only here" "…and shows the difference"

sed 's/--locked/--locked --release/' "$work/same.yml" | awk 'BEGIN{n=0} /cargo test --workspace/ {n++; if (n==2) {print "        run: cargo test --workspace --locked"; next}} {print}' > "$work/edit.yml"
expect fail "a changed command in one job fails" "$work/edit.yml"

grep -v "build-and-test-macos" "$work/same.yml" | awk '/^  build-and-test:/ {p=1} p' | head -9 > "$work/nomac.yml"
expect die "a file with no macOS job is a death, not a pass" "$work/nomac.yml"
says "build-and-test-macos" "…naming the job"

printf 'jobs:\n  build-and-test:\n    runs-on: x\n  build-and-test-macos:\n    runs-on: y\n' > "$work/nosteps.yml"
expect die "jobs with no steps are a death, not a vacuous pass" "$work/nosteps.yml"
expect die "an unreadable file is a death" "$work/missing.yml"

(cd "$script_dir/.." && bash "$checker" >"$work/out" 2>&1); rc=$?
if (( rc == 0 )); then printf 'ok    the repository'"'"'s own ci.yml has identical steps\n'; else printf 'WRONG the real ci.yml: exit %s\n%s\n' "$rc" "$(cat "$work/out")"; fail=1; fi

if (( fail )); then printf 'ci-job-steps self-test FAILED\n'; exit 1; fi
printf 'ci-job-steps self-test passed\n'
