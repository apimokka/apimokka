#!/usr/bin/env bash
# Pins that scripts/check-pushed-commit-messages.sh CAN fail, on each event shape
# (task 115, D-103), in a throwaway repository. A message check that has only ever been
# seen to pass has not been seen to check.
set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) || exit 2
checker="$script_dir/check-pushed-commit-messages.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/check-pushed-messages-self-test.XXXXXX") || exit 2
trap 'rm -rf -- "$work"' EXIT
fail=0
zeros=0000000000000000000000000000000000000000

repo=$work/repo
git init -q "$repo" || exit 2
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_CEILING_DIRECTORIES="$work"
commit() { # commit <message> — prints the new sha
    git -C "$repo" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m "$1" || exit 2
    git -C "$repo" rev-parse HEAD
}
chars() { printf 'x%.0s' $(seq 1 "$1"); }

# history: a published breach (500), then two good commits, then a bad one (401), then a good one
old_breach=$(commit "history breach $(chars 500)")
base=$(commit "good one")
good=$(commit "good two")
bad=$(commit "bad $(chars 397)")   # exactly 401 characters
tip=$(commit "good three")
# a commit on a side line that a force-push would orphan
git -C "$repo" checkout -q -b side "$base"
orphan=$(commit "side $(chars 450)")
git -C "$repo" checkout -q -
(cd "$repo" && true)

run() { (cd "$repo" && bash "$checker" "$@" >"$work/out" 2>&1); }
expect() { # expect <ok|fail|die> <label> args...
    local want=$1 label=$2; shift 2
    run "$@"; local rc=$? got
    case $rc in 0) got=ok ;; 1) got=fail ;; *) got=die ;; esac
    if [[ "$got" == "$want" ]]; then printf 'ok    %s\n' "$label"
    else printf 'WRONG %s: wanted %s, got %s (exit %s)\n%s\n' "$label" "$want" "$got" "$rc" "$(cat "$work/out")"; fail=1; fi
}
says() { if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"; else printf 'WRONG %s: output lacked %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi; }
lacks() { if grep -qF -- "$1" "$work/out"; then printf 'WRONG %s: output had %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; else printf 'ok    %s\n' "$2"; fi; }

exact=$(commit "exact $(chars 394)")   # exactly 400 characters: the limit is "over 400"
expect ok "a message of exactly 400 characters passes (the limit is check-commit-message.sh's, not a second copy)" push branch "$tip" "$exact" "" ""
expect ok "an ordinary push of good commits passes" push branch "$base" "$good" "" ""
says "1 commit message(s) examined" "…and says how many it examined"
expect fail "an ordinary push that contains a 401-character message fails" push branch "$good" "$tip" "" ""
says "${bad:0:7}  FAIL: 401 characters, 1 over the 400 limit" "…naming the commit and the count"
lacks "${tip:0:7}  FAIL" "…and not the good commit beside it"
expect ok "history before the push is NOT examined (the published breach stays published)" push branch "$old_breach" "$good" "" ""
says "2 commit message(s) examined" "…and the run examined the two new commits"

expect ok "a new branch (before all zeros) examines the head commit only" push branch "$zeros" "$tip" "" ""
says "new branch: the head commit only" "…and says so"
says "1 commit message(s) examined" "…one, not the history"
expect fail "…and a bad head commit on a new branch still fails" push branch "$zeros" "$bad" "" ""

expect ok "a force-push whose old head is not an ancestor examines the head only" push branch "$orphan" "$tip" "" ""
says "force-push" "…and says so"
expect ok "a force-push whose old head is gone from the repository examines the head only" push branch "1111111111111111111111111111111111111111" "$tip" "" ""
says "force-push" "…and says so"

expect die "a push that adds no commits is a death, not a pass" push branch "$tip" "$tip" "" ""
says "no commits to examine" "…saying why"

expect ok "a pull request examines base..head" pull_request branch "$zeros" "$tip" "$base" "$good"
expect fail "a pull request that adds a 401-character message fails" pull_request branch "$zeros" "$tip" "$good" "$tip"
expect die "a pull request that adds nothing is a death, not a pass" pull_request branch "$zeros" "$tip" "$tip" "$tip"
expect die "a pull request whose base is not in the repository is a death (a shallow checkout)" pull_request branch "$zeros" "$tip" "1111111111111111111111111111111111111111" "$tip"

expect ok "a tag push passes, and says it examined nothing on purpose" push tag "$zeros" "$old_breach" "" ""
says "nothing to examine (deliberate" "…so a run over nothing is visible"
expect die "an event this gate does not run on is a death" workflow_dispatch branch "$zeros" "$tip" "" ""
expect die "the wrong number of arguments is a death" push branch

if (( fail )); then printf 'pushed-commit-messages self-test FAILED\n'; exit 1; fi
printf 'pushed-commit-messages self-test passed\n'
