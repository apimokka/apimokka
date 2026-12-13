# RFC MK-065 — The rejection speaks the user's language

**Status.** Implemented (Unreleased)
**Implemented 2026-12-13**, complete in three tasks — 055 (`1353bfd`), 056
(`e5e2797`) and 057 (`3eb9ee4`), each accepted at review. 61 new keys in both
locales, one wildcard-free selector from `(subject, kind)` to a sentence, and
that selector recorded as a 49-row table so neither half can move alone.
**D-53 and D-52 closed**; MK-064 §5's interim ended; `technical_detail` left
raw, the one place a Rust identifier reaches a user.
**Authority.** Issued by the architect under the owner's standing instruction
of 2026-12-05 — *others should do what others except the owner can do*. §4's
table is therefore drafted content, not a question put to the owner: any line
may be amended, and nothing waits on that.
**Tracks.** What the application says when it refuses a field, and in which
language it says it.
**Touches.** `crates/i18n` (`keys.rs`, `en.rs`, `ja.rs`), the eight
`FriendlyProblem` construction sites in `app.rs` and `app/runtime.rs`, the
seven rejection sites in `app/drafts.rs`, `app/unapplied_text.rs`.
**Follows.** [MK-036](../done/MK-036-content-microcopy.md) (the error copy
pattern, the validation-message register, and the localisation rule),
[MK-039](../done/MK-039-intuitive-workflow-for-rusty-developers.md) (the
`FriendlyProblem` model), [MK-040](../done/MK-040-audience-modes.md) (the
technical line, inline in Expert), [MK-064](./MK-064-save-reports-unapplied-fields.md)
(the unapplied report, whose §5 this completes).
**Closes.** **D-52 (S3)** and **D-53 (S3)**. Registers, and does not fix,
**D-54** (the recovery action that nothing produces) and **D-55** (a composed
string keeps its language when the locale changes).

---

## 1. Context — and a correction to the register

Task 054's review registered D-52 as *"the rejection banner shows a Rust debug
identifier, and in Expert mode it shows it inline"*, and recorded the fix as
**content, so the owner's**. Both halves of that need correcting, and the
correction is the reason this RFC exists.

**First, the identifier is not itself the breach.** `friendly_error.rs:19-21`
documents `technical_detail` as *"Technical detail (errno, raw message)"*, and
MK-040 §"audience modes" shows it inline in Expert **by design**. A raw
message in that slot is the contract, not a violation of it. Two things are
wrong, and neither is the slot:

- `FieldErrorKind`'s `Display` is `write!(f, "{self:?}")`, so what lands there
  is a **Rust type identifier** (`root_value: ValueOutOfRange`), not a raw
  *message*. `FriendlyProblem::port_in_use` shows what the slot was built for:
  `bind 8080: address already in use (EADDRINUSE)` — an identifier plus a
  sentence. `ValueOutOfRange` is the identifier with the sentence missing.
- the **plain detail never says which field or why**. Every field rejection in
  the application shows the same line: *"The canonical workspace was not
  changed. Correct the field and try again."* So in Guided mode, with the
  technical line collapsed, the application does not say what it rejected.

**Second, the content is mostly not new, and therefore mostly not the
owner's.** MK-036 §"Validation messages" is an accepted RFC in `rfcs/done/`
and it already answers this, including four of the sentences below almost
verbatim:

| MK-036 says | What the tree says today |
|---|---|
| "Port must be a number between 1 and 65535." | `root_value: ValueOutOfRange` |
| "URL operator requires a URL path." | `url_path_op: MissingUrlOperator` |
| "Header value is ignored for the Exists operator." | `header_expected: UnexpectedValue` |
| "Each validation message answers two questions: **which field?** and **what's wrong?**" | Neither, in Guided mode |

MK-036's acceptance criteria also bind: *"Every error message follows the
three-sentence pattern (or has an explicit exemption noted in code)"*, and
MK-039's: *"no raw error strings reach the UI."* Neither holds on this path.
What was called a content decision for the owner is, for the most part, an
accepted specification that was never implemented. §4 drafts the remainder in
both locales rather than tabling it.

