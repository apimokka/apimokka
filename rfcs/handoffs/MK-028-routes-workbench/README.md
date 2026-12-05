# Handoffs — MK-028, Routes workbench

Companion execution documents for
[MK-028](../../done/MK-028-routes-workbench.md). Their lifecycle state is
**inherited from that RFC** and is not managed here.

MK-028 owns the rule editor's structure, including its non-colour rule for
state and the BODY card's per-row table. This directory began because the
editor's **layout** produced defects of its own at the smallest supported
window — found by MK-056's
mandatory 880×700 combinations, which had never been run until task 037.

| Task | Handoff | Covers |
|---:|---|---|
| 040 | [`040-d31-d32-editor-groups-overflow.md`](./040-d31-d32-editor-groups-overflow.md) | **D-31 (S1)**, **D-32 (S2)** — the Method and RESPOND mode groups clipped at 880×700. **Complete** — `c046485`, accepted 2026-11-08: both groups wrap, all six methods and both modes drawn in each locale, the old layout's clipping width measured at **~1120 logical px**, and the manifest self-test wired into the release gate. **D-31 and D-32 closed.** |
| 041 | [`041-d33-condition-rows-collapse.md`](./041-d33-condition-rows-collapse.md) | **D-33 (S1)** — the header and body condition rows collapse at 880×700; the header value field resolves to zero width and `application/json` is never drawn. Found by task 040's row walk. Option (a) decided: two lines per condition at every width. **Complete** — `6958496`, accepted 2026-11-08: `application/json` and both body values legible at 880 wide in both locales, cursor order proved unchanged by an untouched control census, nine **wgpu** runs. `test_rule.rs`'s preventive `.wrap()` landed, the bounded audit found nothing unreachable, and **D-34** closed by `mode_tab`'s `S4 → S3` padding. **D-33 and D-34 closed**; the audit's one latent finding is **D-35 (S3)**. |
| 049 | [`049-numeric-body-values.md`](./049-numeric-body-values.md) | **D-46 (S1)** — the five numeric body operators cannot take a decimal and store a truncated number: `0.5` typed one character at a time leaves the field showing `0.5.0` and stores **`0.0`**, which inverts a `GreaterThan`. The post-commit re-projection rewrites the text under the caret from the canonical rendering, where `5` comes back as `5.0`. A defect against MK-028's own Value column (*number*, not *integer*) and against the model layer, whose round-trip test feeds these operators `2.5`, `-2.5` and `1.5e2`. **Complete** — `b8cffdf`, accepted 2026-12-05: sixteen lines in `update_body_draft`, re-rendering the draft only when the operator changes. Typed JSON was defective the same way and is fixed too (`1.501` stored `1.51`). **D-46 closed.** The handoff's §4 table was wrong to call the other four syncs safe — the audit found **D-49 (S1)** in the delay and the listener port, where a caret edit in the middle of a number silently removes a digit. |
| 050 | [`050-the-digit-that-vanishes.md`](./050-the-digit-that-vanishes.md) | **D-49 (S1)** — the respond delay and the listener port re-render from the parsed number after every keystroke, and the rendering is **shorter** than the text it replaces, so replacing a digit in the middle makes another vanish: delay `100` → `50`, port `8080` → `480`. Task 049's other half, and the correction of that handoff's §4 table. Carries two things found at review: the leave prompt's predicate compares the **root drafts as text**, so removing the re-render alone would make it stick forever (measured), and **one existing test asserts the behaviour that must change**. The authorized pure split of `headless_matrix.rs` rides with it. **Authorized 2026-12-05.** |
