#!/usr/bin/env bash
# Pins that scripts/check-user-visible-literals.sh CAN fail (task 127). A checker that has only
# ever been seen to pass has not been seen to check.
#
# Each row names the mistake it catches. The ones the brief asked for by name:
#   - a sweep that reaches only screens/ (B-1's shape, by directory): the shell and widgets rows;
#   - a sweep keyed on the sink call (`text(`) rather than on the literal: the helper row
#     (`widgets::empty_state("...")`) and the variable row (`let s = "..."; text(s)`);
#   - a silent check (one that never consults the list): the same glyph with and without its row;
#   - a check that reads nothing: the count, and the deaths on an empty or missing tree.
set -uo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" 2>/dev/null && pwd -P) ||
    { printf 'user-visible-literals self-test: cannot determine script directory\n' >&2; exit 2; }
checker="$script_dir/check-user-visible-literals.sh"
[[ -f "$checker" ]] || { printf 'user-visible-literals self-test: no checker at %s\n' "$checker" >&2; exit 2; }

work=$(mktemp -d "${TMPDIR:-/tmp}/check-user-visible-literals-self-test.XXXXXX") || exit 2
trap 'rm -rf -- "$work"' EXIT
fail=0
T=$'\t'

expect() { # expect <ok|fail|die> <label> <root> <exempt-file>
    local want=$1 label=$2 root=$3 list=$4
    bash "$checker" --root "$root" --exempt "$list" >"$work/out" 2>&1
    local rc=$? got
    case $rc in 0) got=ok ;; 1) got=fail ;; *) got=die ;; esac
    if [[ "$got" == "$want" ]]; then printf 'ok    %s\n' "$label"
    else printf 'WRONG %s: wanted %s, got %s (exit %s)\n%s\n' "$label" "$want" "$got" "$rc" "$(cat "$work/out")"; fail=1; fi
}
says() { # says <fixed substring> <label>: the last run's output must contain it
    if grep -qF -- "$1" "$work/out"; then printf 'ok    %s\n' "$2"
    else printf 'WRONG %s: output lacked %s\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1; fi
}
lacks() { # lacks <fixed substring> <label>
    if grep -qF -- "$1" "$work/out"; then printf 'WRONG %s: output had %s\n%s\n' "$2" "$1" "$(cat "$work/out")"; fail=1
    else printf 'ok    %s\n' "$2"; fi
}

# mkroot <name>: the three directories, each with a file that holds no literal.
mkroot() {
    local d
    rm -rf "${work:?}/$1"
    for d in screens shell widgets; do
        mkdir -p "$work/$1/crates/app/src/$d"
        printf 'pub fn nothing() {}\n' >"$work/$1/crates/app/src/$d/mod.rs"
    done
}
put() { cat >"$work/$1/crates/app/src/$2/$3"; } # put <root> <dir> <file> < source
# list <name> <row>... : an exemption list. A row is STATUS|FILE|LITERAL|REASON.
list() {
    local name=$1 r; shift
    { printf '# fixture\n'; for r in "$@"; do printf '%s\n' "${r//|/$T}"; done; } >"$work/$name.exempt"
}
glyph='EXEMPT|*|✕|close glyph'
rel() { printf 'crates/app/src/%s' "$1"; }

# ---- a clean tree, and the denominator ------------------------------------------------------
mkroot clean
put clean screens a.rs <<'RS'
pub fn a() { text("✕"); }
RS
put clean shell a.rs <<'RS'
pub fn a() { text("●"); }
RS
put clean widgets a.rs <<'RS'
pub const SCROLL_ID: &str = "mk1-scroll";
pub fn a() { text("·"); }
RS
list clean 'EXEMPT|*|✕|close glyph' 'EXEMPT|*|●|status dot' 'EXEMPT|*|·|separator'
expect ok "a tree of exempt glyphs and a widget id passes" "$work/clean" "$work/clean.exempt"
says "4 literals scanned in 6 files: 1 widget ids, 3 exempt, 0 known defects, 0 prose (3 list entries" "…and reports the denominator (a check that read nothing must not look like a pass)"

# ---- prose in each of the three directories: a sweep that reaches only one is B-1 -----------
for dir in screens shell widgets; do
    mkroot "p-$dir"
    put "p-$dir" "$dir" a.rs <<'RS'
pub fn a() {
    text("Save all changes");
}
RS
    list "p-$dir"
    expect fail "prose planted in $dir/ is named" "$work/p-$dir" "$work/p-$dir.exempt"
    says "$(rel "$dir")/a.rs:2: prose literal not in the exemption list: \"Save all changes\"" "…naming the file, the line and the literal"
done

# ---- a literal reaching a sink through a helper, or through a variable ---------------------------
mkroot helper
put helper screens a.rs <<'RS'
pub fn a(app: &App) -> Element<Message> {
    widgets::empty_state("No routes yet")
}
RS
list helper
expect fail "a literal handed to a helper (the empty_state shape) is named: the row that fails if the check is keyed on text( and not on the literal" "$work/helper" "$work/helper.exempt"
says "\"No routes yet\"" "…and it is the literal that is named"

