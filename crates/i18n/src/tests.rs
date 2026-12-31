//! D-111 — no interface string may contain a run of two or more spaces.
//!
//! Boundary decision: single-responsibility — one rule about the shape of the
//! text in the translation tables, kept apart from the tables themselves so
//! that it can read their source without being part of it.
//!
//! The rule exists because a string literal continued onto the next source
//! line *without* a trailing `\` keeps the next line's indentation as text.
//! Four hint strings shipped that way (en ×3, ja ×1) and were found only
//! because the gap grew large enough to see at 200 %. `Locale::t` cannot be
//! enumerated (there is no list of every `Key`), so the test reads each
//! locale's table source (one per `Locale`, by an exhaustive `match`, D-114) and decodes every string literal the way rustc does.
//!
//! A run of spaces somebody *wants* names itself with the escape `\u{20}`:
//! `"a \u{20}b"` is two spaces on screen and passes; `"a  b"` does not.

use super::Locale;

/// The source of `locale`'s table.
///
/// D-114: an **exhaustive** `match` on purpose. A new `Locale` variant is a compile
/// error here until somebody names its file, so a third table can never go unread
/// while this test keeps saying `ok`. Do not add a `_ =>` arm.
fn table_source(locale: Locale) -> &'static str {
    match locale {
        Locale::En => include_str!("en.rs"),
        Locale::Ja => include_str!("ja.rs"),
    }
}
const KEYS_SRC: &str = include_str!("keys.rs");

/// One decoded string literal and the 1-based source line it starts on.
#[derive(Debug)]
struct Literal {
    line: usize,
    /// The text as rustc would produce it, except that a space written as
    /// `\u{20}` is kept as `\u{0}` — a named space is not part of any run.
    text: String,
}

/// Decode every string literal in `src`. Comments are skipped; `\` before a
/// newline swallows the newline and the next line's leading whitespace
/// (rustc's rule), which is what makes a *correct* continuation invisible.
fn literals(src: &str) -> Vec<Literal> {
    let chars: Vec<char> = src.chars().collect();
    let (mut i, mut line) = (0, 1);
    let mut out = Vec::new();
    while i < chars.len() {
        match chars[i] {
            '\n' => {
                line += 1;
                i += 1;
            }
            '/' if chars.get(i + 1) == Some(&'/') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '"' => {
                let start = line;
                let mut text = String::new();
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' {
                        i += 1;
                        match chars[i] {
                            '\n' => {
                                line += 1;
                                i += 1;
                                while i < chars.len() && chars[i].is_whitespace() {
                                    if chars[i] == '\n' {
                                        line += 1;
                                    }
                                    i += 1;
                                }
                            }
                            'u' => {
                                let end = i + chars[i..].iter().position(|&c| c == '}').unwrap();
                                let hex: String = chars[i + 2..end].iter().collect();
                                let c =
                                    char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap();
                                text.push(if c == ' ' { '\u{0}' } else { c });
                                i = end + 1;
                            }
                            'n' => {
                                text.push('\n');
                                i += 1;
                            }
                            other => {
                                text.push(other); // \" and \\
                                i += 1;
                            }
                        }
                    } else {
                        if chars[i] == '\n' {
                            line += 1;
                        }
                        text.push(chars[i]);
                        i += 1;
                    }
                }
                i += 1;
                out.push(Literal { line: start, text });
            }
            _ => i += 1,
        }
    }
    out
}

/// Literals containing two or more spaces in a row, as `line: "text"`.
fn runs_of_spaces(src: &str) -> Vec<String> {
    literals(src)
        .into_iter()
        .filter(|l| l.text.contains("  "))
        .map(|l| format!("line {}: {:?}", l.line, l.text))
        .collect()
}

/// How many entries `Key` has, counted from its declaration.
fn key_count() -> usize {
    KEYS_SRC
        .lines()
        .map(str::trim)
        .filter(|l| {
            let name = l.split(',').next().unwrap_or("");
            l.contains(',')
                && name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && name.chars().all(|c| c.is_ascii_alphanumeric())
        })
        .count()
}

#[test]
fn no_interface_string_has_a_run_of_two_spaces() {
    let keys = key_count();
    let tables: Vec<(Locale, &str)> = Locale::all()
        .iter()
        .map(|&l| (l, table_source(l)))
        .collect();
    // The mapping must not quietly return one file for two locales.
    assert_eq!(tables.len(), Locale::all().len());
    for (i, (a, src_a)) in tables.iter().enumerate() {
        for (b, src_b) in &tables[i + 1..] {
            assert_ne!(src_a, src_b, "{a} and {b} map to the same table file");
        }
    }
    for (locale, src) in tables {
        let scanned = literals(src).len();
        // A scan of an empty or partial table passes for the wrong reason:
        // there must be exactly one literal per key, and the keys must be there.
        assert!(
            keys > 400,
            "{locale}: only {keys} keys counted — the key list was not read"
        );
        assert_eq!(
            scanned, keys,
            "{locale}: {scanned} literals scanned for {keys} keys — the scan is not walking the whole table"
        );
        println!("D-111 scan: {locale} — {scanned} strings, {keys} keys");
        let bad = runs_of_spaces(src);
        assert!(
            bad.is_empty(),
            "{locale}: interface strings with a run of two or more spaces \
             (a line continued without `\\` keeps its indentation as text; \
             a deliberate run is written with `\\u{{20}}`):\n{}",
            bad.join("\n")
        );
    }
}

#[test]
fn the_scanner_sees_what_it_is_for() {
    // The bug: a literal broken across lines without `\`.
    let broken = "x => \"one two,\n            three\"";
    assert_eq!(
        runs_of_spaces(broken).len(),
        1,
        "a raw newline keeps its indentation too"
    );
    // The bug as it actually shipped: the continuation's indentation on one line.
    let shipped = "x => \"Contains,              EndsWith\"";
    assert_eq!(runs_of_spaces(shipped).len(), 1);
    // A correct continuation: rustc drops the newline and the indentation.
    let fine = "x => \"Contains, \\\n            EndsWith\"";
    assert_eq!(literals(fine)[0].text, "Contains, EndsWith");
    assert!(runs_of_spaces(fine).is_empty());
    // Plain double space fails; a named one does not; comments are not strings.
    assert_eq!(runs_of_spaces("x => \"a  b\"").len(), 1);
    assert!(runs_of_spaces("x => \"a \\u{20}b\"").is_empty());
    assert!(runs_of_spaces("// \"a  b\"\nx => \"ab\"").is_empty());
    // A quote escaped inside a literal does not end it.
    assert_eq!(literals("\"a\\\"  b\"").len(), 1);
}