**Third, a fact task 054's review did not have.** The problem banner has **no
localisation at all**. `p.title` and `p.detail` are rendered straight
(`shell/view.rs:228-231`) from `String`s composed in the reducer as English
literals, at every production site. MK-036's localisation rule — *"Every
user-visible string is keyed in `apimokka-i18n::Key` and translated into both
EN and JA"* — is unmet there, and only there: the view layer carries no
English prose, its single literal being the `user.id` placeholder example at
`rule_editor.rs:783`. This is **D-53**, and it matters now for one reason:
**M6's session 2 is the Expert persona in Japanese**, so a participant who
mistypes a port meets an English title, an English detail, and a Rust
identifier, inside an otherwise Japanese application.

## 2. What the banner is made of, and which defect touches which part

| Part | Source | Localised? | Says why? | Defect |
|---|---|---|---|---|
| Title | caller literal | **no** | partly (*which* field's editor) | D-53 |
| Detail | presenter literal | **no** | **no** — one line for every rejection | D-53, D-52 |
| Technical line | `error.to_string()` | n/a — raw by contract | identifier only | D-52 |
| Action button | `action_label` | keys exist, unused | n/a | **D-54** |

The action row is rendered (`shell/view.rs:273`) and is a region stop
(`regions.rs:1082`), `Message::ProblemAction` is handled (`app.rs:720`), and
`Key::ErrorActionRetry` / `Key::ErrorActionOpenSettings` are translated in
both locales — and **no production path ever sets an action**: the three
constructors that do (`port_in_use`, `save_failed`, `trace_disconnected`) are
used only by tests. `Message::ProblemAction` also goes to Settings
unconditionally, so a *Retry* label would open Settings. That is the D-8 and
D-45 shape, it is **not** this RFC's work, and it is registered as D-54 so it
is decided once rather than rediscovered.

## 3. The identity that selects a sentence

Task 052 settled the rule this needs: **the operation key is as wide as the
mapping that commits it; the report identity is as narrow as the field.** A
sentence is a report, so it is selected by the narrow identity:

- for everything but root settings, `FieldError.field` **is** that identity —
  `url_path_op`, `method`, `header_name`, `header_expected`, `body_path`,
  `body_expected`, `response_file`, `response_status`, `response_delay`,
  `weight`, `priority`;
- for root settings the field string is `root_value` for **fourteen different
  settings**, so the root arms discriminate by `WorkspaceRootKey`, taken from
  `TransientOperation::Root(key)` — exactly as `UnappliedField::Root(key)`
  already does in `unapplied.rs`. The same `ValueOutOfRange` means *"not an IP
  address"* for the host and *"outside 1–65535"* for the port, so nothing
  narrower will do.

The selector is therefore `(identity, FieldErrorKind)`, and the match has
**no wildcard arm**, on `HistoryEntry::banner_key`'s precedent
(`app.rs:390-392`): *"No wildcard arm — a new variant cannot be added without
choosing its sentence."* A pair with no sentence is a compile error, not a
silent fallback — except for the one deliberate arm in §4's last row.

## 4. The sentences — drafted, both locales

Grouped by identity. Where one sentence serves several kinds, the kinds are
listed together; where one kind needs several sentences, the identity splits
it. Every line follows MK-036's validation register: which field, what's
wrong, and where a bound exists, the bound.

### 4a. Root settings

| Identity + kind | English | Japanese |
|---|---|---|
| `ListenerIpAddress` + `ValueOutOfRange` | Host must be an IP address, such as 127.0.0.1. | ホストは IP アドレスで指定してください（例: 127.0.0.1）。 |
| `ListenerPort` + `ValueOutOfRange` | Port must be a number between 1 and 65535. | ポートは 1〜65535 の数値で指定してください。 |
| `ListenerPort` + `InvalidInteger` (added 2026-12-07 — the text is not a number at all, normalised from a `ParseIntError`) | Port must be a number between 1 and 65535. | ポートは 1〜65535 の数値で指定してください。 |
| `FileTreeExtraExcludes` / `FileTreeInclude` + `Empty` | A pattern in the list is empty. Remove it, or give it a value. | 一覧に空のパターンがあります。削除するか、値を入力してください。 |

### 4b. Paths — shared by the four path settings and by `response_file`

| `InvalidPath(…)` | English | Japanese |
|---|---|---|
| `Absolute`, `WindowsPrefix` | The path must be relative to the workspace folder. | パスはワークスペースフォルダーからの相対パスで指定してください。 |
| `Backslash` | Use / between folders, not \. | フォルダーの区切りには \ ではなく / を使用してください。 |
| `EmptyComponent` | The path has an empty folder name. | パスに空のフォルダー名があります。 |
| `DotComponent` | The path cannot contain . or .. segments. | パスに . や .. は使用できません。 |
| `Empty` | Enter a file path. | ファイルパスを入力してください。 |

### 4c. The rule's match, conditions, response and numbers

| Identity + kind | English | Japanese |
|---|---|---|
| `url_path_op` + `UnexpectedUrlOperator` | An operator needs a URL path. Enter a path, or clear the operator. | 演算子には URL パスが必要です。パスを入力するか、演算子を解除してください。 |
| `url_path_op` + `MissingUrlOperator` | A URL path needs an operator. Choose how the path is compared. | URL パスには演算子が必要です。比較方法を選択してください。 |
| `method` + `InvalidMethod` | Method must be GET, POST, PUT or DELETE, or empty for any method. | メソッドは GET、POST、PUT、DELETE のいずれか、または空（すべてのメソッド）で指定してください。 |
| `header_name` + `InvalidHeaderName` | A header name can contain letters, digits and - only. | ヘッダー名には英数字と - のみ使用できます。 |
| `header_expected` / `body_expected` + `UnexpectedValue` | Exists and Absent take no value. | Exists と Absent は値を取りません。 |
| `body_path` + `InvalidBodyPath` | Use a dotted path such as user.id or items.0.sku — not JSONPath. | user.id や items.0.sku のようなドット区切りのパスで指定してください（JSONPath は使用できません）。 |
| `body_expected` + `InvalidJson` | The expected value must be valid JSON. | 期待値は有効な JSON で指定してください。 |
| `body_expected` + `InvalidNumber` | The expected value must be a number. | 期待値は数値で指定してください。 |
| `body_expected` + `InvalidInteger` | The expected value must be a whole number. | 期待値は整数で指定してください。 |
| `response_status` + `InvalidStatus` | Status must be a code from 100 to 599, and may be followed by a reason phrase — 404 Not Found. | ステータスは 100〜599 のコードで指定してください。コードのあとに理由句を続けることもできます（例: 404 Not Found）。 |
| `response_delay` + `InvalidDelay` | Delay must be a whole number of milliseconds. | 遅延はミリ秒単位の整数で指定してください。 |
| `weight` + `InvalidInteger` | Weight must be a whole number, 0 or more. | 重みは 0 以上の整数で指定してください。 |
| `priority` + `InvalidInteger` | Priority must be a whole number. | 優先度は整数で指定してください。 |

### 4d. The arm that admits it cannot say

| Identity + kind | English | Japanese |
|---|---|---|
| anything else | The value was not accepted, and the application cannot say why. The detail below names the cause. | 値は受け付けられませんでしたが、理由を提示できません。下の詳細に原因が示されます。 |

This arm is **not** a wildcard: it is reached only by pairs the walk of §6
proves a user cannot produce — `ValueTypeMismatch` and `UnknownEnumValue`
(the GUI offers only valid variants and only the right value type),
`InvalidPath(Nul)`, and the admission-time kinds (`DuplicateNodeId`,
`DuplicateRuleSetPath`, `ValueTypeMismatch`) that reach the banner through
`install_workspace`, not through a field. It is fail-loud content: it says
plainly that the application has no sentence, which is honest, and the
technical line still carries the identifier.

**Two imprecisions, disclosed rather than hidden.** `body_expected` +
`InvalidInteger` is raised both for a signed integer (`EqualInteger`) and for
an unsigned one (`ArrayLengthEqual`, `ArrayLengthAtLeast`), and the sentence
does not distinguish them: `-1` as an array length is rejected with a sentence
that is incomplete, not false. Likewise `weight` + `InvalidInteger` is raised
for `99999999999`, which **is** a whole number and 0 or more, but does not fit
`u32`. Both are left imprecise deliberately: distinguishing them needs the
operator or the integer width in the error, and MK-064 §4c's field line
already names the stored value beside the field. If the owner would rather be
exact, the honest fix is a new `FieldErrorKind`, not a longer sentence.

### 4e. The rule, which is not a field — added 2026-12-08

§4a–§4c are a table of **fields**. Task 056 §7 gave a whole unapplied rule its
own name (the summary the sidebar shows), and that exposed what the table has
no row for: `UnappliedBannerOne` says *"The {field} field was not applied"*,
and the reason clause falls back to *"Nothing is saved for it."* Both are wrong
for a rule — a rule is not a field, and the rule **is** saved; it is the draft
that could not be lined up with it. Three strings, decided here:

| Key | EN | JA |
|---|---|---|
| `UnappliedBannerRule` (new) | `Saved. The rule {rule} was not applied. {reason}` | `保存しました。ルール「{rule}」は適用されていません。{reason}` |
| `ReasonRuleUnmatched` (new) | `The application could not tell which of its fields differ. Open the rule and check it.` | `どのフィールドが異なるかを特定できませんでした。ルールを開いて確認してください。` |
| `UnappliedBannerMany` (amended) | `Saved. {count} changes were not applied.` | `保存しました。{count} 件の変更が適用されていません。` |

The third is a deliberate copy change to a string task 054 shipped: *fields*
counts a rule as a field in exactly the mixed case that makes the plural banner
appear. *Changes* is true of both, and the key does not move, so no call site
and no census row changes.

The drawer row needs no new key: `{label}: {field}. {reason}` reads correctly
once `{reason}` is the sentence above.

## 5. Resolved where the notice is resolved, not at render

The first design here was wrong and is recorded so it is not retried.
`HistoryEntry::banner_key` resolves at **render**, which is why a locale switch
re-labels the undo banner correctly — and the obvious move was to do the same
for the problem banner. It cannot be done cheaply, and should not be done at
all in this cycle:

- `FriendlyProblem` lives in `apimokka-model`, which **does not depend on
  `apimokka-i18n`**, and MK-039 §2 put it there on purpose: *"Lives in the
  model crate so it has no UI dependency — the GUI renders it, the (eventual)
  engine integration produces it."* Putting `Key` in it inverts that, for the
  one type production integration is expected to produce.
- Keeping the layering and resolving at render means an app-side descriptor —
  an enum of about seventeen situations with its substitutions — replacing
  `last_problem` at eight production sites and in every test that stages a
  banner. That is a refactor of the error channel, not a localisation.
- And it would be **inconsistent with the notice channel**, which resolves at
  composition today: `self.notice = Some(self.t(Key::FallbackSavedHint)…)`,
  accepted at task 054's review.

So the strings are resolved **at composition**, from the active locale, exactly
as the notice is. MK-036's rule is satisfied — every user-visible string comes
from the table, in both locales — and the layering is untouched: the reducer
reads `self.t(…)` and hands `FriendlyProblem` the resolved text, as it hands it
a resolved technical line today.

**The cost, stated.** `Message::ChangeLocale` sets `self.locale` and nothing
else (`app.rs:799-801`), so a banner or notice already on screen keeps the
language it was composed in until it is replaced or dismissed. This is
**pre-existing in the notice channel** and task 055 extends it to the banner;
it is registered as **D-55 (S3)** rather than hidden, and the cure for both
channels at once is the render-time descriptor above — after M6, and only if
the owner wants it. Substitutions use MK-036's named placeholders
(`{name}`, `{port}`), never positional ones, so a translator can reorder them.

## 6. Two tasks, in this order

**Task 055 — the banner speaks the locale.** Every production
`FriendlyProblem` title and detail comes from a key in both locales, resolved
at composition as §5 requires; the wizard's creation notice with it. I counted eight production
construction sites carrying seventeen distinct titles and about ten distinct
details, plus the notice's sentence and its three starter clauses — **walk it;
that count is the walk's output, not its premise.** The technical line is
untouched. D-53 closes. Carries task 054's one remaining test item.

**Task 056 — the banner says why.** §4's table lands as keys, selected by §3's
identity, filling both the rejection banner's detail and MK-064 §5's `{reason}`
clause from **one** table. D-52 closes, and MK-064 §5's interim ends.

**Why this order.** The reverse puts a Japanese reason clause inside an English
banner for the duration of a task — a worse state than either end. This order
has no mixed state: after 055 the banner is wholly in the user's language and
still generic; after 056 it is wholly in the user's language and specific.
MK-064 §5's clause also waits for 056, so the save banner and the rejection
banner start saying the same sentence in the same commit, which was that
section's point.

## 6b. Task 055 as built — amended 2026-12-07

**Accepted** (`1353bfd`). Three corrections to what §6 above assumed:

- **Seventeen titles, not sixteen.** The dev team's walk found
  *"Rule-set creation rejected"* (`app.rs:1193`), which my table missed. §6's
  numbers were the walk's premise where they should have been its output; the
  task said so and the task was right.
- **The Japanese was amended at review**, in three places and for one reason:
  レスポンス is the screen's noun — including `UndoResponseChanged`, which
  occupies the *same banner slot* — so 応答 would have disagreed with the
  application's other sentence about the same thing. Task 054's
  `UnappliedFieldRespondMode` and `…RespondFile` moved with it. And 正規 was
  dropped from the three contract details: it reads as *legitimate* rather than
  *canonical*, and *"ワークスペースの内容は変更されていません"* says what the
  English means.
- **Two items carried into task 056**, neither a fault in task 055:
  1. **A key census per production file, counts included.** The mapping
     call-site → `Key` is unguarded at nine of thirteen presenter call sites:
     two architect mutations swap a title key and leave all 545 cases green.
     The delivered mapping is correct — every site was read against its old
     literal — but a swap would be silent, which is the **D-28 class** one
     cycle early. `app/control_census.rs` is the precedent, and counts rather
     than a key *set* are what catch a swap inside one file.
  2. **The drawer should name *which* rule.** `UnappliedField::Rule`'s line
     says *"This rule"* / *このルール*; by construction no field can be named,
     but the rule's own summary can.

Task 055 also cleared the gate: `cargo audit` had been red since 2026-12-06 on
two `serde_json` advisories, and MK-054 permits no exception where a compatible
patched release exists. The lock moved at review; the gate is exit 0 again.

## 6c. The correction task 056 was issued on — 2026-12-07

**The interim MK-064 §5 records was never implemented, and the architect then
described the tree to the owner as though it had been.** Read at `HEAD`:
`unapplied_reason` (`app/unapplied_text.rs:92`) returns `unapplied.reason`
**first** — a rejection rendered with `to_string()` — and only falls back to
the stored-value clause when a draft maps and still disagrees. The save
banner and the drawer row both take it. An existing case
(`app/headless_unapplied.rs:128`) builds its expected sentence by substituting
`p.technical_detail`, so the behaviour is pinned, not accidental.

What a user sees today after saving with a rejected port:

```
EN  Saved. The Port field was not applied — root_value: ValueOutOfRange.
JA  保存しました。「ポート」は適用されていません — root_value: ValueOutOfRange。
```

**D-52 is therefore wider than its row said**: not an Expert-mode technical
line, but the primary sentence after a save, in **Guided** too, in both
locales, with the drawer row beside it. The row is corrected. No interim is
worth applying now — task 056 is next and replaces the clause outright.

And the seventh producer found while checking: the root-settings path
(`unapplied.rs:152-159`) carries either a `FieldError` **or** the standard
library's *"invalid digit found in string"*, so the banner's identifier is
sometimes not even ours. Task 056 normalises that to
`(ListenerPort, InvalidInteger)` for the sentence while leaving the technical
line exactly as it is.

## 6d. Task 056 as built, and the one guard it still wants — 2026-12-08

Accepted at `e5e2797`. §4's table is in the tree unchanged — I read all 22 arms
of `rejection_text::reason_key` against §4 myself, EN and JA — and **D-52 is
closed**: no string a user reads carries a Rust identifier, over 46 driven
refusals, with the forbidden-token list derived by `include_str!` from
`FieldErrorKind` and `PathError`'s own source, so a new variant joins the
property without anyone remembering to. `technical_detail` stays raw, and is
now the only place an identifier appears.

Three things the design did not foresee, recorded here so the next cycle has
them:

1. **Properties do not pin a pair.** The task asked for three properties — no
   identifier, the three readings agree, no reachable pair is cannot-say — and
   got them. None of them says *which* sentence a pair gets. `Key::Reason*`
   appears four times in the test file; only `ReasonPortRange` is named. Swap
   two sentences symmetrically and the key counts do not move, every property
   holds, and the suite is green. The remedy was already in the house when I
   wrote §12: task 055 pinned every **title** to its English literal, and I
   asked for properties here instead of the same pinning. **Task 057.**

2. **§7 made a rule read as a field.** Naming the rule by its summary is right,
   but `UnappliedBannerOne` says *"The {field} field was not applied"* and the
   reason clause falls back to *"Nothing is saved for it."* — so a lone
   unapplied rule reads *"Saved. The POST /api/orders +headers(1) +body(2)
   field was not applied. Nothing is saved for it."* A rule is not a field, and
   the rule **is** saved; it is the draft that cannot be lined up. §4 has no
   row for the rule case because §4 is a table of *fields*. **Task 057.**

3. **The method sentence is true and the picker contradicts it.** §9.2 asked
   whether the engine's set might be wider than the mapping's; the dev team's
   walk found the other direction. Probed against the pinned engine at review:
   `InvalidPayload { reason: "unsupported HTTP method `PATCH` — supported: GET,
   POST, PUT, DELETE" }`. The mapping matches the engine word for word, and
   MK-052 had already decided that the model retains unavailable choices so a
   stored PATCH rule is not destroyed. **D-56, after M6** — and this task is
   what lets it wait, since the refusal now reads as a sentence.

## 6e. Task 057 as built, and what this RFC ends on — 2026-12-13

Accepted at `3eb9ee4`. The selector is now recorded as a **49-row table**,
written by hand from §4a–§4e and made total: 20 subjects × every walked kind,
where a pair outside the table must be `ReasonUnsaid` and a pair inside it must
be its recorded key, with the sentenced-pair count asserted equal to the
table's length. The selector and the record are one function, and an edit to
either alone fails. The architect derived the same 49 from the selector before
reading the table — 5 root rows, 14 rule rows, six path kinds across five path
subjects — and ran four further mutations, including a *symmetric* swap of two
path keys, which the table catches on both sides while the key census stays
green. That is the gap task 056 left, closed in the general case.

§4e's three strings are in both locales byte for byte, the only `Rule`
producer sets `reason: None` so the rule branch discards no refusal, and the
rule banner measures identically to the widest save banner at 880×700 in
Japanese — a longer summary wraps to a third line rather than overflowing,
because the banner sits in a plain `column!` with no fixed height.

**What this RFC does not guard, by instruction.** The table pins *which*
sentence a pair gets, never its words: copy is MK-036's register and §4 here,
and the parity guard stops a missing or untranslated one. An edit that makes a
sentence wrong but well-formed in both locales still passes. The alternative
pins prose in a test and makes every legitimate wording change a two-file edit.
Stated so the next reader does not mistake the silence for an oversight.

## 7. Non-goals

- **The recovery action (D-54).** Not built, not deleted, not decided here.
- **The technical line.** It stays raw, and stays inline in Expert. MK-040
  decided that, and a developer reading `response_delay: InvalidDelay` beside
  a sentence is being served, not failed.
- **New rejections.** No field starts or stops being rejected. Only what the
  application *says* changes.
- **`parse_rule_set_path`'s `WrongExtension`** and the save/runtime technical
  strings (`cause.detail()`, `global save completion: …`): the first is outside
  the field channel, the second two are technical lines.
- **`FieldErrorKind::WrongJsonType`**, which no code produces. Recorded in
  D-54 with the other orphans.

## 8. Acceptance criteria

1. No production code passes a bare string literal as a `FriendlyProblem`
   title or detail; a test proves it for every construction site.
2. Both locales move together, enforced by the exhaustive `match` in `en.rs`
   and `ja.rs` — no key exists in one table and not the other.
3. A banner composed in each locale carries that locale's strings, asserted
   per locale; the staleness on a mid-banner locale switch is **D-55**, is
   recorded, and is not fixed here.
4. The technical line is unchanged, and still inline in Expert, collapsed in
   Guided.
5. After task 056: every `(identity, kind)` pair a user can reach has its own
   sentence; the §4d arm is reachable only by pairs the walk proves a user
   cannot produce; adding a `FieldErrorKind` variant fails to compile.
6. After task 056: MK-064's banner `{reason}` and the rejection banner's
   detail resolve the **same** key for the same rejection.
7. MK-036's two criteria hold on this path: the three-sentence pattern, and no
   raw error string in a plain line.

## 9. Open questions for the owner — none blocking

1. **§4's wording**, any line, in either locale. The table is drafted so that
   nothing waits; amendments are cheap until task 056 lands and cheap after.
2. **The method sentence names four methods** (GET, POST, PUT, DELETE) because
   `map_rule_match` accepts exactly those. If the engine's set is wider, the
   sentence is wrong before the engine arrives — a C-cycle question, not this
   one's.
3. **D-54's action path**: build it (MK-039 specifies *Open Settings* for a
   port conflict), or delete it and its two translated keys as D-8 did. One
   decision, after M6.