mkroot helper2
put helper2 widgets mod.rs <<'RS'
pub fn banner<'a>(msg: &'a str) -> Element<'a, Message> { text(msg).into() }
RS
put helper2 shell top.rs <<'RS'
pub fn view() { widgets::banner("Something failed"); }
RS
list helper2
expect fail "a helper defined in widgets/ and called from shell/ is caught at the call" "$work/helper2" "$work/helper2.exempt"
says "$(rel shell)/top.rs:1: prose literal not in the exemption list: \"Something failed\"" "…at the caller's file and line"

mkroot viavar
put viavar screens a.rs <<'RS'
pub fn a() {
    let label = "Loading";
    text(label);
}
RS
list viavar
expect fail "a literal that reaches text() through a variable is caught: no data flow is needed" "$work/viavar" "$work/viavar.exempt"
says "a.rs:2:" "…where it is written"

mkroot concat
put concat screens a.rs <<'RS'
pub fn a(parts: Vec<String>) -> String { parts.join(" · ") + " active" }
RS
list concat 'EXEMPT|*| · |separator'
expect fail "a prose tail concatenated onto a list (the defect this sweep found in the rule editor) is caught" "$work/concat" "$work/concat.exempt"
says "\" active\"" "…the word is named"

mkroot fmt
put fmt shell a.rs <<'RS'
pub fn a(n: usize) -> String { format!("{} items selected", n) }
RS
list fmt
expect fail "prose inside a format string is caught (only the format string is read, the arguments are not)" "$work/fmt" "$work/fmt.exempt"

# ---- the list is consulted, not ignored ---------------------------------------------------------
mkroot consulted
put consulted screens a.rs <<'RS'
pub fn a() { text("✕"); }
RS
list consulted
expect fail "the same glyph with NO row fails: the list is consulted and the check is not silent" "$work/consulted" "$work/consulted.exempt"
list consulted "$glyph"
expect ok "…and with its row it passes" "$work/consulted" "$work/consulted.exempt"

mkroot scoped
put scoped screens a.rs <<'RS'
pub fn a() { text("Any"); }
RS
put scoped screens b.rs <<'RS'
pub fn b() { text("Any"); }
RS
list scoped "EXEMPT|$(rel screens/a.rs)|Any|compared, not drawn, in a.rs only"
expect fail "a row scoped to one file does not exempt the same literal in another" "$work/scoped" "$work/scoped.exempt"
says "$(rel screens)/b.rs:1:" "…and it is b.rs that is named"
lacks "$(rel screens)/a.rs:1:" "…and a.rs is not"

mkroot known
put known screens a.rs <<'RS'
pub fn a() { text(" active"); }
RS
list known "DEFECT|$(rel screens/a.rs)| active|prose awaiting a ruling"
expect ok "a DEFECT row passes the gate" "$work/known" "$work/known.exempt"
says "a.rs:1: KNOWN DEFECT (waits for a ruling): \" active\" -- prose awaiting a ruling" "…but is named on every run, with its reason"
says "0 exempt, 1 known defects, 0 prose" "…and is counted as a defect, never as an exemption"

# ---- the list's own rules ------------------------------------------------------------------------
mkroot rules
put rules screens a.rs <<'RS'
pub fn a() { text("✕"); }
RS
list rules 'EXEMPT|*|✕|'
expect fail "a row with no reason fails: a blanket allow is what the list exists to prevent" "$work/rules" "$work/rules.exempt"
says "rules.exempt:2:" "…naming the list line"
list rules 'MAYBE|*|✕|because'
expect fail "an unknown status fails" "$work/rules" "$work/rules.exempt"
list rules 'EXEMPT|*|✕'
expect fail "a row with three fields fails" "$work/rules" "$work/rules.exempt"
list rules "$glyph" "$glyph"
expect fail "two rows for the same file and literal fail" "$work/rules" "$work/rules.exempt"
list rules "$glyph" 'EXEMPT|*|✓|check mark'
expect fail "a row that matches no literal is stale and fails: the list may not outlive the code" "$work/rules" "$work/rules.exempt"
says "stale entry, it matches no literal" "…and says so"
mkroot empty-lit
put empty-lit screens a.rs <<'RS'
pub fn a() { text(""); }
RS
list empty-lit 'EXEMPT|*|<EMPTY>|renders nothing'
expect ok "the empty string is written <EMPTY> in the list" "$work/empty-lit" "$work/empty-lit.exempt"

# ---- a check that reads nothing must die ---------------------------------------------------------
mkroot nolit
list nolit
expect die "a tree with three directories and no literal at all is a death, not a pass" "$work/nolit" "$work/nolit.exempt"
says "read no literal" "…and says why"
mkroot nodir
rm -rf "$work/nodir/crates/app/src/shell"
list nodir
expect die "a missing directory is a death" "$work/nodir" "$work/nodir.exempt"
says "not a readable directory" "…and names it"
mkroot nofiles
rm -f "$work/nofiles/crates/app/src/widgets/mod.rs"
list nofiles
expect die "a directory with no .rs file is a death" "$work/nofiles" "$work/nofiles.exempt"
says "no .rs files under" "…and says so"
bash "$checker" --root "$work/clean" --exempt "$work/no-such-list" >"$work/out" 2>&1; rc=$?
if (( rc == 2 )); then printf 'ok    an unreadable exemption list is a death (exit 2)\n'; else printf 'WRONG an unreadable list: exit %s\n' "$rc"; fail=1; fi
says "cannot read the exemption list" "…and says so"

