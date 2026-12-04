# Handoffs — MK-039, intuitive workflow without relabeling

Companion execution documents for
[MK-039](../../done/MK-039-intuitive-workflow-for-rusty-developers.md).
Lifecycle state is inherited from that RFC.

| Handoff | Covers |
|---|---|
| [`046-banner-focus-and-labels.md`](./046-banner-focus-and-labels.md) | **D-37 (S1)** — the feedback banner changes the screen's child index, so iced rebuilds the focused `text_input` and every character after the first is silently dropped (`x-env` → `x`). **D-28 (S2)** — `banner_key` maps twelve `HistoryEntry` variants onto five labels, so the banner names an edit that did not happen. Both met by task 044's L2c subject; the second had been in the register since task 036's audit. **Authorized 2026-12-04.** |
