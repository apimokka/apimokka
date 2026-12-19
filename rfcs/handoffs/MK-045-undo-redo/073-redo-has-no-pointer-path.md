# Task 073 — redo has no pointer path (D-45)

**RFC:** MK-045. **Written:** 2026-12-20, architect. **Cycle:** C8.
**Decision: build it.** The register has carried this as "either build it or
amend the RFC", graded S3 on the grounds that *"no user is harmed; the record is
wrong"*. **I checked what the tree offers a pointer, and the grading was mine
and it was wrong.**

## What I found while deciding

- The **Undo banner is the only clickable undo** in the shell
  (`shell/view.rs:327`, `.on_press(Message::Undo)`).
- **Redo has no button anywhere.** Its only senders are the keyboard
  accelerator and the command palette's row (`palette_commands.rs:39-41`).
- **The palette itself has no visible opener**: every sender of
  `ToggleCommandPalette` is the accelerator (`accelerator.rs:128`), the modal's
  own close, or a test. No button in any screen opens it.

So a pointer-only user who clicks the Undo banner until the undo stack is empty
has **no way to get their work back**. That is not a record mismatch. It is a
dead end, and task 071 made it easier to reach, because undo now steps by a run
of typing rather than a keystroke — one click can now take back a whole word.

## Do

1. **Build the banner MK-045 specifies**: when a redo exists and an undo does
   not, the feedback banner reads *Redo available* with a **Redo** button and a
   dismiss, in the shape the existing Undo banner already has. The RFC's own
   section is the design; follow it rather than inventing.
2. **`Key::UndoRedoAvailable` is finally used** — it has been translated in both
   locales and used by nothing. No new key unless the RFC names one.
3. **`ActiveBanner` gains the variant**, and the region census gains its stops:
   the Redo button and the dismiss, exactly as the Undo banner has them, so the
   keyboard path and `regions.rs` stay one source.
4. **One rule about precedence, which the RFC does not state**: an undo banner
   wins. The redo banner appears **only** when there is nothing to undo —
   otherwise an undo and a redo banner could both claim the same strip.
5. **Both locales**, and the accelerator's display text through
   `accelerator::display`, never a hard-coded `⌘⇧Z` — D-11 was exactly that.

## Do not

- Do not add a Redo button to a toolbar, and do not give the palette a visible
  opener. Both are larger product questions; this task closes the dead end the
  RFC already designed for.
- Do not change when the Undo banner appears or how it dismisses.

## Evidence I will check

1. Gate exit 0; CI green; **the six default frames unmoved** —
   `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`. No default
   state has a redo pending, so this banner must not appear in any of them. If
   one moves, stop: that is the finding.
2. A capture of the new banner in **both locales** — this is a new visible
   surface before M6, so I want to read its words at size. Check the machine is
   quiet first (task 072 will tell you).
3. Tests: the banner appears when redo exists and undo does not, and **not**
   when both exist; the button redoes; dismiss dismisses; the region stops
   exist in both locales.
4. Mutations: show it while an undo exists; wire the button to `Undo`; hard-code
   the shortcut text.
