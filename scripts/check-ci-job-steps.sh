#!/usr/bin/env bash
# The two build-and-test jobs in .github/workflows/ci.yml have byte-identical `steps:`
# (task 115, D-104). They are two jobs so that only one macOS cell ever waits for a
# runner; that makes the step list appear twice, and two lists that must stay the same
# are how legs drift apart (a step added to four legs and not to the other two). This is
# what catches it.
#
# Usage: bash scripts/check-ci-job-steps.sh [ci.yml]
#
# A check that cannot see its subject must not report ok: a missing job, or a job with
# no steps, is a death (exit 2), never a pass; the run prints how many lines it compared.
set -uo pipefail

die() { printf 'check-ci-job-steps: %s\n' "$1" >&2; exit 2; }

file=${1:-.github/workflows/ci.yml}
[[ -r "$file" ]] || die "cannot read $file"

steps_of() { # steps_of <job key> — the job's `steps:` block, verbatim
    awk -v job="$1" '
        $0 ~ "^  " job ":[ \t]*$" { injob = 1; next }
        injob && /^  [A-Za-z0-9_-]+:[ \t]*$/ { injob = 0 }
        injob && /^    steps:[ \t]*$/ { insteps = 1; print; next }
        injob && insteps && /^    [A-Za-z0-9_-]+:/ { insteps = 0 }
        injob && insteps { print }
    ' "$file"
}

first=$(steps_of build-and-test)
second=$(steps_of build-and-test-macos)
[[ -n "$first" ]] || die "no steps found for the job build-and-test in $file"
[[ -n "$second" ]] || die "no steps found for the job build-and-test-macos in $file"

if [[ "$first" != "$second" ]]; then
    printf 'check-ci-job-steps: the two jobs'"'"' steps differ:\n' >&2
    diff <(printf '%s\n' "$first") <(printf '%s\n' "$second") >&2
    exit 1
fi
printf 'check-ci-job-steps: build-and-test and build-and-test-macos have identical steps (%d lines): ok\n' \
    "$(printf '%s\n' "$first" | wc -l)"
