# Task 065 — what 6.1 through 6.4 changed, before we take them (M13)

**RFC:** MK-060, continued — the same shape as MK-058's 0.73 survey.
**Written:** 2026-12-19, architect. **Cycle:** C4, authorized by the owner
2026-12-19, ahead of M6's sittings. **This task is a survey. It changes no
dependency.** The bump is task 066 and it is written from your answers.

## Why a survey and not a bump

Our lockfile resolves `apimock-routing`/`apimock-config` `"6"` to **6.0.0**; the
engine is at **6.4.0**. The release notes say four versions changed behaviour we
depict:

- **6.1.0** — the external audit's security and correctness tranche. *"Three of
  these change what a working setup does, and one refuses a config that loads
  today."* CORS is called out as most likely to affect a user.
- **6.2.0** — *"a URL path that would not resolve, a JSON file reformatted in
  transit, a live match feed that reported the wrong answer for every
  request"*.
- **6.3.0** — **`PATCH` added to the methods a rule can match**; `[guard]`
  deprecated; `apimock set` no longer deletes unknown keys.
- **6.4.0** — a **bare strategy name** loads (`strategy = "weighted_random"`),
  not only a table.

Two of those touch recorded decisions of ours directly. **MK-052 records a
configured PATCH constraint as "explicitly unsupported", and Test Rule tells the
user it cannot verify one** — on 6.3+ that sentence is false. And we offer a
strategy picker whose values are exactly the names 6.4.0 made loadable.

## Do — read, measure, report. No dependency edit, no code change.

1. **Read the three migration guides** (6.1, 6.2, 6.3) and 6.4's note, and the
   `CHANGELOG`/release notes for `apimock-routing` and `apimock-config`. The
   crates are the owner's own (`github.com/apimokka/apimock-rs`), so the source
   is authoritative — cite the file and line, not the blog prose, wherever a
   behaviour is stated.
2. **One table: every behaviour change against what we show.** For each change,
   three columns — the change, the screen or sentence of ours it touches (file
   and line), and whether our depiction becomes **false**, **narrower than the
   engine**, or **unaffected**. "Unaffected" is a finding too; say why.
3. **The recorded divergences, re-checked.** MK-052's unsupported list — a
   configured PATCH constraint, URL `EndsWith`, header
   `EndsWith`/`Regex`/`Exists`/`Absent`, body `Regex` — and MK-055's oracle
   guard. For each: still unsupported at 6.4.0, or now supported? **I expect
   PATCH to have moved. Check the rest rather than assume they have not.**
4. **The API baselines.** 6.2.1 and 6.4.0 both state their public API baselines
   are byte-identical to their predecessors. Verify that against our call sites:
   name any signature we use that changed across 6.0 → 6.4, or state that none
   did.
5. **The cost, measured.** Bump in a scratch worktree — **not on the branch** —
   and report: does it compile; gate exit code; test count; clippy; the crate
   count `cargo audit` sees before and after. Then **revert the worktree**. If
   it does not compile, the compiler errors *are* the answer: report them and
   stop.
6. **The pixels.** If and only if it compiles, run the default six frames in the
   scratch worktree and say whether they still reproduce
   `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`. If any
   frame moves, name which and why — the engine should not be able to move a
   pixel, and if it can, that is the most interesting sentence in the report.

## Do not

- Do not edit `Cargo.toml` or `Cargo.lock` on the branch, and do not commit a
  bump. **Task 066 does that**, after I have read this.
- Do not fix a divergence you find. Report it; I will decide whether it is a
  defect, a task, or correct as it stands.
- Do not touch `rejection_text`'s recorded table or MK-052's unsupported list.
  If PATCH has moved, that table changes **by a decision of mine**, with the
  sentence rewritten in both locales, not as a side effect of a dependency bump.

## Evidence I will check

The report itself, plus the scratch gate log and frame MD5s. I will read the
engine's own migration guides against your table on the two changes that touch
Test Rule, so cite precisely.

## And one thing this survey decides besides the bump

0.11.0 is tagged when C4 closes, and **a cycle does not close until its
`CHANGELOG` section is written** (new rule, 2026-12-19). Your report is the
source for the engine paragraph of that section — write the table so a sentence
of release prose can be lifted from it without re-reading the migration guides.
