# Dev-team task 056 — the banner says why

**Issued:** 2026-12-07
**Issued by:** programme architect
**Design:** [MK-065](../../accepted/MK-065-the-rejection-speaks-the-users-language.md)
§3, §4 and §6, accepted 2026-12-06. Completes
[MK-064](../../accepted/MK-064-save-reports-unapplied-fields.md) §5 and ends
its interim. Binds [MK-036](../../done/MK-036-content-microcopy.md) (the
error-copy pattern and the validation register) and
[MK-040](../../done/MK-040-audience-modes.md) (the technical line stays raw).
**Closes:** **D-52**.
**Carries:** two items from task 055's review.
**Follows:** [task 055](./055-the-banner-in-the-users-language.md), accepted
2026-12-07 — the channel already speaks the user's language; this task makes it
say something.

---

## 0. Read this first: the architect was wrong about where the identifier is

Task 054's review decided an interim — *"the banner withholds the clause"* —
and MK-064 §5 records it as decided. **It was never implemented, and I then
described the tree to the owner as though it had been.** Checked at `HEAD`
before issuing this task:

- `unapplied_reason` (`app/unapplied_text.rs:92`) returns
  `unapplied.reason.clone()` **first**, and that field is a rejection rendered
  with `to_string()` — set at **seven** producers in
  `app/workspace_session/unapplied.rs` (`:159`, `:253`, `:323`, `:381`, `:419`,
  `:448`, `:464`). The stored-value clause is only the **fallback**, for a
  draft that maps and still disagrees;
- **the seventh is the one in the example below, and it is not even a
  `FieldError`.** The root-settings producer (`:152-159`) carries whichever of
  two strings it got: `map_root_setting`'s `FieldError`, or the
  `parse::<i64>()` failure at `:147` — the standard library's *"invalid digit
  found in string"*. So the banner can show a Rust identifier **or** a Rust
  std message, depending on which character the user typed;
- `unapplied_banner_text` (`:124`) substitutes that into `UnappliedBannerOne`,
  and `unapplied_drawer_line` (`:113`) into the drawer row;
- the existing case
  `the_banner_states_the_save_and_the_field_in_one_sentence_over_a_standing_rejection`
  (`app/headless_unapplied.rs:128`) builds its expected string by substituting
  **`p.technical_detail`** into `{reason}`. The behaviour is not an accident;
  it is pinned.

So after a save with a rejected port, today, every user in either mode reads:

```
EN  Saved. The Port field was not applied — root_value: ValueOutOfRange.
JA  保存しました。「ポート」は適用されていません — root_value: ValueOutOfRange。
```

**That is worse than the defect register says.** D-52 was recorded as an
Expert-mode technical line. It is also the **primary sentence after a save**,
in **Guided** as well, in **both locales**, and in the drawer row beside it.
The register and MK-064 §5 are corrected with this task; the point for you is
that this task is no longer a refinement — it is the fix for the thing a
participant in session 2 will certainly read.

## Evidence plan, stated before the work

| Claim | Level | Why |
|---|---|---|
| Every reachable pair yields its sentence | unit, per pair, both locales | A table's correctness is a table of assertions; pixels say nothing about it |
| No user-visible string contains a Rust identifier | unit, mechanical (§5) | The defect class, stated as a property rather than a list |
| The banner, drawer and field line agree | unit on the composed strings | They are three readings of one state |
| The longest new sentence still fits | extend the existing `Live` case at 880×700 | `the_longest_japanese_banner_fits_the_smallest_window` already exists; the detail grows, so re-measure rather than assume |
| The census catches a swap | mutation, §6 | A guard not shown failing is not a guard |

No new captures. The one existing capture (task 055) is superseded only in its
text; do not re-run the rig for this unless a measurement in §4 fails.

## 1. What to build, in order

1. **`Unapplied.reason` becomes structured.** `Option<String>` holding
   `FieldError::to_string()` is the whole defect in one field. Carry the
   `FieldError` (or the pair the table needs) and render at the edge, in the
   reader's locale — the same move task 055 made for the banner's title.
2. **One table, one selector** (§2), with no wildcard arm on `FieldErrorKind`.
3. **Three consumers read it** (§3): the rejection banner's detail, the save
   banner's sentence, the drawer row. The field's standing line is **not** a
   consumer — it keeps naming the stored value, which is what makes the report
   safe to miss.
