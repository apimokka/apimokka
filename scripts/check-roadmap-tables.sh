#!/usr/bin/env bash
# Every Markdown table row has as many cells as its own table's header (task 113).
#
# Why: GitHub's renderer SILENTLY drops the cells past the header's count and pads
# the ones short of it, so a row with an unescaped `|` inside a cell, or a Severity
# written into the Defect cell, renders as a well-formed table with text missing.
# `ROADMAP.md`'s defect register had four such rows, two of them losing text, found
# by an audit by hand after the same mistake had been made twice in two days. A habit
# that fails twice is a gate.
#
# Usage:
#     bash scripts/check-roadmap-tables.sh            every tracked *.md (git ls-files)
#     bash scripts/check-roadmap-tables.sh FILE...    exactly these files (the self-test)
#
# Rules, and where they are GFM's and where they are this script's:
#   - A table is a header row (a line with an unescaped `|`) followed at once by a
#     delimiter row (`|---|:--:|`). If the two disagree on the number of cells, GFM does
#     not make a table at all, which is also a silent break, so it is reported.
#   - A body row runs until a blank line or a line with no unescaped `|`. (GFM would
#     read a pipe-less line as a one-cell row; the script ends the table there instead,
#     the conservative side: it cannot report a false break on prose after a table.)
#   - `\|` is an escaped pipe and is NOT a separator, including inside a code span,
#     which GFM honours. It is stripped before counting; an UNESCAPED `|` inside a code
#     span still splits the cell (the D-87 case), and is counted.
#   - Lines inside a ``` or ~~~ fence are not tables and are skipped.
#   - One construct where the escape rule may disagree with GitHub: `\\|` (an escaped
#     backslash and then a real separator). It is read here as an escaped backslash
#     followed by a separator, i.e. the `\\` pair is consumed first; cmark-gfm's own
#     handling of that pair was not verified, and no tracked file contains it.
#
# Task 126 (D-rows): in a table whose header has a `Disposition` cell, every row whose
# first cell is a `D-nnn` tag (bold or not) must have a Disposition that BEGINS with one
# of `OPEN` `SCHEDULED` `CLOSED` `HELD` `RULED` `PART`, in backticks, then ` · `. The
# token is the FIRST thing in the cell: a token "somewhere" is the defect this exists to
# end (59 of 68 rows said "closed" somewhere; a scan could not list what was open). It is
# keyed on the header, not on the file: the other tables (the risk tables, the cycle
# tables, the register's own "Closed by" table) carry no state and are not asked for one.
#
# A check that cannot see its subject must not report ok (task 105): an empty file list,
# a file that cannot be read, a missing `git`, a missing `awk`/`grep` and an `awk` that
# fails are each a death (exit 2), not a pass. Each is pinned by the self-test, which
# asserts the exit code AND the reason (task 114, D-102): the no-argument deaths by
# running with no arguments outside a repository and with a PATH holding only some of
# the tools.
set -uo pipefail

die() { printf 'check-roadmap-tables: %s\n' "$1" >&2; exit 2; }

for utility in awk grep; do
    command -v "$utility" >/dev/null 2>&1 || die "required utility not found: $utility"
done

