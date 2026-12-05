# Dev-team task 055 — the banner in the user's language

**Issued:** 2026-12-06
**Issued by:** programme architect
**Design:** [MK-065](../../accepted/MK-065-the-rejection-speaks-the-users-language.md)
§1–§3, §5 and §6, accepted 2026-12-06. Enforces
[MK-036](../../done/MK-036-content-microcopy.md)'s localisation rule on the one
channel that never had it; leaves
[MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md)'s
layering and [MK-040](../../done/MK-040-audience-modes.md)'s technical line
exactly as they are.
**Closes:** **D-53 (S3)**.
**Carries:** the one required test item left by task 054.

---

## 0. Why this is running now

M6's session 2 is the **Expert persona in Japanese**. Today, a participant who
mistypes a port sees an English title, an English detail, and a Rust
identifier, inside an otherwise Japanese application. The identifier is task
056's business. The two English lines are this task's, and they are the larger
part of what a participant cannot read.

This is also the plainest unmet acceptance criterion in `rfcs/done/`: MK-036
says *"Every user-visible string is keyed in `apimokka-i18n::Key` and
translated into both EN and JA."* The view layer obeys it completely — its
only literal is the `user.id` placeholder example. The reducer does not obey it
at all.

## Evidence plan, stated before the work

Per the GUI test rules: state the plan, then take the cheapest evidence that
settles each claim.

| Claim | Level | Why that level |
|---|---|---|
| Every production problem string comes from the table | unit assertions on `last_problem`, per locale | Nothing moves on screen; the claim is about state, and state is cheaper to read than pixels |
| Both locales hold every new key | the compiler | `en.rs` and `ja.rs` are exhaustive `match`es over `Key`; a missing pair does not build |
| No JA string truncates the banner | **one** capture at 880×700, worst case only | MK-036's own criterion, and the only claim here that pixels can settle. JA runs 10–30% wider; the worst case is the longest title with the longest detail |
| The technical line is unchanged | unit assertion | It is a `String` on a different field; a test that asserts it still equals `error.to_string()` is exact |
| The carried `Rule {…}` case reports | unit test, constructed state | §5; no UI involved |

No other captures. If a claim seems to need a third repeat of a capture, ask
first.

## 1. What to build, in the order that keeps it reviewable

1. **Walk the channel and write the inventory down** (§4). Nothing else starts
   until the table of *site → title → detail → technical* exists.
2. **Add the keys** in `keys.rs` under one `── MK-065` section, with both
   locales filled from §6's table in the same commit as the key.
3. **Change the presenters' signatures** so a `Key` cannot be bypassed: the
   title crosses the boundary as a `Key`, not as a `&str` (§2).
4. **Convert the sites**, presenter by presenter, running the suite between
   each. The wizard notice last, because it is the one string that composes
   two pieces (§6, note after the table).
5. **The carried test item** (§5). It is independent of everything above and
   can be done first if that suits.

## 2. The title crosses the boundary as a `Key`

`present_workspace_problem(&mut self, title: &str, technical: String)` and its
two siblings take `&str`, which is how eleven English literals got in. Change
them to take `apimokka_i18n::Key` and resolve inside:

```rust
fn present_workspace_problem(&mut self, title: Key, technical: String) {
    …
    FriendlyProblem::new(self.t(title), self.t(Key::ProblemDetailFieldRejected), None)
```

`App::t` returns `&'static str` (`app.rs:646`), so there is no borrow to fight.
After this, a literal title is a type error rather than a review finding —
which is the only reason this change is worth making at a signature.

The same applies to `present_operation_problem`,
`present_adopted_workspace_problem`, `present_cached_workspace_problem`, and
the two sites that build a `FriendlyProblem` inline (`app.rs:3716`,
`app.rs:4389`, `runtime.rs:174`, `runtime.rs:200`): each of those picks its
detail from a `match` on state, so the `match` yields a `Key` and the
resolution happens once, at the construction.

## 3. The technical line is not yours to touch

`FriendlyProblem.technical_detail` is raw by contract — *"Technical detail
(errno, raw message)"* (`friendly_error.rs:19-21`) — and MK-040 shows it
inline in Expert deliberately. It must come out of this task **byte for byte
unchanged**, including the two that are debug identifiers
(`error.to_string()` on a `FieldError`, and
`format!("global save completion: {completion:?}")`). One test should assert a
technical line's exact value after a rejection, so that a later well-meaning
sweep cannot quietly translate it.

**`FriendlyProblem` itself does not change.** It lives in `apimokka-model`,
which does not depend on `apimokka-i18n`, and MK-039 §2 put it there on
purpose. Resolution happens in the reducer, at composition — MK-065 §5
explains why render-time resolution was considered and rejected, and what it
costs. Do not add `apimokka-i18n` to the model crate.

## 4. The inventory is the walk's output, not its premise

I counted **eight** production `FriendlyProblem::new` sites — `app.rs:2434`,
`:2471`, `:2484`, `:3716`, `:3756`, `:4389`, `runtime.rs:174`, `:200` —
carrying **sixteen** distinct titles and **eleven** distinct details, plus the
wizard's creation notice (`app.rs:3911`) with its three starter clauses. Four
further sites are in test files and are out of scope (§7).

