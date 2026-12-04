# Handoffs — MK-043, rule-set strategy UI

Companion execution documents for
[MK-043](../../done/MK-043-rule-set-strategy-ui.md).
Lifecycle state is inherited from that RFC.

| Handoff | Covers |
|---|---|
| [`048-weight-and-priority-drafts.md`](./048-weight-and-priority-drafts.md) | **D-43 (S1)** — the per-rule weight and priority fields bind straight to the parsed number with no text draft, so any non-digit empties weight *including the value already there*, and a negative priority cannot be typed at all: **`-5` is stored as `5`**. The second half is a defect against MK-043's own line 58, *"Range: any integer (negative allowed for deprioritised rules)"*. **Authorized 2026-12-04.** |
