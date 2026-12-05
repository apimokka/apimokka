# apimokka — RFC index

RFCs are the design record for apimokka. Each RFC documents a decision, the
alternatives considered, and the tradeoffs accepted. Completed RFCs are not
deleted; they remain indexed in their lifecycle directory as a permanent
record. The lifecycle policy is the MK-000 entry below.

---

## Proposed (open for review)

| RFC | Title | Tracks |
|---|---|---|
| [MK-024](./proposed/MK-024-responsive-behaviour.md) | Responsive and window behaviour | Returned from `done/` 2026-08-12 — never implemented; blocked on a snora design-path gap (see its 2026-08-15 correction) |
| [MK-033](./proposed/MK-033-command-palette.md) | Command palette | Returned from `done/` 2026-08-15. Keyboard requirements built by M9/M10; **context-aware disabled commands remain unimplemented**, so it stays here |

---

## Accepted (`accepted/`)

Review complete; the implementer may start, and the work has not yet shipped.
This folder is the **5-folder variant** of the
[RFC lifecycle policy](./done/MK-000-rfc-lifecycle.md), which the project
adopted and had never implemented — created 2026-11-08 under the migration the
project owner authorized on 2026-11-07. Design acceptance is a folder
transition here, so an RFC whose design the owner has signed off no longer sits
in `proposed/` saying the opposite.

| RFC | Title | Tracks |
|---|---|---|
| [MK-056](./accepted/MK-056-ux-acceptance-protocol.md) | UX and accessibility acceptance protocol | Stabilization roadmap M6 — design accepted and implementation authorized 2026-08-02 |
| [MK-063](./accepted/MK-063-fallback-save-in-history.md) | The fallback save joins the history | After M6 — the owner decided 2026-12-04 that a fallback save gets a history entry, and accepted this design the same day; full undo stacks stay deferred |
| [MK-064](./accepted/MK-064-save-reports-unapplied-fields.md) | Save reports the fields it did not apply | After M6 — the owner decided *report, not refuse* on D-50 on 2026-12-05, asked the same day whether the user could miss the report, and accepted the design once the lasting half of it moved off the banner and onto the field; absorbs the remaining half of D-44 |
| [MK-065](./accepted/MK-065-the-rejection-speaks-the-users-language.md) | The rejection speaks the user's language | **Before the M6 sessions** — the problem banner's own text. Issued by the architect 2026-12-06 under the owner's standing instruction; closes **D-53** (no localisation on that channel) in task 055 and **D-52** (no reason given, and a Rust identifier where the reason should be) in task 056. |

---

## Implemented (`done/`)

