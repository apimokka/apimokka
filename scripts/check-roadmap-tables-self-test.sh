#!/usr/bin/env bash
# Pins that scripts/check-roadmap-tables.sh CAN fail, and passes what GitHub renders whole
# (task 113). A checker that has only ever been seen to pass has not been seen to check.
set -uo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) ||
    { printf 'roadmap-tables self-test: cannot determine script directory\n' >&2; exit 2; }
checker="$script_dir/check-roadmap-tables.sh"
[[ -f "$checker" ]] || { printf 'roadmap-tables self-test: no checker at %s\n' "$checker" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/check-roadmap-tables-self-test.XXXXXX") || exit 2
trap 'rm -rf -- "$work"' EXIT
fail=0

# expect <ok|fail|die> <label> <file>... — the checker's verdict on exactly these files:
# 0 is ok, 1 is a broken row, 2 is "could not check" (never a pass).
expect() {
    local want=$1 label=$2; shift 2
    bash "$checker" "$@" >"$work/out" 2>&1
    local rc=$? got
    case $rc in 0) got=ok ;; 1) got=fail ;; *) got=die ;; esac
    if [[ "$got" == "$want" ]]; then printf 'ok    %s\n' "$label"
    else printf 'WRONG %s: wanted %s, got %s (exit %s)\n%s\n' "$label" "$want" "$got" "$rc" "$(cat "$work/out")"; fail=1; fi
}
says() { # says <substring> <label> — the last run's output must contain it
    if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"
    else printf 'WRONG %s: output lacked %q\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi
}
doc() { cat >"$work/$1.md"; }

doc clean <<'MD'
# Heading

| A | B | C |
|---|:-:|--:|
| 1 | 2 | 3 |
| 4 | 5 | 6 |

Prose between.

| X | Y |
|---|---|
| 1 | 2 |
MD
expect ok "a clean file passes" "$work/clean.md"
says "2 tables, 3 body rows" "…and counts what it saw (it cannot pass by seeing nothing)"

doc extra <<'MD'
| A | B | C |
|---|---|---|
| 1 | 2 | 3 | 4 |
MD
expect fail "a row with an extra cell fails" "$work/extra.md"
says "extra.md:3: 4 cells, its header has 3" "…naming the file, the line and both counts"

doc few <<'MD'
| A | B | C |
|---|---|---|
| 1 | 2 |
MD
expect fail "a row with too few cells fails" "$work/few.md"

doc escaped <<'MD'
| Region | Note |
|---|---|
| `Region::TestRule(Close\|Run)` | `Hovered \| Opened { .. }` |
MD
expect ok "an escaped pipe inside a code span is not a separator" "$work/escaped.md"

doc unescaped <<'MD'
| Region | Note |
|---|---|
| `Region::TestRule(Close|Run)` | text |
MD
expect fail "an UNESCAPED pipe inside a code span still splits the cell" "$work/unescaped.md"

doc delim <<'MD'
| A | B | C |
|---|---|
| 1 | 2 | 3 |
MD
expect fail "a delimiter row that disagrees with the header is reported (it is not a table at all)" "$work/delim.md"
says "not a table" "…saying so"

doc fenced <<'MD'
```
| A | B |
|---|---|
| 1 | 2 | 3 |
```
MD
expect ok "a broken row inside a code fence is not a table" "$work/fenced.md"

doc twotables <<'MD'
| A | B |
|---|---|
| 1 | 2 |

| X | Y | Z |
|---|---|---|
| 1 | 2 | 3 |
MD
expect ok "a blank line ends a table: the next one has its own header" "$work/twotables.md"

doc afterprose <<'MD'
| A | B |
|---|---|
| 1 | 2 |
Prose with a | pipe? No: a line with no pipe ends the table.
MD
expect ok "a pipe-less line ends the table and is not a row" "$work/afterprose.md"

doc backslash <<'MD'
| A | B |
|---|---|
| a\\| b |
MD
expect ok "a doubled backslash before a pipe is an escaped backslash and a separator (the convention, unverified against cmark-gfm)" "$work/backslash.md"

expect die "a file that cannot be read is a death, not a pass" "$work/no-such-file.md"
says "cannot read" "…saying so"
expect fail "one broken file among clean ones fails the whole run" "$work/clean.md" "$work/extra.md" "$work/escaped.md"
doc notables <<'MD'
Just prose, and a | pipe in a sentence.
MD
expect ok "a file with no tables passes, and says it saw none" "$work/notables.md"
says "0 tables" "…so a run over the wrong files is visible, not silent"

(cd "$script_dir/.." && bash "$checker" >"$work/out" 2>&1); rc=$?
if (( rc == 0 )); then printf 'ok    the repository'"'"'s own tracked Markdown is clean\n'; else printf 'WRONG the repository'"'"'s own tables: exit %s\n%s\n' "$rc" "$(cat "$work/out")"; fail=1; fi
grep -qE 'check-roadmap-tables: [1-9][0-9]* tables' "$work/out" && printf 'ok    …and it found tables to check\n' || { printf 'WRONG the real run saw no tables\n'; fail=1; }

if (( fail )); then printf 'roadmap-tables self-test FAILED\n'; exit 1; fi
printf 'roadmap-tables self-test passed\n'
