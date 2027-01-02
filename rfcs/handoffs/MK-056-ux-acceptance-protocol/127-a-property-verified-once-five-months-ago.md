# Task 127 — a property verified once, five months ago

**RFC:** MK-056. **Written:** 2027-01-02, architect. **Cycle:** **C3** — M6's entry, not C8.
**C8 closed today**; this is the first task of the critical path, and it runs **before a participant
is booked**, not after.
Register: no D-row. This is an **undischarged entry condition of MK-056's own preparation gate**.

## Why this exists

MK-056 §*Preparation gate* says sessions do not begin until three items are delivered **and
independently reviewed as their own unit**, because *"participant time is the scarcest resource in
the programme; spending it rediscovering known defects produces noise."* That gate was delivered and
reviewed on **2026-08-04**. Its exit includes **"no unexplained user-visible English."**

Item (b) asked for a *"recorded, **repeatable** sweep."* What exists is the record. **There is no
script and nothing in the gate**, so the property was verified once, five months and ninety tasks
ago, and every screen written since — including strings added as recently as task 124 — is
unchecked. A Japanese participant meeting untranslated English is precisely the noise the gate
exists to prevent.

**Item (a) I re-verified today and it holds.** The two surviving `unwrap_or(Message::Noop)`
fallbacks (`screens/routes.rs:125`, `regions.rs:1119`) are both unreachable:
`routes_empty_cta_message` returns `Some` on every path, and its inner fallback sits after an
`is_empty()` early return. There is no enabled no-op control. Nothing is asked of you for (a).

## What I measured first, so you are not hunting

I swept the three directories myself for literals reaching a text sink. **32, and on my reading every
one is already exempt:**

* **19 glyphs and punctuation** — `✕` ×7, `✓` ×4, `●` ×3, `📌`, `↓`, `·`, `!`, `\u{24D8}`.
* **11 protocol or network notation** — `127.0.0.1` ×2, `8080` ×2, `/api/orders`,
  `content-type: application/json`, `{}`, `{"user":{"id":123}}`, and the two below.
* **1 empty string** — `screens/settings.rs:362`, a placeholder of nothing.
* **2 I am ruling on rather than leaving to you**: `wizard.rs:83` `"payments-mock"` and
  `wizard.rs:100` `"~/projects"`. Both are **example content in placeholders** — a sample identifier
  of the kind a user would actually type, and a path. Paths are notation, and a Japanese participant
  reading `~/projects` is not misled. **Exempt, and the reason goes in the list**, so the judgement is
  written down instead of being implied by its absence.

So **this is not a migration task.** Nothing needs translating. What is missing is the check.

## What to build

1. **A sweep script under `scripts/`** over `screens/`, `shell/`, `widgets/`: every string literal
   that reaches a text sink must be in a **recorded exemption list with a reason per entry** — not a
   blanket allow, and not a count. Anything else fails, naming file, line and the literal.
2. **Wire it into the canonical gate**, so the property stops being a memory.
3. **Self-test rows**, including the three in *Evidence* below.

## Four things to get right

1. **Key it on the sink, not on the file — this is the mistake already made once.** The August review's
   blocking finding (B-1) was exactly this: the sweep covered three *files* where the exit criterion
   covers three *directories*, and **four literals reached users through `widgets::empty_state(...)`**
   and were missed. So the sink list must include the helpers that take a string and render it, not
   only `text(` and `text_input(`. Derive that list from what actually renders; do not copy mine.
2. **My 32 is a floor, not a ceiling.** It came from one regex. If your sweep finds more, **report
   what my pattern missed** — that has twice been the right outcome of these briefs, and I would
   rather be corrected here than in a sitting.
3. **A literal a sweep cannot see must be named, not implied.** `format!`, concatenation, and a
   string built elsewhere and passed in are outside a literal sweep, exactly as D-114's locale files
   were outside the i18n scan. Say so in the write-up.
4. **Report the denominator.** How many literals scanned, how many exempt, how many prose. A check
   that walks nothing must not be able to report `ok` — task 105's rule, and task 126 already does
   this with `68 register rows`.

## Evidence plan

Unit level; no real UI, no capture. Three rows at minimum, and say which fails for which mistake:

* a prose literal planted in **each** of the three directories is named by the check — three rows,
  because a sweep that reaches only `screens/` is the defect B-1 already was;
* a literal reaching a sink **through a helper** (the `empty_state` shape) is caught — the row that
  fails if the check is keyed on the file;
* the exempt glyphs pass, and the exemption list is consulted rather than the check being silent;
* the scan's own count is non-zero.

Then the gate. **Nothing here needs the owner, and nothing here touches `crates/`** beyond any
exemption comment you add.

## Not in this task

Item (c) is long closed. D-115 stays held. Do not migrate any of the 32 — if you think one of my
rulings is wrong, **say so and leave it**; that is my call to change, not yours to implement.
