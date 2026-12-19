# Task 064 — the folder is where the workspace is (D-61)

**RFC:** MK-039. **Written:** 2026-12-19, architect. **Cycle:** C8, fourth task.
**Decides your 063 hand-up.** You were right that "stop asking" is not obviously
right here, and it is not: **wire it.**

## Why this one is wired and the trace checkbox was not

Trace is a capability the user meets again in Settings, where the control is
already live, so the wizard asking was duplication. **A folder is where the
workspace is** — it is the only answer the wizard collects that has no other
home in the interface, and R2's production integration needs it.

And it is worse than ignored. `meta.path` is **displayed**: the Dashboard
(`dashboard.rs:76`) and the workspace menu (`workspace_menu.rs:90`) both show
it. A user who types `/srv/mocks` is shown `~/my-mock/apimock.toml` afterwards —
the application answers with a different value and offers no screen to correct
it.

## Do

1. **`create_workspace_from_wizard` reads the folder.** When
   `wizard.folder.trim()` is non-empty, the created workspace's `meta.path`
   is that folder joined with the config file name the fixtures already use
   (`apimock.toml`); when it is empty, today's `~/{name}/apimock.toml` stands
   unchanged. Join as text, with one separator, and do not normalise, resolve,
   expand `~`, or canonicalise anything.
2. **The three starters behave the same.** `blank_workspace`, `minimal_workspace`
   and `shop_api_mock` all set `meta.path` themselves; the override belongs in
   one place after the seed is built, not in three fixtures.
3. **A test per starter** that the path shown is the path typed, and one that an
   empty folder keeps the default.

## Do not

- **No validation, and no reinstatement of the deleted keys.** We open no files,
  so the application must not claim a folder exists, is writable, or is free of
  another workspace. Task 062's deletion of `WizardValidationFolderInvalid` and
  `…FolderHasWorkspace` stands.
- **Do not touch `WorkspaceMeta`'s shape** or the port's save path. This is the
  value a new workspace is created with, nothing more.
- Do not add a file picker.

## Evidence I will check

1. Gate exit 0; CI green on six legs.
2. The three starter tests above, plus the Dashboard and workspace-menu rows
   showing the typed path — a live-harness assertion, since neither screen is a
   rig frame.
3. **Captures:** the default six frames must still reproduce
   `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`.
4. Whatever census the change moves, moved by the same hand.

## And then, before the next task

**Walk every screen that collects a value and check it reaches something.** This
class has now produced four defects — D-47, D-59, D-60, D-61 — three of them
from one screen, and all four were found by looking rather than by a test
failing. Welcome and Dashboard have not been audited at all. Report it as a
list, not as fixes: I will decide what each one is.