4. **The property test** (§5), then the census (§6), then the rule's name (§7).

## 2. The selector, and the table

MK-065 §3 settles it: the sentence is chosen by `(identity, FieldErrorKind)`,
where identity is as narrow as the field — and for root settings the field
string is `root_value` for fourteen settings, so those arms discriminate by
`WorkspaceRootKey`.

Two call paths need the same table:

| Path | What it has |
|---|---|
| live rejection (`app/drafts.rs`, `app.rs:1782`) | a `FieldError` and a `TransientOperation` |
| the save report (`unapplied.rs`) | a `FieldError` and an `UnappliedField` |

Both already carry the root key where it matters, so one small subject enum
with a constructor from each path is enough. **The root numeric path needs
normalising first**: where the text is not an integer at all (`unapplied.rs:147`
and `app.rs:1782`), build the rejection as
`FieldError::new("root_value", FieldErrorKind::InvalidInteger)` so the table
covers it, and **leave the technical line as the standard library's own message**
— task 055 pinned that string and it stays pinned. **Build it; do not match on
`&'static str` field names alone** — a renamed field string would fall silently
into §4d's arm, and silence is the thing this task exists to end.

**The sentences are MK-065 §4**, both locales, drafted. Four of them are
MK-036's own validation register almost verbatim, so they are not new content.
Amend any line you believe is wrong — task 055's Japanese corrections were
right and were taken.

**§4d's arm is not a wildcard.** It is reached only by pairs a walk proves a
user cannot produce. **Walk it and show the walk**: for each `FieldErrorKind`
variant, which GUI path can produce it, or why none can. Three are known to
arrive only through `install_workspace` at admission time
(`DuplicateNodeId`, `DuplicateRuleSetPath`, `ValueTypeMismatch`), and
`FieldErrorKind::WrongJsonType` has no producer anywhere (**D-54**; leave it
alone, do not delete it here).

## 3. What each consumer says

The banner stops using an em-dash clause and takes the sentence whole, because
one form in the table is cheaper than two and translates better:

| Surface | Shape | Example (EN) |
|---|---|---|
| Rejection banner, detail | `{reason} {unchanged}` | Port must be a number between 1 and 65535. The workspace content was not changed. |
| Save banner, one field | `Saved. The {field} field was not applied. {reason}` | Saved. The Port field was not applied. Port must be a number between 1 and 65535. |
| Drawer row | `{label}: {field}. {reason}` | Not applied: Port. Port must be a number between 1 and 65535. |
| The field's standing line | **unchanged** | Not applied. The saved value is 7000. |

Notes that are requirements, not asides:

- **The no-rejection case keeps the stored-value clause.** A draft that maps
  and still disagrees (task 050's case, D-51's family) has no `FieldError`, so
  `{reason}` falls back to what it says today — as a **sentence** now, not a
  clause, so both branches compose the same way.
- **`ProblemDetailFieldRejected` stays** for every path with no `FieldError`:
  the configuration-edit arms, the contract faults, admission. Do not delete
  the key task 055 added.
- **The technical line does not change**, in either banner. MK-040 decided it,
  and a developer reading `root_value: ValueOutOfRange` **beside** a sentence
  is being served. Task 055's pinning test must still pass untouched.
- The banner and drawer stop duplicating the field line, which is the other
  half of the gain: **the banner says why, the field says what is stored.**

## 4. The measurement that must be re-run

`the_longest_japanese_banner_fits_the_smallest_window`
(`app/headless_unapplied.rs:585`) measures the longest Japanese detail at
880×700. After this task the detail is **reason + unchanged**, which is longer
than anything measured so far. Extend that case to the new worst pair and
report the numbers; if it does not fit, say so and propose the shorter line
rather than shortening it silently.

## 5. The property, not the list

One mechanical test, because the defect is a class:

> No string this application shows a user contains the name of a
> `FieldErrorKind` variant, a `PathError` variant, or a `FieldError` field
> identifier — except `technical_detail`, which is raw by contract.

Drive every reachable pair, compose the three consumer strings in both locales,
and assert none of them contains any of those tokens. The variant names are a
closed set; derive the list in the test rather than typing it, so a new variant
joins the property automatically. This is the guard that makes it impossible to
reintroduce what §0 describes.