if (( $# > 0 )); then
    files=("$@")
else
    command -v git >/dev/null 2>&1 || die "git not found (give the files as arguments)"
    mapfile -t files < <(git ls-files '*.md')
fi
(( ${#files[@]} > 0 )) || die "no Markdown files to check (an empty list would pass by vacuity)"

total_rows=0 total_tables=0 total_drows=0 failed=0
for file in "${files[@]}"; do
    [[ -f "$file" && -r "$file" ]] || die "cannot read $file"
    out=$(awk -v file="$file" '
        # Number of cells in a row: `\\` and `\|` set aside first, outer pipes dropped.
        function unesc(s) { gsub(/\\\\/, "\001", s); gsub(/\\\|/, "\002", s); return s }
        function has_pipe(s) { return index(unesc(s), "|") > 0 }
        function cells(s,   t, n) {
            t = unesc(s)
            sub(/^[ \t]+/, "", t); sub(/[ \t]+$/, "", t)
            if (substr(t, 1, 1) == "|") t = substr(t, 2)
            if (substr(t, length(t), 1) == "|") t = substr(t, 1, length(t) - 1)
            n = gsub(/\|/, "|", t)
            return n + 1
        }
        function trim(x) { sub(/^[ \t]+/, "", x); sub(/[ \t]+$/, "", x); return x }
        # The k-th cell of a row, trimmed (same escape handling as cells()).
        function cell(s, k,   t, a) {
            t = trim(unesc(s))
            if (substr(t, 1, 1) == "|") t = substr(t, 2)
            if (substr(t, length(t), 1) == "|") t = substr(t, 1, length(t) - 1)
            split(t, a, "|")
            return trim(a[k])
        }
        # Which cell of this header row is named Disposition (0: none).
        function disp_col(s,   n, k, c) {
            n = cells(s)
            for (k = 1; k <= n; k++) {
                c = cell(s, k); gsub(/\*/, "", c)
                if (trim(c) == "Disposition") return k
            }
            return 0
        }
        function is_delim(s) {
            return s ~ /^[ \t]*\|?[ \t]*:?-+:?[ \t]*(\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$/
        }
        BEGIN { fence = 0; intable = 0; prev = ""; bad = 0; rows = 0; tables = 0; dcol = 0; dseen = 0 }
        /^[ \t]*(```|~~~)/ { fence = !fence; intable = 0; prev = ""; next }
        fence { next }
        {
            if (intable) {
                if ($0 ~ /^[ \t]*$/ || !has_pipe($0)) { intable = 0 }
                else {
                    rows++
                    if (cells($0) != hdr) {
                        printf "%s:%d: %d cells, its header has %d\n", file, NR, cells($0), hdr
                        bad++
                    }
                    if (dcol > 0) {
                        tag = cell($0, 1); gsub(/\*/, "", tag); tag = trim(tag)
                        if (tag ~ /^D-[0-9]+$/) {
                            dseen++
                            if (cell($0, dcol) !~ /^`(OPEN|SCHEDULED|CLOSED|HELD|RULED|PART)` · /) {
                                printf "%s:%d: %s: its Disposition does not begin with one of `OPEN` `SCHEDULED` `CLOSED` `HELD` `RULED` `PART`, in backticks, then \" · \" (the token must be the first thing in the cell)\n", file, NR, tag
                                bad++
                            }
                        }
                    }
                    prev = $0; next
                }
            }
            if (!intable && is_delim($0) && prev != "" && has_pipe(prev) && index($0, "|") > 0) {
                if (cells($0) != cells(prev)) {
                    printf "%s:%d: the delimiter row has %d cells and the header %d, so this is not a table\n", file, NR, cells($0), cells(prev)
                    bad++
                } else { intable = 1; hdr = cells(prev); tables++; dcol = disp_col(prev) }
            }
            prev = $0
        }
        END { printf "COUNTS %d %d %d %d\n", bad, rows, tables, dseen }
    ' "$file") || die "awk failed on $file"
    counts=$(printf '%s\n' "$out" | grep '^COUNTS ')
    printf '%s\n' "$out" | grep -v '^COUNTS ' >&2
    read -r _ bad rows tables dseen <<<"$counts"
    (( failed += bad )); (( total_rows += rows )); (( total_tables += tables )); (( total_drows += dseen ))
done

if (( failed > 0 )); then
    printf 'check-roadmap-tables: %d row(s) that are not well-formed\n' "$failed" >&2
    exit 1
fi
printf 'check-roadmap-tables: %d tables, %d body rows, %d register rows, %d files: ok\n' "$total_tables" "$total_rows" "$total_drows" "${#files[@]}"