# ---- the lexer: what is and is not a literal -----------------------------------------------------
mkroot lex
put lex screens a.rs <<'RS'
// text("in a line comment");
/* text("in a block comment"); /* nested */ text("still in it"); */
/// text("in a doc comment");
pub fn a<'a>(x: &'a str) -> char { let q = '"'; let e = '\''; let u = '\u{24D8}'; q }
pub fn b() { let url = "http://not-a-comment"; let quote = "say \"hi\" twice"; }
RS
list lex 'EXEMPT|*|http://not-a-comment|a URL' 'EXEMPT|*|say \"hi\" twice|quoted'
expect ok "comments, a char literal holding a quote, a lifetime and // inside a string do not confuse it" "$work/lex" "$work/lex.exempt"
says "2 literals scanned" "…and exactly the two real literals were read"

mkroot cfgtest
put cfgtest screens a.rs <<'RS'
pub fn a() { text("✕"); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t() { assert_eq!(text("in a test module {with braces}"), "x"); let c = '}'; }
}

pub fn after() { text("After the tests"); }
RS
list cfgtest "$glyph"
expect fail "a literal AFTER a #[cfg(test)] module is scanned" "$work/cfgtest" "$work/cfgtest.exempt"
says "a.rs:10: prose literal not in the exemption list: \"After the tests\"" "…and it is the only one named"
lacks "in a test module" "…the literal inside the test module is not"

mkroot cfgdecl
put cfgdecl screens a.rs <<'RS'
#[cfg(test)]
mod tests;

pub fn a() { text("Not a test"); }
RS
list cfgdecl
expect fail "an out-of-line #[cfg(test)] mod x; ends at its semicolon and does not swallow what follows" "$work/cfgdecl" "$work/cfgdecl.exempt"
says "\"Not a test\"" "…so the next literal is read"

mkroot testfile
put testfile screens tests.rs <<'RS'
pub fn t() { text("a test file is not the application"); }
RS
list testfile
expect die "a file named tests.rs is skipped (so this tree reads no literal at all)" "$work/testfile" "$work/testfile.exempt"

mkroot ids
put ids screens a.rs <<'RS'
pub const SCROLLABLE_ID: &str = "mk023-thing";
pub(crate) const NOTE_ID: &'static str = "mk120-note";
pub const GREETING: &str = "Hello";
RS
list ids
expect fail "a const whose name ends ID is a widget id; another const is not" "$work/ids" "$work/ids.exempt"
says "\"Hello\"" "…only the greeting is named"
lacks "mk023-thing" "…and the ids are not"

mkroot raw
put raw screens a.rs <<'RS'
pub fn a() { let s = r"a raw string"; }
RS
list raw
expect die "a raw string is refused, not misread" "$work/raw" "$work/raw.exempt"
says "raw string literal" "…and says so"

mkroot open
put open screens a.rs <<'RS'
pub fn a() { let s = "never closed; }
RS
list open
expect die "a string the lexer cannot close is a death, not a guess" "$work/open" "$work/open.exempt"
says "unterminated string literal" "…and says where it began"

mkroot multi
put multi screens a.rs <<'RS'
pub fn a() {
    let s = "first line
        second line";
    let t = "after";
}
RS
list multi
expect fail "a literal that spans lines is one literal, and the next one is on its own line" "$work/multi" "$work/multi.exempt"
says "a.rs:4: prose literal not in the exemption list: \"after\"" "…the line count survived the multi-line literal"

# ---- the real repository, and the gate wiring -----------------------------------------------------
bash "$checker" >"$work/out" 2>&1; rc=$?
if (( rc == 0 )); then printf 'ok    the application'"'"'s own screens/, shell/ and widgets/ pass\n'; else printf 'WRONG the real tree: exit %s\n%s\n' "$rc" "$(cat "$work/out")"; fail=1; fi
grep -qE 'check-user-visible-literals: [1-9][0-9]* literals scanned in [1-9][0-9]* files' "$work/out" &&
    printf 'ok    …and it read literals (%s)\n' "$(grep -oE '[0-9]+ literals scanned in [0-9]+ files' "$work/out")" ||
    { printf 'WRONG the real run read no literals\n'; fail=1; }
if grep -qF 'scripts/check-user-visible-literals.sh' "$script_dir/check-release-gates.sh" &&
   grep -qF 'scripts/check-user-visible-literals-self-test.sh' "$script_dir/check-release-gates.sh"; then
    printf 'ok    the canonical gate runs the check and its self-test\n'
else printf 'WRONG the canonical gate does not run the check and its self-test\n'; fail=1; fi

if (( fail )); then printf 'user-visible-literals self-test FAILED\n'; exit 1; fi
printf 'user-visible-literals self-test passed\n'
