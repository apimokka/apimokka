# Task 077 — Pause what is not running (D-69), and a strip of a piece with its page (D-70)

**RFC:** MK-039, the Trace screen. **Written:** 2026-12-20, architect.
**Cycle:** C8, the last item before M6. Two small things in one screen, so it
is captured once.

## D-69 — `trace_paused` is D-62 again

Your task 076 capture shows the Pause button one row above the new strip. It is
written at `app.rs:1539`, initialised at `:614`, and **read by exactly one
site: its own caption** (`screens/trace.rs:76`). No list, filter or stream
consults it. So with recording off the screen offers to pause a stream it has
just said is not running, and a participant who presses it sees *Pause* become
*Resume* and concludes it worked.

**Do not delete the button.** Pause has a real meaning the moment a live stream
exists, and R2 brings one — the same reasoning as task 074's recovery actions.

1. **With recording off, Pause cannot be offered.** Disabled, not hidden: a
   control that vanishes teaches people the feature is gone. Its reason must be
   legible — if a disabled button cannot say why in this toolkit, the strip
   already on the page is the place to say it, in one clause, not a second
   sentence.
2. **With recording on, say what it will do**, where a reader meets it: a doc
   comment on `trace_paused` naming D-69 and saying the live stream arrives
   with integration, so the next reader files neither a defect nor a deletion.
3. **If toggling it while recording is on cannot be observed at all** — and I
   believe it cannot, since `mock::sample_trace_events()` never changes — then
   decide one of two and tell me which: either the caption stops flipping
   (nothing happened, so nothing is claimed), or it keeps flipping and the
   screen says plainly that no events are arriving. **Your call; I want the
   reasoning, not a preference.**

## D-70 — the strip's shape

It reuses `chip_style`, whose radius is made for a short chip, and spans the
list's full width on a page of square-cornered cards. **You raised this
yourself**, which is why it is a numbered task and not a note.

4. Give the strip the **event cards' own radius**, from the same token they
   read. Nothing else changes: not its colour, its position, its words, or when
   it appears.

## Added 2026-12-21, from task 081's review — one judgement, not two

6. **The unpinned pin toggle's outline is square beside rounded row cards.**
   Task 081 read "take the cards' border" as colour and width and kept the
   button's own radius, which is a defensible reading and looks fine; it is
   still a visual inconsistency on the first screen a participant meets. Decide
   it **with D-70's pill-shaped strip above**, because both are the same
   question — a container borrowing part of another's shape — and I would
   rather have one answer applied twice than two answers that differ.
   `screens/dashboard.rs`, `theme::pin_toggle_style`. If your answer is "leave
   the radius alone", say why and leave it; this is not a change I am ordering.

## Do not

- Do not touch the three cases task 076 built, their keys, or the wording test.
- Do not change the filter, Clear, the event rows, or `matched_by_latest_trace`.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. Tests: Pause is disabled with recording off and enabled with it on; whichever
   caption rule you choose, pinned in both locales; the strip's radius read from
   the card token rather than a literal.
3. **One capture pair**: the Trace screen with recording off, both locales, so I
   can read the disabled Pause and the new radius together. The six default
   frames must not move.
4. Mutations: Pause enabled while recording is off; the radius hard-coded; the
   doc comment's claim contradicted by making `trace_paused` read somewhere.
