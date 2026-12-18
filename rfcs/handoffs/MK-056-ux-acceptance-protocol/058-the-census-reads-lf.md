# Task 058 — the census reads LF, and Windows CI goes green

**RFC:** MK-056 (L1, cross-platform CI). **Written:** 2026-12-19, architect.
**Why it exists:** **Windows CI has been red since 2026-12-05** — twenty-five
consecutive runs — and no one looked. Linux and macOS pass on both toolchains.

## 1. The defect

`windows-latest` fails one test on both stable and 1.91:

```
app::tests_headless::typing::unapplied::the_predicate_has_one_definition_and_no_operation_is_keyed_to_an_identity
called `Option::unwrap()` on a `None` value
559 passed; 1 failed
```

`crates/app/src/app/headless_unapplied.rs:274`:

```rust
let enum_text = &app[start..start + app[start..].find("\n}\n").unwrap()];
```

`app` is `include_str!("../app.rs")`. **On a Windows checkout the file holds
CRLF**, so the text contains `\r\n}\r\n`, `find("\n}\n")` is `None`, and the
census panics. Nothing is wrong with the product: this is a source-text census
reading its own source with a Unix assumption.

Introduced by task 054 (`68f77c6`, 2026-12-05), which created this file; the
run on the next commit (`f033cd1`) was the first red one.

## 2. The same assumption, second site

`crates/app/src/app/rejection_text_tests.rs:242` splits on `"\n}"`. That one
**survives** CRLF — `\r\n}` still contains `\n}`, and the stray `\r` is removed
by the `str::trim` two lines later — so it is not failing today. It is the same
assumption and it is one edit away from failing. `crates/app/src/widgets/tests.rs`
matches no newlines and is fine.

## 3. The fix — both halves, and they do different jobs

**a. `.gitattributes` at the repository root** (there is none today):

```
* text=auto eol=lf
```

This keeps every working tree LF, Windows runners included, and `eol=lf`
overrides a contributor's `core.autocrlf`. It also protects the shell gates and
the diffs, not only these tests.

**b. Normalize at the two census sites that match newlines.** Read through a
`.replace("\r\n", "\n")` in `headless_unapplied.rs:273` and
`rejection_text_tests.rs:240`. Do **not** add a shared helper across modules for
two call sites.

Both, because they answer different questions: (a) makes the checkout canonical,
(b) makes the test independent of the checkout. A census that silently depends
on a repository configuration file is exactly the invisible coupling this
project avoids elsewhere.

**c. Replace the bare `.unwrap()`** with an `.expect()` naming the cause, in the
idiom of its neighbour `.expect("the enum")` — so the next newline failure reads
as a sentence instead of as `None`.

## 4. What is explicitly not in scope

- **Do not weaken the census.** Its job (D-51: `TransientOperation` is not keyed
  to a field type) stays exactly as it is.
- **Do not touch `ci.yml`.** The workflow is correct; it was reporting a real
  break in our test code.
- **No `cfg(windows)` branches.** The tests must pass on all three platforms
  with one code path.

## 5. Evidence I will check

1. `bash scripts/check-release-gates.sh` green locally (Linux).
2. **A CRLF rehearsal on Linux**, which is what makes this reviewable without a
   Windows machine: in a scratch copy outside the repository, convert the three
   `include_str!` targets to CRLF, run the two affected tests, and show them
   passing. State the command you used.
3. The pushed commit's CI run **green on all six legs**, quoted by run id.

Do not report this complete on a local gate alone: the whole point of the task
is the leg that only CI can run.
