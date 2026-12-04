# Handoffs — MK-039, intuitive workflow without relabeling

Companion execution documents for
[MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md).
Lifecycle state is inherited from that RFC.

| Handoff | Covers |
|---|---|
| [`046-banner-focus-and-labels.md`](./046-banner-focus-and-labels.md) | **D-37 (S1)** — the feedback banner changes the screen's child index, so iced rebuilds the focused `text_input` and every character after the first is silently dropped (`x-env` → `x`). **D-28 (S2)** — `banner_key` maps twelve `HistoryEntry` variants onto five labels, so the banner names an edit that did not happen. Both met by task 044's L2c subject; the second had been in the register since task 036's audit. **Authorized 2026-12-04; accepted 2026-12-04** (`7f50807`), both closed. Review: `.git-exclude/reviewed/2026-12-04-task046-review.md`. It opened **D-40 (S1)**, a second cause of the same data loss in the rule editor's validation strip, **D-41 (S2)** and **D-42 (S3)**. |
