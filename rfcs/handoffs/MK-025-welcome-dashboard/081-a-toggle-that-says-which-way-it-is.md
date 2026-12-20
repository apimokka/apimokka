# Task 081 — a toggle that says which way it is (D-73), and an edge you can see (D-74)

**RFCs:** MK-025, with MK-059 §7.1's contrast fixtures.
**Written:** 2026-12-21, architect. **Cycle:** C8. Two findings from task 080's
review, one of them yours, in the screen you have just been in.

## D-73 — the state has one carrier, and nothing tests it

My mutation at review: **draw both states with `button::secondary`**, so a
pinned row looks exactly like an unpinned one. **All 644 tests pass.** The fill
is the only thing that says a row is pinned, `pin_bubble` takes no `pinned`
argument, and so the application can lose the distinction entirely with a green
suite. Only a frame comparison would notice, and the dashboard is deliberately
not among the six.

Separately: `"Pin workspace"` is an **imperative**, so on an already-pinned row
the bubble tells the user to do the opposite of what pressing does. Japanese is
unaffected — 「ピン留め」 is a noun and reads as a name.

**Your checkbox reasoning was sound** — the label names the control, the fill
shows the state — and I am not overturning it. I am saying the label has to be
a *name* to earn it, and ours is an instruction that is wrong half the time.

1. **The label becomes state-dependent**: a second key, properly translated,
   so a pinned row's bubble says what pressing will do. Both keys in both
   locales; the wording test from task 076 applies — neither may promise
   anything the press does not do.
2. **That is also the fix for the untested state**: the bubble's text is
   reachable by the harness through `pin_bubble`, so a test can now assert that
   a pinned row and an unpinned row **differ** in something the tests can see.
   Write that test explicitly — it is the one Y1 would have failed.
3. **Keep the fill distinction.** It is the fast signal; the label is the
   defensible one. Two carriers, not one replaced by the other.

## D-74 — the unpinned button has no edge

Measured from your own English frame: unpinned fill `#F4F6F8` on the
dashboard's **pure white** ground, **1.08 : 1**. WCAG 1.4.11 asks 3:1 of a
control's boundary. Pinned measures 6.70:1. What a user sees is the emoji
floating on the page. **You raised this; it needed a number, and that is it.**

4. **Give the unpinned state a visible boundary** — the row cards beside it
   already have one, so take theirs rather than inventing. No new colour.
5. **The contrast fixtures cannot see this.** `muted_surfaces` measures text on
   a surface; `filled_control_text` measures text on a filled control; neither
   measures a control's **edge against its page**. Decide, and tell me which:
   a third sibling fixture, or an honest note that this axis is unmeasured. You
   made exactly this judgement correctly in task 075 — I would rather have your
   reading than impose mine.

## Do not

- Do not re-style the pinned button, group or re-sort rows, touch the fixture,
  or change the Tab order task 080 settled.
- Do not add a third state or a confirmation.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **Y1 re-run by you**: both states styled the same must now go **red**. Put it
   in `mutations.log` as the first row.
3. The computed boundary ratio in an assertion if you add the fixture; the
   measured number in the request if you do not.
4. **Recaptures of the dashboard**, both locales, pinned and unpinned rows in
   one frame, plus a hover frame if the rig can reach one — if it cannot, say
   so rather than inventing a path. The six default frames must not move.
5. Mutations: the label back to one key; the boundary removed; the bubble
   ignoring `pinned`.
