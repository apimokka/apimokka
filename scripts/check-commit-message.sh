#!/usr/bin/env bash
# Reject a commit message over the project's 400-character limit
# (`.git-exclude/rules/project-instructions-general-common.md`: a digest line
# plus an optional body, within 400 characters; the durable reasoning belongs
# in the RFC, the register or the review file).
#
# Usage, and the point of it:
#
#     bash scripts/check-commit-message.sh MSGFILE && git commit -F MSGFILE
#
# **It must gate the commit, not precede it.** Both breaches on this project's
# record (`b37056a`, 469 characters; `7cf0c61`, 407) were committed by a shell
# line that *measured* the message in the same `&&` chain as `git commit`:
# `wc -c` printed the number and succeeded, so the commit ran anyway. A check
# that does not gate is not a check — the same mistake as piping a gate to
# `tail` and reading `tail`'s exit code.
#
# As a hook instead, in this clone only:
#
#     ln -s ../../scripts/check-commit-message.sh .git/hooks/commit-msg
#
# Characters, not bytes: an em dash is three bytes and one character, and
# Japanese in a message would otherwise fail at a third of the real length.
set -euo pipefail

LIMIT=400

if [[ $# -ne 1 ]]; then
    printf 'usage: %s MSGFILE\n' "$0" >&2
    exit 2
fi

msgfile=$1
if [[ ! -f "$msgfile" ]]; then
    printf 'commit message: no such file: %s\n' "$msgfile" >&2
    exit 2
fi

# Strip comment lines (git's own template) and trailing blank lines, the way
# git stores the message.
body=$(grep -v '^#' -- "$msgfile" | sed -e :a -e '/^\s*$/{$d;N;ba' -e '}')
chars=$(printf '%s' "$body" | wc -m)

if (( chars > LIMIT )); then
    printf 'commit message: %d characters, %d over the %d limit\n' \
        "$chars" "$(( chars - LIMIT ))" "$LIMIT" >&2
    printf 'Put the reasoning in the document the commit changes and cite it.\n' >&2
    exit 1
fi

printf 'commit message: %d of %d characters\n' "$chars" "$LIMIT"
