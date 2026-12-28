#!/usr/bin/env bash
# Report every leg of a CI run and say whether the run can be read at all.
#
# A leg that comes back "cancelled" having run no step is a starved runner
# queue, not a result: it is neither green nor red, and a run containing one
# reports "failure" overall. Twice in December a starved run was read as noise
# and a real macOS failure rode behind it for four commits. So the question
# "did every leg actually execute?" is a command, not something to remember.
#
# Usage:  scripts/ci-run-status.sh [run-id] [--workflow NAME]
# Exit:   0 every leg executed and passed
#         2 a leg never executed  -> gh run rerun <id> --failed, then re-read
#         1 a leg really failed   -> read the log
set -euo pipefail

workflow=CI
run=""
while [ $# -gt 0 ]; do
    case "$1" in
        --workflow) workflow="$2"; shift 2 ;;
        *) run="$1"; shift ;;
    esac
done

if [ -z "$run" ]; then
    branch="$(git rev-parse --abbrev-ref HEAD)"
    run="$(gh run list --branch "$branch" --workflow "$workflow" --limit 1 \
        --json databaseId -q '.[0].databaseId')"
    [ -n "$run" ] || { echo "no $workflow run on $branch"; exit 1; }
fi

status="$(gh run view "$run" --json status -q .status)"
if [ "$status" != "completed" ]; then
    echo "run $run is $status — not finished, nothing to read yet"
    exit 2
fi

legs="$(gh run view "$run" --json headSha,jobs \
    -q '.jobs[] | "\(.name)\t\(.conclusion)\t\(.steps|length)"')"
sha="$(gh run view "$run" --json headSha -q '.headSha[0:7]')"

starved=0
failed=0
echo "run $run ($workflow) on $sha:"
while IFS=$'\t' read -r name conclusion steps; do
    [ -n "$name" ] || continue
    if [ "$steps" -eq 0 ]; then
        printf '  %-28s %s, no step ran — STARVED QUEUE\n' "$name" "$conclusion"
        starved=$((starved + 1))
    elif [ "$conclusion" != "success" ]; then
        printf '  %-28s %s — REAL FAILURE\n' "$name" "$conclusion"
        failed=$((failed + 1))
    else
        printf '  %-28s success (%s steps)\n' "$name" "$steps"
    fi
done <<< "$legs"

if [ "$failed" -gt 0 ]; then
    echo "$failed leg(s) really failed. Read the log before accepting anything."
    exit 1
fi
if [ "$starved" -gt 0 ]; then
    echo "$starved leg(s) never executed. This run is neither green nor red:"
    echo "  gh run rerun $run --failed   # then read this run again"
    exit 2
fi
echo "every leg executed and passed."
