# Handoffs — MK-039, intuitive workflow without relabeling

Companion execution documents for
[MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md).
Lifecycle state is inherited from that RFC.

| Handoff | Covers |
|---|---|
| [`046-banner-focus-and-labels.md`](./046-banner-focus-and-labels.md) | **D-37 (S1)** — the feedback banner changes the screen's child index, so iced rebuilds the focused `text_input` and every character after the first is silently dropped (`x-env` → `x`). **D-28 (S2)** — `banner_key` maps twelve `HistoryEntry` variants onto five labels, so the banner names an edit that did not happen. Both met by task 044's L2c subject; the second had been in the register since task 036's audit. **Authorized 2026-12-04; accepted 2026-12-04** (`7f50807`), both closed. Review: `.git-exclude/reviewed/2026-12-04-task046-review.md`. It opened **D-40 (S1)**, a second cause of the same data loss in the rule editor's validation strip, **D-41 (S2)** and **D-42 (S3)**. |
| [`047-slots-and-dismissal.md`](./047-slots-and-dismissal.md) | **D-40 (S1)** — the rule editor's validation strip is a *second* cause of D-37's data loss: it leaves when the first edit clears the warning, every sibling moves up, and the character being typed is dropped while the user is fixing an error. **D-41 (S2)** — the banner's ✕ is inert while an undo exists, so the strip never leaves; MK-045 draws that control and `app.rs:663` records the intent, so it is a gap, not a decision. Also the class behind both: `Size::is_void` is an **or**, so all eight zero-size placeholders are silently dropped and none holds the slot it appears to. **Authorized 2026-12-04; accepted 2026-12-04** (`3c28ba7`), both closed. Review: `.git-exclude/reviewed/2026-12-04-task047-review.md`. The sweep found **15 sites, not 8**, and the gate now fails on a new one. It opened **D-43 (S1)** — weight and priority have no text draft, so `-5` is stored as `5` — plus **D-44 (S3)** and **D-45 (S3)**. |