| RFC | Title | Shipped in |
|---|---|---|
| [MK-000](./done/MK-000-rfc-lifecycle.md) | RFC lifecycle policy | v0.1.0 |
| [MK-021](./done/MK-021-workflow-centred-ia.md) | Workflow-centred information architecture | v0.6.0 |
| [MK-022](./done/MK-022-visual-design-system.md) | Visual design system | v0.6.0 |
| [MK-023](./done/MK-023-accessibility-keyboard.md) | Accessibility and keyboard contract | Unreleased — built 2026-10-31…2026-11-03 in ten reviewed slices (M12); returned from `done/` 2026-08-15 and re-earned on evidence |
| [MK-025](./done/MK-025-welcome-dashboard.md) | Welcome and Dashboard | v0.6.0 |
| [MK-026](./done/MK-026-workspace-wizard.md) | New workspace wizard | v0.6.0 |
| [MK-027](./done/MK-027-workspace-shell.md) | Workspace shell (top bar and left rail) | v0.6.0 |
| [MK-028](./done/MK-028-routes-workbench.md) | Routes workbench | v0.6.0 |
| [MK-029](./done/MK-029-trace-match-detail.md) | Trace and match detail | v0.6.0 |
| [MK-030](./done/MK-030-settings.md) | Settings | v0.6.0 |
| [MK-032](./done/MK-032-bottom-drawer.md) | Bottom drawer (validation + save diff) | v0.6.0 |
| [MK-034](./done/MK-034-dialog-layer.md) | Dialog layer (workspace menu, test rule, dotted-path, confirm) | v0.6.0 |
| [MK-035](./done/MK-035-state-models.md) | State models for UI | v0.6.0 |
| [MK-036](./done/MK-036-content-microcopy.md) | Content and microcopy | v0.6.0 |
| [MK-037](./done/MK-037-iced-snora-handoff.md) | iced/snora implementation handoff | v0.6.0 |
| [MK-038](./done/MK-038-fallback-editor-lifecycle.md) | Fallback file editor: workflow and data lifecycle | v0.9.4 |
| [MK-039](./done/MK-039-intuitive-workflow-for-rusty-developers.md) | Intuitive workflow without relabeling | v0.9.5 |
| [MK-040](./done/MK-040-audience-modes.md) | Audience modes: Guided and Expert | v0.9.9 |
| [MK-041](./done/MK-041-layout-density.md) | Layout density: common-first, advanced-behind-More | v0.9.10 |
| [MK-042](./done/MK-042-trace-completeness.md) | Trace screen completeness | v0.9.11 |
| [MK-043](./done/MK-043-rule-set-strategy-ui.md) | Rule-set strategy UI | v0.9.12 |
| [MK-044](./done/MK-044-bottom-drawer-completeness.md) | Bottom drawer completeness | v0.9.13 |
| [MK-045](./done/MK-045-undo-redo.md) | Undo / redo history | v0.9.14 |
| [MK-046](./done/MK-046-first-launch-flow.md) | First-launch flow | v0.9.15 |
| [MK-047](./done/MK-047-blank-workspace.md) | Blank workspace from wizard | v0.9.16 |
| [MK-048](./done/MK-048-workspace-creation-completion.md) | Workspace creation completion | v0.9.17 |
| [MK-049](./done/MK-049-minor-gap-fixes.md) | Minor gap fixes | v0.9.18 |
| [MK-050](./done/MK-050-snora-design-migration.md) | Migrate to snora 0.25 Snora Design system | v0.10.0 |
| [MK-051](./done/MK-051-repository-truth-and-rfc-integrity.md) | Repository truth and RFC integrity | Unreleased |
| [MK-052](./done/MK-052-test-rule-matcher-conformance.md) | Test Rule matcher conformance | Unreleased |
| [MK-053](./done/MK-053-integration-boundary-and-workspace-adapter.md) | Integration boundary and workspace adapter | Unreleased |
| [MK-054](./done/MK-054-quality-and-security-gates.md) | Quality and security gates | Unreleased |
| [MK-055](./done/MK-055-engine-contract-conformance.md) | Engine contract conformance | Unreleased |
| [MK-057](./done/MK-057-maintainable-structure.md) | Maintainable structure | Unreleased |
| [MK-058](./done/MK-058-snora-0-28-adoption.md) | snora 0.28 adoption | Unreleased |
| [MK-059](./done/MK-059-typography-and-readability.md) | Typography and readability | Unreleased |
| [MK-060](./done/MK-060-apimock-6-adoption.md) | apimock-rs 6.0.0 adoption | Unreleased |

---

## Handoffs (`handoffs/`)

Companion execution documents for RFCs, per the
[RFC lifecycle policy](./done/MK-000-rfc-lifecycle.md)'s handoff convention. **A handoff has no
lifecycle state of its own** — it inherits its RFC's. Directories are named
`MK-NNN-slug` and must match an existing RFC; `scripts/check-rfcs.sh` enforces
both, and that no handoff directory duplicates a lifecycle folder.