## 6. Carried: the key census

Two architect mutations at task 055's review swapped a title key at a call site
— header-condition → body-condition (`drafts.rs:402`), rule-set-creation →
configuration-edit (`app.rs:1193`) — and **all 545 cases stayed green**. Only
four of thirteen presenter call sites and four of eight constructors are driven
and asserted. The delivered mapping is correct; nothing guards it.

Build a **census**: per production file, the `Key`s used and **how many times
each**, recorded in a table the test compares against. Counts, not a set — a
swap inside one file changes no set. `app/control_census.rs` is the precedent
and the house pattern for "recorded table, fails when the file changes without
it". Your new keys from §2 join it.

**Show it failing:** re-run both swaps above and report that the census reds.

## 7. Carried: the drawer names which rule

`UnappliedField::Rule`'s row says *"This rule"* / *このルール*. In a drawer
listing fields across rules that identifies nothing. No **field** can be named
in that branch by construction, but the rule can: its summary is what the
sidebar and the editor header already show. Use it, falling back to the current
wording when there is no summary. One line and one case.

## 8. Scope

**In:** `unapplied.rs`'s `reason` type and its six producers;
`app/unapplied_text.rs`; the rejection presenters' detail; `crates/i18n`; the
census; §7; the tests for all of it.

**Out:**

- **`FieldErrorKind`'s `Display`.** Leave `write!(f, "{self:?}")` alone: the
  technical line is its only consumer after this task, and that is the one
  place it belongs.
- **D-54's recovery-action path**, and `WrongJsonType`.
- **D-55.** A composed string still keeps its language across a locale switch.
  MK-065 §5 chose that deliberately; this task must not start the render-time
  descriptor.
- **New rejections.** No field starts or stops being rejected.
- The wizard, the runtime banners, and anything task 055 settled.

## 9. Known risks

- **The em-dash change touches an existing pinned case.**
  `the_banner_states_the_save_and_the_field_in_one_sentence_over_a_standing_rejection`
  builds its expectation from `technical_detail`; that expectation is now the
  defect. Rewrite it to build from the table — and say in the request that you
  did, so the change is visible rather than discovered.
- **Two imprecisions are deliberate and disclosed in MK-065 §4**: one sentence
  for signed and unsigned `InvalidInteger`, and a weight that is a whole number
  but too large for `u32`. Do not fix them with longer sentences; if you think
  they must be exact, the honest fix is a new `FieldErrorKind` and that is a
  design question, not this task.
- **D-37** is not in play for text inside the permanent banner slot
  (`shell/view.rs:41-49`). If you find yourself adding a child, stop.

## 10. Acceptance criteria

1. No user-visible string contains a `FieldErrorKind`/`PathError` variant name
   or a `FieldError` field identifier, proved by §5's property, with
   `technical_detail` the single stated exception.
2. Every `(identity, kind)` pair a user can reach has its own sentence; §4d's
   arm is reachable only by pairs the walk proves unreachable; adding a variant
   fails to compile.
3. The rejection banner's detail and MK-064's `{reason}` resolve the **same**
   key for the same rejection.
4. The field's standing line is unchanged and still names the stored value.
5. `technical_detail` is byte-identical and task 055's pinning test is untouched.
6. Both locales move together, by the compiler.
7. The longest Japanese banner still fits 880×700, measured.
8. The census exists, lists every production file, and reds for both documented
   swaps.
9. The drawer names the rule.

## 11. The budget still binds

`CARGO_BUILD_JOBS` at 8 or below; MSRV on CI; no full gate for a docs-only
commit; commit messages within 400 characters. **The gate is green again as of
2026-12-07** — `serde_json` moved to 1.0.157 at task 055's review, clearing
RUSTSEC-2026-0649 and -0650 — so a red gate in this task is yours, not the
world's.

## 12. Required review-request content

- The walk of §2: every `FieldErrorKind` variant, and which GUI path reaches it.
- The three composed strings, both locales, for at least one pair per identity
  family.
- The re-measured worst-case banner.
- The census, and both swaps failing against it.
- Which lines of MK-065 §4 you would change, in either language.
- The usual: what you did not do, and what you could not prove.
