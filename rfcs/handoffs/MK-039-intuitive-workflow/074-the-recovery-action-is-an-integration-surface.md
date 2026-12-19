# Task 074 — the recovery action tells the truth, and the record says what it is (D-54)

**RFC:** MK-039, with MK-053 and MK-065. **Written:** 2026-12-20, architect.
**Cycle:** C8. **Decision: keep the path, fix the lie in it, and make the
record say why it has no producer.**

The register asks "build it or delete it". Both are wrong here, and the reason
matters for everything else in this family: **the three constructors that set a
recovery label — `port_in_use`, `save_failed`, `trace_disconnected` — describe
conditions this application cannot produce by design.** We run no server, write
no file and connect to no trace transport. They are not dead code; they are the
integration surface, waiting for the producers R2 brings. Deleting them means
rebuilding them at integration; leaving them unexplained means the next reader
files the same defect again.

But one part of it **is** a defect today.

## Do

1. **`Message::ProblemAction` must stop switching to Settings unconditionally**
   (`app.rs:720`). A problem carrying a *Retry* label currently opens Settings.
   The action's target belongs to the problem, not to the handler: give
   `FriendlyProblem` the action it means, and let the handler dispatch it. One
   variant per existing label is enough — do not invent a third.
2. **Write down what the surface is**, where a reader meets it: a comment at
   `FriendlyProblem`'s recovery fields, and a line in MK-039 §2, saying these
   producers arrive with production integration and that the test constructors
   are deliberate. Cite D-54 so the register row and the code agree.
3. **`FieldErrorKind::WrongJsonType` stays**, for the same reason — a production
   adapter reading a real config can produce it, and MK-065's recorded table
   already pins it as `Never("no producer anywhere (D-54)")`. **Change that
   row's note** to say *why* there is no producer rather than only that there
   is none. By hand, in the table, as MK-065 requires.
4. **Keep both `Key::ErrorActionRetry` and `Key::ErrorActionOpenSettings`.**
   They are reached by the rendered path under test. This is **not** the D-8
   shape, and saying so in the register row is part of the task.

## Do not

- Do not delete the constructors, the keys, the error kind, or the region stop.
- Do not add a production producer for any of them. No server, no file, no
  transport — that boundary is not this task's to move.
- Do not touch MK-065's other 48 rows.

## Evidence I will check

1. Gate exit 0; CI green; the six default frames unmoved.
2. A test per label: a problem carrying *Retry* does **not** open Settings, and
   one carrying *Open Settings* does.
3. The recorded table's diff, read by hand in both locales.
4. Mutations: the handler ignoring the problem's target again; the *Retry*
   target pointing at Settings.