**Do not take those numbers from me.** Task 049 produced a table that was
asserted rather than walked and task 052 had to re-walk it; §5 of that task is
why this paragraph exists. Walk every call site of the three presenters and
every `FriendlyProblem::new` in `crates/app/src`, including the ones reached
through a `match` that yields a different literal per arm, and put your own
count in the review request. **If your count differs from mine, yours is the
one I will check first** — and say so plainly rather than reconciling it
silently.

## 5. The carried item from task 054, required

Task 054 disclosed `UnappliedField::Rule { rule_id }` as unprobed. It is the
fail-loud branch: when the rule is gone, `from_snapshot` fails, or condition
correspondence breaks (`unapplied.rs:340-345`), the whole rule is reported
rather than silently dropped. Its review accepted the design and required the
case.

Build **one** test that constructs that state directly — not through the UI —
and asserts that the report **speaks**: `has_pending_drafts()` is true, the
drawer line names the rule, and the leave prompt asks. A test that only
asserts the variant is constructed proves nothing; the point is that silence
is impossible.

## 6. The strings — English unchanged, Japanese drafted

**The English column is the tree's own text, moved verbatim.** It has been on
screen since MK-039 and is not reopened here. The Japanese column is drafted
by the architect; the owner may amend any line, and nothing waits on that. If
a JA line will not fit (§"Evidence plan"), report the measurement and propose
a shorter line — do not silently shorten it.

### Titles

| English (unchanged) | Japanese |
|---|---|
| Workspace setting rejected | ワークスペース設定を変更できませんでした |
| Listener port rejected | リスナーポートを変更できませんでした |
| Rule edit rejected | ルールを変更できませんでした |
| Response edit rejected | 応答を変更できませんでした |
| Header condition rejected | ヘッダー条件を変更できませんでした |
| Body condition rejected | ボディ条件を変更できませんでした |
| Rule weight rejected | ルールの重みを変更できませんでした |
| Rule priority rejected | ルールの優先度を変更できませんでした |
| Configuration edit rejected | 設定の変更を適用できませんでした |
| Workspace reload required | ワークスペースの再読み込みが必要です |
| Runtime action failed | サーバー操作に失敗しました |
| Newer saved configuration is pending | 新しい保存済み設定が未反映です |
| Workspace save failed | ワークスペースの保存に失敗しました |
| Fallback save failed | フォールバックの保存に失敗しました |
| Save did not complete | 保存が完了しませんでした |
| The workspace could not be opened | ワークスペースを開けませんでした |

### Details

| English (unchanged) | Japanese |
|---|---|
| The canonical workspace was not changed. Correct the field and try again. | 正規のワークスペースは変更されていません。フィールドを修正して、もう一度お試しください。 |
| The workspace returned changed canonical state, but its result violated the editing contract. Reload the workspace before editing again. | ワークスペースは正規の状態を変更しましたが、その結果が編集契約に違反しています。編集を続ける前にワークスペースを再読み込みしてください。 |
| The cached canonical workspace was retained, but validation no longer matches the workspace port. Reload before editing again. | キャッシュされた正規のワークスペースは保持されましたが、検証結果がワークスペースポートと一致しません。編集を続ける前に再読み込みしてください。 |
| The verified saved prefix was retained, but the workspace result violated the save contract. Reload the workspace before editing or retrying. | 検証済みの保存範囲は保持されましたが、ワークスペースの結果が保存契約に違反しています。編集または再試行の前にワークスペースを再読み込みしてください。 |
| Workspace commit status could not be verified because the adapter result violated the save contract. Reload the workspace before editing or retrying. | アダプターの結果が保存契約に違反しているため、ワークスペースの確定状態を検証できませんでした。編集または再試行の前にワークスペースを再読み込みしてください。 |
| The saved-configuration runtime phase was retained. Retry the available server action. | 保存済み設定の実行フェーズは保持されました。利用可能なサーバー操作をもう一度実行してください。 |
| Runtime action succeeded; newer saved configuration still needs {action}. | サーバー操作は成功しました。新しい保存済み設定には{action}が必要です。 |
| Review the last save attempt. The verified prefix was retained; retry the remaining scopes. | 直前の保存を確認してください。検証済みの範囲は保持されています。残りの範囲をもう一度保存してください。 |
| Review the last save attempt. Successfully written scopes were retained; retry the remaining fallback files. | 直前の保存を確認してください。書き込みに成功した範囲は保持されています。残りのフォールバックファイルをもう一度保存してください。 |
| Review the last save attempt before retrying. | もう一度保存する前に、直前の保存を確認してください。 |
| The workspace contains configuration that cannot be admitted. Correct it and try again. | このワークスペースには受け入れられない設定が含まれています。修正して、もう一度お試しください。 |

### The three words `{action}` substitutes, and the wizard notice

`runtime.rs:200` interpolates `"reload"`, `"restart"` or `"runtime action"`
into its detail. Those are user-visible English words inside a sentence, so
they are keys too: **再読み込み**, **再起動**, **サーバー操作**.

