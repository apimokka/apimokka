#!/usr/bin/env bash
# The macOS legs of .github/workflows/ci.yml are serialised, and nothing else is (task 116, D-105).
#
# WHY THIS EXISTS. `max-parallel: 1` on `build-and-test-macos` is the entire remedy for the
# 901-second drop (task 115, D-104), and it is one line that nothing else keeps: deleting it left
# check-ci-job-steps.sh (which compares `steps:` and `strategy:` is not a step), its self-test and
# the whole release gate green.
#
# WHY THE LINE CAN LOOK USELESS. A macOS job that is not given a runner is cancelled at 901 s, so
# "901 s timeout" reads as a reason serialising cannot help. It is not: the second macOS cell of
# run 52751150520 queued 1,144 s, 243 s past the ceiling, and was not cancelled. The ceiling
# eats a job CONTENDING for a runner; a cell held behind its own job's concurrency slot is not
# contending. Two macOS cells created together and both asking for a runner is what it ate.
# Remove the line and the two cells contend again.
#
# WHAT IT ASSERTS, each with that reason attached to its failure:
#   1. build-and-test-macos has an uncommented `max-parallel: 1` in its strategy;
#   2. build-and-test does NOT have one (it would serialise the four legs that were never in
#      trouble, which is also wrong; moving the line does not satisfy this check);
#   3. no macOS runner is named in build-and-test (a macOS cell moved back into the four-leg job
#      would contend again, and the line on the other job would no longer apply to it).
# Whether the check can tell: 1 and 2 are the two directions of moving the line, 3 is the cell.
#
# Usage: bash scripts/check-ci-queue-shape.sh [ci.yml]
# A check that cannot see its subject must not report ok: an unreadable file or a job it cannot
# find is a death (exit 2); a violated assertion is exit 1.
set -uo pipefail

die() { printf 'check-ci-queue-shape: %s\n' "$1" >&2; exit 2; }
file=${1:-.github/workflows/ci.yml}
[[ -r "$file" ]] || die "cannot read $file"

job_of() { # job_of <key> — the job's block, comment lines dropped
    awk -v job="$1" '
        $0 ~ "^  " job ":[ \t]*$" { injob = 1; next }
        injob && /^  [A-Za-z0-9_-]+:[ \t]*$/ { injob = 0 }
        injob && !/^[ \t]*#/ { print }
    ' "$file"
}

macos=$(job_of build-and-test-macos)
four=$(job_of build-and-test)
[[ -n "$macos" ]] || die "no job build-and-test-macos in $file"
[[ -n "$four" ]] || die "no job build-and-test in $file"

pattern='^      max-parallel: 1[ \t]*$'
reason="a macOS cell that is not given a runner is cancelled at 901 s; two macOS cells contending for one at once is what that ate (run 52732563269), and a cell held behind its own job's concurrency slot is not contending (run 52751150520: queued 1,144 s, not cancelled)"
bad=0
if ! grep -Eq "$pattern" <<<"$macos"; then
    printf 'check-ci-queue-shape: build-and-test-macos has no `max-parallel: 1` in its strategy: %s\n' "$reason" >&2; bad=1
fi
if grep -Eq "$pattern" <<<"$four"; then
    printf 'check-ci-queue-shape: build-and-test has `max-parallel: 1`: it would serialise the four legs that were never in trouble, and the line belongs on build-and-test-macos (%s)\n' "$reason" >&2; bad=1
fi
if grep -qi 'macos' <<<"$four"; then
    printf 'check-ci-queue-shape: build-and-test names a macOS runner: macOS cells belong in build-and-test-macos, behind its max-parallel: 1 (%s)\n' "$reason" >&2; bad=1
fi
(( bad == 0 )) || exit 1
printf 'check-ci-queue-shape: build-and-test-macos is serialised (max-parallel: 1); build-and-test is not and names no macOS runner: ok\n'
