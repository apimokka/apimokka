# Task 068 — PATCH, in two locales (the bump's three false sentences)

**RFC:** MK-060 with MK-065. **Written:** 2026-12-19, architect.
**Cycle:** C4, after 066. **This task blocks the 0.11.0 tag.**

From 6.3.0 the engine matches `PATCH`. Three things we say stop being true the
moment 066 lands, and your survey located all three.

## Do

1. **`mapping.rs:96`** — `"GET" | "POST" | "PUT" | "DELETE"` accepts `"PATCH"`.
   The Rule editor's picker has always offered PATCH (`regions.rs:585`), so
   before the bump this was a defect of the picker and after it is simply wrong.
2. **`Key::ReasonMethod`, both locales** — "Method must be GET, POST, PUT or
   DELETE, or empty for any method." becomes the five-method sentence, in
   English and Japanese. It is one of the **49 recorded rows** in
   `rejection_text_tests.rs`: change the recorded sentence by hand, in the
   table, as MK-065 requires — a property must not be allowed to pin it.
3. **`match_test/engine.rs:7–23`** — a configured PATCH maps to
   `HttpMethod::Patch` instead of `None`, so Test Rule stops reporting
   *"configured method is unsupported"* for it.
4. **The tests that pin the old behaviour** — `tests/matrix.rs:43–52`,
   `tests/aggregation.rs:34`, `headless_typing.rs:1350`,
   `rejection_text_tests.rs:131–134, 565–566, 835`. They pass today and will
   pass after the bump, which is exactly why they must be changed **by hand and
   deliberately**: they pin our refusal, not the engine's. Add the positive and
   negative case: configured PATCH against request PATCH matches; against GET
   does not.

## Do not

- **Do not touch case handling.** Your §2 found three different rules for one
  input — config load is case-sensitive, the engine's edit path takes either
  case, ours takes upper only, Test Rule ignores case. All three pre-date this
  task. Report it again if you like; I will register it separately rather than
  let it ride along with a wording change.
- Do not touch the other four operators (069), and do not touch `HEAD`,
  `OPTIONS`, `TRACE` or `CONNECT`: the engine refuses them **with a reason**,
  and whether we give a reason is a separate decision I have not made.

## Evidence I will check

Gate, CI, the six frames, the recorded table's diff read line by line in both
locales, and a mutation per changed sentence.
