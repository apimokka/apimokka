#!/usr/bin/env bash
# No unexplained user-visible English in the application's view code (task 127).
#
# MK-056's preparation gate, item (b): "a recorded, repeatable sweep of user-visible
# literals in screens/, shell/, and widgets/ ... platform or protocol notation is
# exempt, prose is not." The record was made on 2026-08-04 and nothing repeated it, so
# every string written since was unchecked. This is the repeatable half.
#
# Usage:
#     bash scripts/check-user-visible-literals.sh
#     bash scripts/check-user-visible-literals.sh --root DIR --exempt FILE   (the self-test)
#
# What it reads: every `.rs` file under crates/app/src/{screens,shell,widgets}, except
# files named tests.rs and except an item marked #[cfg(test)] (a module, a fn, a use).
# Every string literal in the rest, outside comments, is one of:
#
#   - a widget id:  `const SOMETHING_ID: &str = "..."` -- the one syntactic class, because
#     an id is declared, never rendered, and there are twenty of them;
#   - an entry in scripts/user-visible-literals.exempt -- one row per literal with its
#     STATUS, FILE, the LITERAL exactly as written between the quotes, and a REASON;
#   - prose. The check fails, naming file, line and the literal.
#
# STATUS is EXEMPT (notation, a glyph, a format string of placeholders and punctuation:
# nothing a translator could translate) or DEFECT (prose that is known and recorded, and
# waits for a ruling). A DEFECT passes the gate and is named on every run, so it cannot
# hide in the count. FILE is a path relative to the root, or `*` for any file.
# An entry that matches no literal is stale and fails: the list may not outlive the code.
#
# Why every literal and not "the literals that reach a sink". The August sweep was keyed on
# the file and missed four literals that reached users through `widgets::empty_state(...)`
# (review finding B-1). A sink list fixes that only for the helpers somebody thought of, and
# a literal that reaches `text(...)` through a variable (`let count = a + " active"; text(count)`)
# cannot be followed by a sweep at all. Reading every literal needs no sink list and cannot
# miss a helper. The helpers that take a string and render it were inventoried from the source
# on 2026-01-02 (widgets::{empty_state, severity_badge, primary_btn, secondary_btn, ghost_btn,
# danger_btn, icon_btn, field, info_hint, field_row}, top_bar::{chip, action_btn},
# welcome::pipeline_step, rule_editor::{section_head, card, mode_tab}) and are covered by the
# same rule, not by a list.
#
# What it cannot see, named so it is not implied:
#   - strings that are not literals: `format!("{}", x)` checks the format string only, not
#     x; a String built in app/, regions.rs or the model and passed in; text read from disk;
#   - `concat!`, `include_str!`, `stringify!` and raw strings (r"..." -- the check dies on
#     one rather than misread it);
#   - literals outside the three directories (crates/app/src/app/, regions.rs, accelerator.rs,
#     the model and i18n crates: the last is D-111's test);
#   - whether a glyph is understood (a glyph is exempt; that it means something to a
#     Japanese participant is a question for a sitting);
#   - the comparison side: an exempt `"Any"` is exempt because it is compared, not drawn --
#     the check cannot tell a comparison from a display, the reason column says which.
#
# A check that cannot see its subject must not report ok (task 105): a missing directory,
# a directory with no sources, an unreadable list, a string the lexer cannot close and a
# scan that reads no literal are each a death (exit 2). The success line carries the
# denominator.
set -uo pipefail
LC_ALL=C
export LC_ALL

die() { printf 'check-user-visible-literals: %s\n' "$1" >&2; exit 2; }

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) ||
    die "cannot determine the script directory"
root=$(cd -- "$script_dir/.." 2>/dev/null && pwd -P) || die "cannot determine the repository root"
exempt="$script_dir/user-visible-literals.exempt"

