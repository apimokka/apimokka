# Task 125 — an escape with no user, and a table nobody reads

**RFC:** MK-056. **Written:** 2027-01-01, architect. **Cycle:** C8, after 124.
Register: **D-113** (the ruling you asked me for), **D-114** (the boundary you named yourselves).
Source only, both in `crates/i18n`. Small, and deliberately the whole of it: everything else in the
register is after-M6, held by ruling, or the owner's.

## 1. D-113 — none of the three escaped runs is deliberate

You asked, and the answer is no, for all three.

- **`en.rs:99`** — *"… → 200␣␣(recommended starting point)"*. Two spaces before an opening
  parenthesis is a typo under any convention, and the same sentence's em-dash segments use single
  spaces.
- **`en.rs:393` and `ja.rs:375`** — *"Command palette␣␣⌘K · Ctrl+K"*. Two spaces before the
  shortcut, while the same string uses single spaces around `·`; and the identical double space is
  in the Japanese string, where spacing conventions differ and where you yourselves changed `。 ` to
  `。` for exactly that reason. A double space that survived translation unchanged came from a copy,
  not from typographic judgement. If a wider gap before a key binding is ever wanted, that is a
  layout concern and not two spaces inside a translated string.

**Drop all three `\u{20}` and the extra space with them.** The rendered text changes by one space in
each — that is the point of the change, not a side effect. Nothing pins it: I checked, and the only
other mentions of those strings in the tree are a comment and a module doc.

**The escape itself stays, and it does not become an untested feature.** Its coverage is already a
fixture, not a real string — `tests.rs:170`, `assert!(runs_of_spaces("x => \"a \\u{20}b\"").is_empty())`
— so after this it is a mechanism available for a future deliberate run and claimed by nothing,
which is the cleanest state it could be in. Keep that row.

## 2. D-114 — the scan reads two file names

`EN_SRC` and `JA_SRC` are two `include_str!` constants. A third locale would add several hundred
unscanned strings and **the test would keep saying `ok`**, having never read them.

**Anchor it on `Locale`, not on the directory.** `Locale` is a two-variant enum and `Locale::all()`
already exists (`lib.rs:21`). A test that maps each variant to its source through an **exhaustive
`match`** turns a new locale into a **compile error** until someone names its file — which is better
than any runtime assertion, because it cannot be satisfied by a test that runs and passes. Assert
also that the number of tables scanned equals `Locale::all().len()`, so the mapping cannot quietly
return the same file twice.

**The escape, and I mean it:** if an exhaustive match cannot be written where the test lives, read
the table files from the directory instead and say in the write-up why the compile-time form was not
available. Do not leave it as two constants with a comment.

## Evidence plan

Unit level; the gate covers it. For D-113, state that the three strings' rendered text is now what
you intend and that the scan passes with no `\u{20}` left in either table. For D-114, state **which
failure a new locale produces** — compile error or assertion — and show it: add a third variant
locally, observe the failure, remove it, and quote what you saw.

## Not in this task

Nothing else. If you find something while in there, report it; do not fold it in.
