# Task 076 — the trace switch tells the truth (D-62)

**RFCs:** MK-039 (the Trace screen), with the Settings control.
**Written:** 2026-12-20, architect. **Cycle:** C8, the last item before M6's
sittings. **Found by your own audit in task 064**, and it contradicted my task
063, which removed the wizard's duplicate partly on the claim that the Settings
control was live. It is not. The removal stands on the flow argument; this task
makes the claim true.

Today `prototype.trace.enabled` is written (`app.rs:1861`), read back by the
checkbox (`settings.rs:379`), and **read by nothing else**. A participant who
turns tracing off and then watches events arrive meets a contradiction, and M6
participants will be in Settings.

## The specification, and it is not the one the register sketched

My register row said *"an empty state, not a hidden tab"*. I wrote that without
reading the screen, and it is wrong in the common case. **Turning recording off
stops new events; it does not erase what was already observed.** Hiding a list
of real past matches would destroy information the user can still use, and
calling it empty would be a second falsehood on top of the first.

So, three cases, and the second is the one that matters here:

1. **Tracing on** — exactly as today. No change.
2. **Tracing off, events already observed** — the events **stay listed**, with a
   plain strip above them saying recording is off and where to turn it on. The
   list is history, and the strip is what stops it reading as live. In this
   application `mock::sample_trace_events()` is always populated, so this is the
   case a participant will actually meet.
3. **Tracing off, no events** — an empty state that names the cause. **Not**
   `Key::TraceEmptyMessage`, which says *"No requests observed yet. Trigger your
   app or curl…"* — advice to go and make a request that will not be recorded is
   worse than silence. A new key, in both locales.

**The tab is never hidden.** A control that makes a tab vanish teaches people
the feature is gone rather than paused.

## Also

4. **The rule editor's "Recent trace activity" footer** has the same
   contradiction, and the same answer: with recording off it must not imply a
   live view. `Key::RoutesNoRecentMatches` ("No recent matches for this rule.")
   has the `TraceEmptyMessage` problem in miniature. Treat the footer's two
   cases as the screen's.
5. **Leave `matched_by_latest_trace` alone** — the tick records that a rule
   matched a past event, which stays true when recording stops. Do not clear
   it, and do not make it depend on the flag.
6. **Say nothing the application cannot do.** No event arrives in this
   application whether the flag is on or off, so no copy may promise that
   turning it on will bring events. Describe the switch, not an outcome.

## Do not

- Do not hide the Trace tab, or disable it, or move it.
- Do not clear, filter or reorder the events when the flag changes.
- Do not touch the Settings checkbox's own wiring. It is correct; it was simply
  alone.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. Tests: the strip appears with the flag off and events present and the events
   are **still all listed**; the new empty state appears with the flag off and
   none; today's `TraceEmptyMessage` still appears with the flag **on** and
   none; the footer's two cases; both locales for every new string.
3. **Captures**: the Trace screen with recording off, in both locales, read at
   size. Machine quiet first. **The six default frames must not move** — the
   flag defaults to on, so a moved frame means the default path changed.
4. Mutations: the strip shown while recording is on; the events dropped when it
   is off; the new empty state reusing `TraceEmptyMessage`'s words.
