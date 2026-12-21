# Task 084 — a floor the bar fits in (D-35, D-76)

**RFCs:** MK-027, with MK-056 (task 082 set the floor this task moves).
**Written:** 2026-12-21, architect. **Cycle:** C8.

**Your measurement in task 083 overturned my requirement, and the number it
overturned was mine.** 880×700 came from task 041's audit, which never
exercised a pending chip *and* the Reload/Restart button together. You did, and
the bar leaves the name 2–48 px there — so it shows `"…"` and nothing else,
precisely when a user is about to reload or restart a server. The floor is
wrong, not the name.

## Do

1. **Raise `MIN_SIZE`'s width**, in `main.rs`, to the smallest multiple of 16 at
   which **the worst reachable bar state leaves the name at least 8 em**
   (144 px at `size::SECTION`), measured by the same headless method you built.
   Keep the height at 700 — nothing in your measurement touched the vertical.
   **Do not take my arithmetic for it**: my own estimate says somewhere near
   1024, and yours is the one that goes in the comment, with what it was
   measured against, as `MIN_SIZE` already does.
2. **One budget replaces three.** Derive it from the worst state at the new
   floor and apply it in every state, so the name's cut length no longer
   changes as chips come and go. That is better than what my rules forced on
   you in 083, not merely simpler.
3. **The over-full list must become empty**, and the test that records it
   becomes the assertion **"no cell is over-full at the floor"** — in all
   locales, server states and sequences. Then **remove the `#[cfg(target_os =
   "linux")]`** I put on it (`29d01e9`) and on `the_named_rooms_are_what_the_bar_has`
   (`1faeff8`), and let all six CI legs check it. A property that holds with
   headroom is one no font table can disagree about; that is the point of the
   headroom.
4. **If any leg still disagrees at the new floor, stop and tell me.** It would
   mean the headroom is not enough for some platform's fonts, which is D-76's
   real question and worth more than finishing this task on time.

## Do not

- Do not change the launch size (1280×720), the height of the floor, or
  anything in `scripts/ux/`.
- Do not shrink, wrap or re-order the buttons or chips. If the new floor still
  cannot hold them, say so — **that** would be the moment to reconsider the
  chip's content, and it would be my decision, not a patch.
- Do not touch `name_fit.rs`'s class table. It is sound and I am not reopening
  it.

## Evidence I will check

1. Gate exit 0; clippy exit 0; **CI green on all six legs**, which is the
   substance of item 3, not a formality.
2. **Recaptures at the new floor**, both locales, with the same wizard-created
   long name: the busiest bar you can reach — ideally server running with a
   saved Reload or Restart pending — showing every control inside the bar and a
   name that still reads. If reaching that state in the rig needs starting the
   server and saving a port change, build it; it is the state this whole task
   exists for. **If you cannot, say which state you did reach and why.**
3. The six default frames unmoved.
4. Tests: the single budget; the name's drawn length identical across bar
   states; the floor's constant equal to what the measurement returns.
5. Mutations: the floor back to 880; two budgets reintroduced; the emptiness
   assertion inverted.
