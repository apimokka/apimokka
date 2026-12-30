#!/usr/bin/env bash
# Every commit message in what was just pushed is within the 400-character limit
# (task 115, D-103). The rule was broken at b37056a (471) and 7cf0c61 (407) and, after
# the remedy was written down, at task 112 (424) and task 114 (410): the remedy
# (`scripts/check-commit-message.sh`, "linked as a commit-msg hook") was a per-clone
# habit, and a habit binds nobody who did not install it. CI is the gate; the tracked
# hook (`scripts/hooks/commit-msg`) is the convenience.
#
# Usage (gate.yml passes the event's own context):
#     check-pushed-commit-messages.sh EVENT REF_TYPE BEFORE SHA PR_BASE PR_HEAD
#
# It does not reimplement the limit: each message goes through check-commit-message.sh.
# HISTORY IS NOT CHECKED. The register's published history contains the breaches above and
# is deliberately not rewritten, so the range is always the commits of THIS push.
#
# What it examines, per event, and why:
#   push, ordinary      BEFORE..SHA, the new commits.
#   push, new branch    (BEFORE all zeros) SHA alone. The commits before it belong to other
#                       branches and were checked when those were pushed; walking "everything
#                       not on another branch" would reach the old breaches on a first push.
#   push, force-push    (BEFORE is not an ancestor of SHA, or is no longer in the
#                       repository) SHA alone, for the same reason: the range is unknowable.
#   push of a tag       Nothing is examined, and it says so and passes: a tag names a commit
#                       already checked when its branch was pushed, and the tag may name an
#                       old commit with a pre-rule message. This is the one deliberate pass.
#   pull_request        PR_BASE..PR_HEAD, the commits the pull request adds.
# Anything else, and any case where the range turns out EMPTY, is a death (exit 2): a
# message check that silently examines zero commits is this cycle's own failure mode.
#
# It needs the history to resolve the range (`fetch-depth: 0` on the checkout), and prints
# one line per commit: short hash, characters, subject.
set -uo pipefail

die() { printf 'check-pushed-commit-messages: %s\n' "$1" >&2; exit 2; }

(( $# == 6 )) || die "usage: EVENT REF_TYPE BEFORE SHA PR_BASE PR_HEAD (got $# arguments)"
event=$1 ref_type=$2 before=$3 sha=$4 pr_base=$5 pr_head=$6
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P) || die "cannot find the script directory"
limit_check="$script_dir/check-commit-message.sh"
[[ -f "$limit_check" ]] || die "no $limit_check"
command -v git >/dev/null 2>&1 || die "git not found"
zeros=0000000000000000000000000000000000000000

resolved() { git rev-parse --verify --quiet "$1^{commit}" >/dev/null 2>&1; }

commits=() note=
case "$event" in
    push)
        if [[ "$ref_type" == tag ]]; then
            printf 'check-pushed-commit-messages: a tag push names a commit already checked when its branch was pushed; nothing to examine (deliberate, not vacuous)\n'
            exit 0
        fi
        [[ -n "$sha" ]] && resolved "$sha" || die "the pushed commit '$sha' is not in the repository (is the checkout shallow?)"
        if [[ "$before" == "$zeros" || -z "$before" ]]; then
            commits=("$sha"); note="new branch: the head commit only"
        elif ! resolved "$before"; then
            commits=("$sha"); note="force-push (the old head is gone): the head commit only"
        elif ! git merge-base --is-ancestor "$before" "$sha" 2>/dev/null; then
            commits=("$sha"); note="force-push (the old head is not an ancestor): the head commit only"
        else
            mapfile -t commits < <(git rev-list --reverse "$before..$sha")
            note="push: ${before:0:7}..${sha:0:7}"
        fi
        ;;
    pull_request)
        resolved "$pr_base" && resolved "$pr_head" || die "the pull request's base or head is not in the repository (is the checkout shallow?)"
        mapfile -t commits < <(git rev-list --reverse "$pr_base..$pr_head")
        note="pull request: ${pr_base:0:7}..${pr_head:0:7}"
        ;;
    *) die "unknown event '$event' (push and pull_request are the events this gate runs on)" ;;
esac

(( ${#commits[@]} > 0 )) || die "$note: no commits to examine (an empty range would pass by vacuity)"

printf 'check-pushed-commit-messages: %s\n' "$note"
tmp=$(mktemp) || die "mktemp failed"
trap 'rm -f -- "$tmp"' EXIT
bad=0
for c in "${commits[@]}"; do
    git log -1 --format=%B "$c" >"$tmp" || die "cannot read the message of $c"
    subject=$(git log -1 --format=%s "$c"); subject=${subject:0:60}
    if out=$(bash "$limit_check" "$tmp" 2>&1); then
        printf '  %s  %s  %s\n' "${c:0:7}" "$(sed 's/^commit message: //' <<<"$out")" "$subject"
    else
        printf '  %s  FAIL: %s  %s\n' "${c:0:7}" "$(head -1 <<<"$out" | sed 's/^commit message: //')" "$subject"
        bad=$((bad + 1))
    fi
done
if (( bad > 0 )); then
    printf 'check-pushed-commit-messages: %d of %d commit message(s) over the limit\n' "$bad" "${#commits[@]}" >&2
    exit 1
fi
printf 'check-pushed-commit-messages: %d commit message(s) examined, all within the limit\n' "${#commits[@]}"
