# Dev-team task 057 — the sentence is pinned to its pair, and the rule gets its own words

**Issued:** 2026-12-08
**Issued by:** programme architect
**Design:** [MK-065](../../accepted/MK-065-the-rejection-speaks-the-users-language.md)
§3, §4 (with **§4e**, added today) and **§6d**. Binds
[MK-036](../../done/MK-036-content-microcopy.md) (the copy register is the
authority for words) and [MK-064](../../accepted/MK-064-save-reports-unapplied-fields.md)
§5 (the save report's shape).
**Carries:** the two items from
[task 056](./056-the-banner-says-why.md)'s review, accepted 2026-12-08.
**Closes:** nothing in the register — D-52 is already closed. This task closes
the **guard** that closure rests on, and one wording defect task 056 exposed.
**Does not carry:** **D-56** (the method picker offers PATCH). After M6; see
the register for why deleting the choice is the wrong fix.

---

## 0. Why this is a task and not a nit

Task 056 was asked for three properties and delivered them: no user-visible
string carries a Rust identifier; the three readings of one refusal agree; no
reachable pair falls to the cannot-say arm. All three hold, in both locales,
over 46 driven refusals. **None of them says which sentence a pair gets.**

`Key::Reason*` appears four times in the whole of `rejection_text_tests.rs`,
and `ReasonPortRange` is the only one of the 22 named. So:

```
E::InvalidJson   => S::Body => Key::ReasonBodyNumber,   // swapped
E::InvalidNumber => S::Body => Key::ReasonBodyJson,     // swapped
```

**557 tests pass.** The key counts per file do not move, so the census is
silent; every property still holds; and a user whose JSON will not parse is
told *"The expected value must be a number."* I ran it at review — it is
mutation **M1′**, and it is the acceptance test for §1 below.

That the fix was already in the house is the part worth noticing: task 055
pinned every **title** to its English literal, and for the reasons I asked for
properties instead. Properties prove a *class* of wrongness is absent.
They cannot prove a mapping is right. A recorded table can.

## 1. The selector becomes a recorded table

Record the selector, by hand, from MK-065 §4 — **not** generated from
`reason_key`, or the test proves only that the code equals itself. The census
(`app/key_census.rs`) and `app/control_census.rs` are the house pattern; this
is the same thing one level in.

**The shape.** A sparse table of the pairs that have a sentence:

```rust
/// Written from MK-065 §4a-§4e by hand. Every pair with a sentence is here;
/// every pair absent from it must be `ReasonUnsaid`.
const TABLE: &[(ReasonSubject, FieldErrorKind, Key)] = &[ … ];
```

`FieldErrorKind` is a plain `#[derive(Debug, Clone, PartialEq, Eq)]` enum whose
one payload variant is `InvalidPath(PathError)`, so its values are
const-constructible and the table can hold them directly. If something in that
shape makes a `const` awkward, a function returning a `Vec` is equally good —
what matters is that a human wrote the rows.

**Two tests, and the second is the one that bites:**

1. **Every row holds.** For each row, `reason_key(subject, kind) == key`.
2. **Nothing outside the table has a sentence.** Walk **every** subject (all
   20) against **every** variant of `FieldErrorKind`, including each
   `PathError` under `InvalidPath`, and assert that a pair not in the table
   returns `ReasonUnsaid` and a pair in it returns its recorded key. The
   variant list is already derived from the model's own source in
   `rejection_text_tests.rs` — reuse that, so a new variant forces a decision
   here as well as in the `match`.

Test 2 makes the table **total**: the selector and the table are the same
function, and any edit to one without the other fails. M1′ then reds on two
rows, not on a count.

**What not to do.** Do **not** pin the sentences' *words* in a test. Words are
MK-036's register and MK-065 §4; a copy edit must not need a test edit, and
task 056's parity guard (`every_sentence_of_the_table_is_translated_and_keeps_its_placeholders`)
already stops a missing or untranslated one. The table pins *which sentence*,
nothing more.

**If the table and §4 disagree**, §4 wins and you stop and say so — as at task
056, where the walk found a 17th title and a seventh producer. Do not reconcile
by editing §4.

## 2. The rule's own words (MK-065 §4e)

With task 056 §7 in place, a lone unapplied rule reads:

```
Saved. The POST /api/orders +headers(1) +body(2) field was not applied. Nothing is saved for it.
保存しました。「POST /api/orders +headers(1) +body(2)」は適用されていません。保存されている値はありません。
```

Both halves are wrong, and both are mine, not yours: a rule is not a *field*,
and *"nothing is saved for it"* is false — the rule **is** saved; it is the
draft that could not be lined up with it. §7 itself is right and stays.

**§4e decides three strings.** Take them from the RFC, not from here:

- **`UnappliedBannerRule`** (new) — the banner for the single-unapplied-rule
  case, in place of `UnappliedBannerOne`. `{rule}` is the same name
  `unapplied_name` already returns, summary or the generic words.
- **`ReasonRuleUnmatched`** (new) — the reason clause for
  `UnappliedField::Rule`, in place of the stored-value fallback. This is the
  fail-loud case (MK-064's `Rule {…}`: a draft whose field cannot be
  identified), so the sentence says what the application could not do and what
  to open — it does not pretend to a cause.
- **`UnappliedBannerMany`** (amended) — *fields* → *changes*, because the
  plural banner is exactly where a rule is counted as a field. The key does not
  move: no call site and no census row changes, and the `{count}` placeholder
  is unchanged.

The drawer row keeps `UnappliedDrawerLine`; it reads correctly once `{reason}`
is the new sentence.

**Where it branches.** `unapplied_banner_text` chooses the key; `ReasonSubject::of_field`
already returns `None` for `Rule { .. }`, which is the branch — task 056 routes
that `None` to `ReasonUnsaid`, and it becomes `ReasonRuleUnmatched`. Keep the
`None` arm total; do not widen `ReasonSubject` with a rule variant, or the
subject stops meaning *a field* and §1's table gains rows for pairs no field
can reach.

## 3. Evidence plan — state it before you start, as MK-056 requires

**Level: headless only. No capture.** Text inside the permanent banner slot
(D-37), no child count changes, and the appearance layer is clear. One
measurement, not a frame:

- **Extend** `the_longest_reason_banners_fit_the_smallest_window` with the rule
  banner, using **the longest rule summary the fixtures actually produce**, at
  Japanese / Expert / `Live` / 880×700. `ReasonRuleUnmatched` is long and the
  summary is unbounded in principle, so this is the one place the new words
  could overflow.
- **If it does not fit, report it and stop. Do not shorten the sentence and do
  not trim the fixture** — the fixtures are what participants see, and a
  summary that overflows is a finding about the banner, not about the mock
  data. §4e's wording is mine to amend if the measurement says so.

The census counts will move (new keys in `unapplied_text.rs`). Update the rows;
that is the table working.

## 4. Mutations to run and report

| # | Change | Must |
|---|---|---|
| 1 | **M1′**: `InvalidJson` ↔ `InvalidNumber` swapped **both ways** | red, on §1's table |
| 2 | one row deleted from §1's table | red |
| 3 | one row's `Key` changed in §1's table | red |
| 4 | the rule banner back to `UnappliedBannerOne` | red |
| 5 | the rule reason back to the stored-value fallback | red |
| 6 | a new `FieldErrorKind` variant added to the model | **compile error**, and §1 test 2 still forces a row |

Report each one's failing test by name, as task 056 did. If any survives, say
so — a reported survivor is worth more than a green table.

## 5. Acceptance

1. §1's table is total: every subject × every variant is either a recorded row
   or `ReasonUnsaid`, and the table is written by hand from §4.
2. M1′ reds. So do mutations 2–5; 6 is a compile error.
3. The three §4e strings are in both locales, byte for byte as the RFC gives
   them, and no other sentence changes.
4. A lone unapplied rule reads the rule banner and the unmatched sentence, in
   both locales, and the drawer row reads the same sentence.
5. Task 056's guards all still hold — the identifier property, the three
   readings, the parity guard, the census, and the technical line
   (`root_value: ValueOutOfRange`, `invalid digit found in string`) byte for
   byte.
6. The gate at exit 0, read from the real exit code, with the gate's own clippy
   line run before it.
7. The worst-case measurement in §3, with its numbers.

## 6. Not in this task

- **D-56**, the PATCH picker. After M6, and the fix is not deleting the button:
  MK-052 retains unavailable choices so a stored PATCH rule is not destroyed.
- **D-54**, `action_label`, and **D-55**, the composed string's language across
  a locale switch. Both still open, both still out of scope.
- `FieldErrorKind`'s `Display`, and `technical_detail`'s rawness. Untouched.
- Any new rejection. The mapping does not change.
