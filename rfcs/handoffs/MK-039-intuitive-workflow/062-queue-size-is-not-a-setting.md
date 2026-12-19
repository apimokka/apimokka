# Task 062 — queue size is not a setting (D-42's second half, D-59, four dead keys)

**RFC:** MK-039. **Written:** 2026-12-19, architect. **Cycle:** C8, second task.
**Decides the stop you raised in 061**, and I checked the ground myself before
deciding: `WorkspaceRootKey` has **14 variants and no trace key**; the engine's
own `RootSettingKey` (`apimock-config 6.0.0`, `view.rs:535`, 17 variants) has
`TraceCaptureBody` and `TraceMaxBodyBytes` and **no queue size**; and
`trace.queue_size` is read in **one place, to render it** (`settings.rs:395`).
Nothing consumes it.

## The decision

**Queue size stops being a field.** All three options in your report are
refused, the cheap one included: wiring it like the neighbouring checkbox would
produce a control whose only effect is to store a number nobody reads, and **a
control that changes nothing is a worse lie than a muted field** — the same
defect wearing a coat.

### 1. Settings — render the value, not an input

Replace the `text_input` at `screens/settings.rs:385` with the same labelled
value presentation the screen already uses for a readout, keeping
`Key::SettingsTraceQueueSize` as its label. **Take `SettingsField::QueueSize`
out of the region cursor's stops** — a keyboard user must not be carried to
something that is not a control. `region_cursor.rs:1721`'s test name
(`settings_log_file_and_queue_size_are_reachable_but_enter_is_a_noop`) stops
being true; rename it to what it then asserts, and assert the *absence* of the
stop rather than deleting the test.

### 2. The wizard — stop asking (D-59)

`screens/wizard.rs:260` collects a queue size and `create_workspace_from_wizard`
drops it: the user types a number and nothing anywhere receives it. That is the
silent discard task 061 just closed for the port, so it does not survive here
either. **Remove the field and `Message::WizardSetQueueSize` with it**, and
`WizardState::queue_size`. A new workspace cannot carry a value the model has no
place for; asking for it is the defect.

### 3. The four dead keys

`WizardValidationNameRequired`, `…FolderInvalid`, `…PortInvalid`,
`…FolderHasWorkspace` exist in `keys.rs`, `en.rs` and `ja.rs` and **nowhere else
in the workspace** (verified). Delete all four, both translations each. Task 061
correctly left them; they are the wizard's abandoned validation vocabulary and
the recorded table replaced it.

## Not in scope

The **Enable trace** checkbox. It edits prototype state with its own undo entry
and reaches neither the port nor the save-diff — the same shape as queue size —
but unlike queue size its effect **is** observable in the trace screen, so it is
a control, not a readout. Leave it.

## Evidence I will check

1. Gate exit 0, CI green on six legs.
2. A region-cursor assertion that queue size is **not** a stop, and that the
   stop before and after it still chain (no gap in the walk).
3. The censuses updated by the same hand as the change: `control_census` for
   `settings.rs` and `wizard.rs`, `headless_derived`'s untypable list (queue
   size leaves it by ceasing to be a field, not by becoming typable), and the
   key census for the four deletions.
4. **Captures:** `--theme light` default (1280×720) **and** the Expert/1200
   configuration task 061 used. The default frames must stay byte-identical to
   `bc761195cd8ca5341c087c80eac4da8b` and its siblings; in Expert, I expect the
   queue-size row to change shape and nothing else to move. Show the box.