while (( $# > 0 )); do
    case $1 in
        --root)   (( $# >= 2 )) || die "--root needs a directory"; root=$2; shift 2 ;;
        --exempt) (( $# >= 2 )) || die "--exempt needs a file"; exempt=$2; shift 2 ;;
        *) die "unknown argument: $1 (usage: [--root DIR] [--exempt FILE])" ;;
    esac
done

for utility in awk find sort; do
    command -v "$utility" >/dev/null 2>&1 || die "required utility not found: $utility"
done
[[ -f "$exempt" && -r "$exempt" ]] || die "cannot read the exemption list: $exempt"

files=()
for dir in screens shell widgets; do
    path="$root/crates/app/src/$dir"
    [[ -d "$path" && -r "$path" ]] || die "not a readable directory: $path (a sweep of nothing passes by vacuity)"
    mapfile -t found < <(find "$path" -name '*.rs' ! -name tests.rs 2>/dev/null | sort)
    (( ${#found[@]} > 0 )) || die "no .rs files under $path"
    files+=("${found[@]}")
done

awk -v exempt="$exempt" -v root="$root/" '
function trim(x) { sub(/^[ \t]+/, "", x); sub(/[ \t]+$/, "", x); return x }
function isident(ch) { return ch ~ /^[A-Za-z0-9_]$/ }
function fail(msg) { print msg > "/dev/stderr"; bad++ }

# One literal has been read: decide what it is.
function record(file, line, lit, prefix,   k1, k2, key) {
    scanned++
    if (prefix ~ /(^|[ \t])const[ \t]+[A-Z0-9_]*ID[ \t]*:[ \t]*&([^ \t]+[ \t]+)?str[ \t]*=[ \t]*$/) { ids++; return }
    k1 = file SUBSEP lit; k2 = "*" SUBSEP lit
    if (k1 in status) key = k1; else if (k2 in status) key = k2; else key = ""
    if (key == "") {
        fail(sprintf("%s:%d: prose literal not in the exemption list: \"%s\"", file, line, lit))
        prose++
        return
    }
    used[key]++
    if (status[key] == "DEFECT") {
        defects++
        defect_lines[defects] = sprintf("%s:%d: KNOWN DEFECT (waits for a ruling): \"%s\" -- %s", file, line, substr(lit, 1, 60) (length(lit) > 60 ? "..." : ""), reason[key])
    } else exempted++
}

function end_file() {
    if (instr) { fail(sprintf("%s: unterminated string literal starting at line %d (the lexer lost its place)", curfile, litline)); lexerr++ }
    instr = 0; inblock = 0; pend = 0; skipping = 0; depth = 0
}

BEGIN {
    SQ = sprintf("%c", 39)
    FS = "\n"
    while ((getline row < exempt) > 0) {
        exline++
        if (row ~ /^[ \t]*(#|$)/) continue
        n = split(row, f, "\t")
        if (n != 4) { fail(sprintf("%s:%d: an entry has 4 tab-separated fields (STATUS FILE LITERAL REASON), this has %d", exempt, exline, n)); continue }
        st = f[1]; fl = f[2]; lt = f[3]; rs = trim(f[4])
        if (st != "EXEMPT" && st != "DEFECT") { fail(sprintf("%s:%d: unknown status \"%s\" (EXEMPT or DEFECT)", exempt, exline, st)); continue }
        if (fl == "" || lt == "") { fail(sprintf("%s:%d: an entry needs a FILE (or *) and a LITERAL (<EMPTY> for the empty string)", exempt, exline)); continue }
        if (rs == "") { fail(sprintf("%s:%d: an entry needs a REASON: a blanket allow is what this list exists to prevent", exempt, exline)); continue }
        if (lt == "<EMPTY>") lt = ""
        key = fl SUBSEP lt
        if (key in status) { fail(sprintf("%s:%d: a second entry for the same file and literal (first at line %d)", exempt, exline, entline[key])); continue }
        status[key] = st; reason[key] = rs; entline[key] = exline; entfile[key] = fl; entlit[key] = lt
        entries++
    }
    close(exempt)
}

FNR == 1 { if (curfile != "") end_file(); curfile = substr(FILENAME, length(root) + 1); nfiles++ }

{
    line = $0; n = length(line); i = 1
    if (instr) { lit = lit "\\n" }
    while (i <= n) {
        c = substr(line, i, 1)
        if (inblock > 0) {
            two = substr(line, i, 2)
            if (two == "*/") { inblock--; i += 2 } else if (two == "/*") { inblock++; i += 2 } else i++
            continue
        }
        if (instr) {
            if (c == "\\") { lit = lit substr(line, i, 2); i += 2; continue }
            if (c == "\"") {
                instr = 0
                if (!skipping) record(curfile, litline, lit, litprefix)
                i++; continue
            }
            if (c == "\t") lit = lit "\\t"; else lit = lit c
            i++; continue
        }
        two = substr(line, i, 2)
        if (two == "//") break
        if (two == "/*") { inblock++; i += 2; continue }
        if (c == SQ) {
            if (substr(line, i + 1, 1) == "\\") {
                k = i + 3
                while (k <= n && substr(line, k, 1) != SQ) k++
                i = k + 1
            } else if (substr(line, i + 2, 1) == SQ) i += 3
            else i++
            continue
        }
        if (c == "r" && (substr(line, i + 1, 1) == "\"" || substr(line, i + 1, 2) == "#\"" || substr(line, i + 1, 2) == "##") &&
            (i == 1 || !isident(substr(line, i - 1, 1)) || (substr(line, i - 1, 1) == "b" && (i == 2 || !isident(substr(line, i - 2, 1)))))) {
            fail(sprintf("%s:%d: a raw string literal, which this lexer does not read (it refuses rather than misread)", curfile, FNR)); lexerr++
        }
        if (c == "\"") { instr = 1; lit = ""; litline = FNR; litprefix = substr(line, 1, i - 1); i++; continue }
        if (c == "{") {
            if (pend) { pend = 0; skipping = 1; depth = 1 } else if (skipping) depth++
        } else if (c == "}") {
            if (skipping) { depth--; if (depth == 0) skipping = 0 }
        } else if (c == ";") {
            if (pend) pend = 0
        } else if (c == "#" && !skipping && substr(line, i) ~ /^#\[cfg\(test\)\]/) {
            pend = 1; i += 12; continue
        }
        i++
    }
}

END {
    if (curfile != "") end_file()
    for (key in status) if (!(key in used)) {
        fail(sprintf("%s:%d: stale entry, it matches no literal: %s  \"%s\"", exempt, entline[key], entfile[key], substr(entlit[key], 1, 60)))
        stale++
    }
    if (lexerr > 0) exit 2
    if (scanned == 0) { print "check-user-visible-literals: the scan read no literal at all" > "/dev/stderr"; exit 2 }
    for (d = 1; d <= defects; d++) print defect_lines[d]
    if (bad > 0) {
        printf "check-user-visible-literals: %d problem(s): %d prose literal(s), %d stale or malformed list entry(ies)\n", bad, prose, bad - prose > "/dev/stderr"
        exit 1
    }
    printf "check-user-visible-literals: %d literals scanned in %d files: %d widget ids, %d exempt, %d known defects, %d prose (%d list entries, none stale): ok\n", scanned, nfiles, ids, exempted, defects, prose, entries
}
' "${files[@]}"
status=$?
(( status == 0 )) || exit "$status"
