# Task 061 — two places where the interface claims something untrue (D-47, D-42)

**RFC:** MK-039. **Written:** 2026-12-19, architect. **Cycle:** C8, first task.
**Why now:** the register was deferred "after M6" to protect capture evidence.
Neither of these changes a captured surface's layout, and M6's sittings wait on
people who are not found yet, so holding them buys nothing. The pair is the
register's own grouping (D-47's row: *"after M6, with D-42 — the same family"*).

## D-47 — the wizard substitutes a port and reports success

`crates/app/src/app.rs:3914` (the row says `:3800`; it moved):

```rust
let port = self.wizard.port.trim().parse::<u16>().unwrap_or(8080);
```

`80x` and `70000` both create the workspace **on 8080**, with `last_problem`
`None` and the notice *"Workspace … created."* Verified in source again today.

**Required:** an unparseable or out-of-range port **does not create a
workspace**, and the wizard says why, in the user's language. Do not invent a
vocabulary: the port field has a rejection already — the wizard's own live
validation and `FieldErrorKind` carry one — so reuse the sentence that exists
rather than writing a second way to say the same thing. **8080 stops being a
fallback anywhere in this path**; it remains the placeholder text and the
default of a *field the user has not touched*, which is a different thing.

## D-42 — two fields that can never be typed into

`screens/settings.rs:352` (log file) and `:385` (trace queue size) build
`text_input` with no `.on_input`, so iced gives them `Status::Disabled`,
`theme::text_input_style` mutes them, no reason is given, and **both are
region-cursor stops** — a keyboard user is carried to a field that cannot take a
keystroke.

**The decision is not to explain the disabled state. It is that both fields have
a home and were never wired to it:**

- **Log file** — the model has `Settings.log_file`, a `LogFile` key, a save path
  (`memory.rs:1079`) and dirty-tracking (`:1025`). The machinery is complete.
  Wire `.on_input` through the same draft/commit route the listener IP and port
  already use.
- **Trace queue size** — `Settings.trace_queue_size` exists (`settings.rs:41`,
  default 1024) and `EditCommand::TraceQueueSize` exists
  (`edit_command.rs:103`) — **and nothing in the workspace port handles it, and
  nothing dispatches it.** The screen instead renders the *live session's*
  `queue_size`, which is why it is read-only. Finish the path: handle
  `TraceQueueSize` in `memory.rs` beside the other settings keys, dispatch it
  from the field, and render the **setting**, not the session's value.

**If you find that either value genuinely has nowhere to go**, stop and tell me
rather than adding a reason line: a value a user cannot change is not a field,
and the fix would then be to render it as a labelled value and take it out of
the region cursor — a different change, and mine to specify.

## Not in scope

The disabled-reason pattern snora settled for us (text beside the control,
never a tooltip) belongs to **D-56**, not here. Nothing in this task adds or
removes a widget, changes a colour, a size or a padding.

## Evidence I will check

1. The gate, exit 0, and CI green on six legs.
2. **A probe, not only a test:** `80x`, `70000`, `0`, and an empty port through
   the wizard — what the workspace list holds afterwards and what the notice
   says, in both locales.
3. A test that fails if `unwrap_or(8080)` returns to that path.
4. For the two fields: typing into each, saving, and the save-diff drawer
   listing the change — the same route the listener port takes today.
5. `-02-settings.png` from `scripts/ux/run-configuration.sh --theme light`
   compared with the frame in
   `.git-exclude/release-evidence/2026-12-19-snora-0-73-bump/` — the two fields
   stop being muted, which **is** a pixel change, so I want it shown rather than
   discovered later. Nothing else in that frame may move.