| Handoffs | For | State |
|---|---|---|
| [MK-022-visual-design-system](./handoffs/MK-022-visual-design-system/) | Visual design system | Tasks 036, 038, 039 and 042 complete — D-21, D-25, D-27, D-29, D-30 and D-36 all closed; **no open defect in this RFC's territory** |
| [MK-028-routes-workbench](./handoffs/MK-028-routes-workbench/) | Routes workbench | Tasks 040 and 041 complete — D-31, D-32, D-33 and D-34 closed; the editor's layout at 880×700 is settled and no open defect is above S3 |
| [MK-023-accessibility-keyboard](./handoffs/MK-023-accessibility-keyboard/) | Accessibility and keyboard contract | Design accepted 2026-10-31; all ten slices complete 2026-11-03 |
| [MK-036-content-microcopy](./handoffs/MK-036-content-microcopy/) | Content and microcopy | D-17 issued |
| [MK-054-quality-and-security-gates](./handoffs/MK-054-quality-and-security-gates/) | Quality and security gates | Task 045 complete 2026-12-03 — `gate.yml` runs the release gate on a runner; the rig builds inside the CPU and heat budget |
| [MK-056-ux-acceptance-protocol](./handoffs/MK-056-ux-acceptance-protocol/) | UX acceptance protocol | M6 recruitment and session pack, live; **task 037 complete 2026-11-08** — all four mandatory L2 combinations have a recorded pass; RFC in `accepted/` |

Only **current, reviewed, implementation-useful** companions live here, as the
policy requires. Handoffs for completed work are not migrated: their decisions
are in the RFC and the `ROADMAP.md` defect register, which is where a reader
looks.

---

## Archive (`archive/`)

Withdrawn or superseded RFCs are preserved as decisions not taken or later
replaced. The MK-021–MK-037 range below is an umbrella name for the
workflow-centred redesign series; it does not claim that every member was
implemented (MK-031 itself was withdrawn).

| RFC | Title | Reason |
|---|---|---|
| [MK-001](./archive/MK-001-app-shell.md) | App shell and snora AppLayout contract | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-002](./archive/MK-002-dashboard-wizard.md) | Workspace dashboard and new-workspace wizard | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-003](./archive/MK-003-snapshot-apply-loop.md) | Snapshot-apply loop and in-memory workspace adapter | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-004](./archive/MK-004-route-overview.md) | Route overview and three-layer navigator | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-005](./archive/MK-005-file-route-browser.md) | File route browser and fallback hints | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-006](./archive/MK-006-rule-set-manager.md) | Rule-set manager and rule list | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-007](./archive/MK-007-visual-rule-builder.md) | Visual rule builder screens | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-008](./archive/MK-008-dotted-path-assistant.md) | Dotted-path assistant and sample-JSON selector | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-009](./archive/MK-009-respond-editor.md) | Respond editor and response preview | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-010](./archive/MK-010-service-strategy.md) | Service strategy and rule selection controls | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-011](./archive/MK-011-validation-save-runtime.md) | Validation, diagnostics, save, and runtime action workflow | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-012](./archive/MK-012-live-trace.md) | Live Trace panel and match-detail inspector | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-013](./archive/MK-013-replay-and-match-test.md) | Replay and match-test workflow | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-014](./archive/MK-014-rhai-scripts.md) | Rhai middleware script surface | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-015](./archive/MK-015-accessibility.md) | Accessibility, keyboard, and command palette contract | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-016](./archive/MK-016-history-external-edit-safety.md) | Local history, external edit reload, and non-destructive safety | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-017](./archive/MK-017-packaging-release.md) | Packaging, performance, and release gates | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-018](./archive/MK-018-workflow-centred-redesign.md) | Workflow-centred UX redesign | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-019](./archive/MK-019-visual-polish-design-tokens.md) | Visual polish and design tokens | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-020](./archive/MK-020-dark-theme-workspace-switcher-auto-save.md) | Dark theme, workspace switcher, auto-save, styled buttons | Superseded by RFCs MK-021–MK-037 — workflow-centred redesign series |
| [MK-031](./archive/MK-031-scripts.md) | Scripts | Withdrawn — scripts tab deferred; see ROADMAP.md |

---

## Numbering

RFCs are numbered from 000. Numbers are assigned on file creation and never
reused. Withdrawn numbers remain in `archive/`; the next RFC takes the next
sequential number.