| English (unchanged) | Japanese |
|---|---|
| Workspace "{name}" created. {starter} | ワークスペース「{name}」を作成しました。{starter} |
| Add a rule set to get started. | ルールセットを追加して始めましょう。 |
| A starter GET /health rule is ready. | はじめの一歩として GET /health ルールを用意しました。 |
| Shop API example rules are loaded. | Shop API のサンプルルールを読み込みました。 |

**The notice is one key with two named placeholders, not two keys
concatenated.** `app.rs:3911` builds it with `format!` and a trailing space,
which fixes the order of the two halves — and MK-036 requires named
placeholders *"so translators can reorder them"*. One key with `{name}` and
`{starter}` is the only form that keeps that promise.

## 7. Scope

**In:** `crates/i18n` (`keys.rs`, `en.rs`, `ja.rs`); the three presenters and
their call sites; the two inline `FriendlyProblem::new` sites in `app.rs`; the
two in `runtime.rs`; the wizard notice; the tests for all of it; §5's carried
case.

**Out, and deliberately:**

- **The reason sentence.** MK-065 §4 drafts it and **task 056** lands it. The
  detail stays the single generic line in this task. Do not start it; the two
  tasks exist in this order so there is never a half-translated banner.
- **The technical line** (§3), and `FieldErrorKind`'s `Display`.
- **`FriendlyProblem`'s shape**, and the model crate's dependencies.
- **The recovery action path** — `action_label`, `Message::ProblemAction`,
  `Key::ErrorActionRetry`, `Key::ErrorActionOpenSettings`, and the three
  constructors only tests use. It is a complete, translated, rendered path
  that no production code produces, it is registered as **D-54**, and it is a
  decision for the owner after M6. Leave every piece of it alone, and do not
  "tidy" the two unused keys.
- **Test-file literals.** `regions/tests.rs`, `app/tests.rs`,
  `app/drawers.rs`'s staging helper and `headless_typing.rs` stage banners with
  `"t"`/`"d"` and with `FriendlyProblem::port_in_use`. Those are not
  user-visible. Converting them is churn, and `port_in_use` is the only place
  the action path is exercised at all.

## 8. Known risks

- **D-37 is not in play, and here is why, so it is not re-derived.** The
  banner occupies a permanent slot (`shell/view.rs:41-49`, filled with
  `Space::new()` when there is no banner) — that was D-37's own fix. Changing
  the *text* inside an existing banner changes no child count anywhere, so no
  focused `text_input` above it is rebuilt. If you find yourself adding or
  removing a child, stop: that is a different task.
- **A JA detail is long.** The two contract details above are the longest
  strings in the application in either locale. The capture in the evidence plan
  is aimed at exactly that pair; measure before assuming it wraps cleanly.
- **`{action}`'s grammar.** 「新しい保存済み設定には再読み込みが必要です」reads
  correctly for all three substitutions. If you find a fourth caller, do not
  invent a fourth word — report it.
- **A site reached only through a `match` arm** is easy to miss, and five of
  the eleven details are such arms (`app.rs:3707`, `:3710`, `:3736`, `:3744`,
  `:3749`). The walk
  (§4) is the control for this, not care.

## 9. Required evidence

1. The inventory table from §4, with your own counts.
2. Per locale, for at least one rejection, one save failure and one runtime
   failure: the title and detail actually held in `last_problem`.
3. The unchanged technical line, asserted exactly.
4. One capture at 880×700 of the worst-case JA pair, with the measured width.
5. §5's test, and the state it constructs.
6. Full suite green with its count and time; the gate's real exit code — never
   piped to `tail`.

## 10. Acceptance criteria

1. No production code passes a string literal as a `FriendlyProblem` title or
   detail, nor composes a user-visible notice from one.
2. The three presenters take a `Key` for the title; a literal is a type error.
3. Every new key exists in both `en.rs` and `ja.rs` — by the compiler, not by
   inspection.
4. The English strings are byte-identical to what the tree showed before.
5. `technical_detail` is byte-identical, and a test says so.
6. The wizard notice is one key with two named placeholders.
7. No JA string truncates at 880×700.
8. §5's case exists and fails if the fail-loud branch is made silent.
9. MK-036's localisation rule holds for `crates/app/src` production code, with
   the `user.id` placeholder the only documented exception.

## 11. The budget still binds

`CARGO_BUILD_JOBS` at 8 or below; MSRV on CI, not locally; no full gate for a
docs-only commit. Commit messages stay within 400 characters, reasoning in the
document. This task is almost entirely strings, so the full gate should run
once at the end and once after any signature change — not between every key.

## 12. Required review-request content

- §4's inventory, with your counts beside mine and any difference named.
- Which JA lines you measured, and the measurement.
- Anything in §6 you believe is wrong in Japanese. You are closer to the
  language than the drafter is; say so plainly and propose the replacement.
- Any production string you found that §6 does not cover — the walk is
  expected to find some, and that is the point of walking it.
- The usual: what you did not do, and what you could not prove.
