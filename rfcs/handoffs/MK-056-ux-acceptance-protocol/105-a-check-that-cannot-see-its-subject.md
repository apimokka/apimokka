# Task 105 — a check that cannot see its subject (D-99)

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 104.
Review: `.git-exclude/reviewed/2026-12-29-task104-review.md`, §3 for item 1.

**No GUI runs. Nothing on the owner's machine. No application change.** Task 104 is
accepted and pushed. This finishes D-99 and asks one question in prose.

**It is a short task on purpose.** After it the rig queue is empty and the critical path
(C3/M6) waits on the owner's recruitment, not on us. Do not go looking for more rig work;
if you finish this and want something, say so and I will schedule from the register.

## Item 1 — the last `ok` the detector has no right to give

`void()` ends with `floor = max(…, default=None)` and `exact = floor is None or …`. An
**empty** window — no press, no release — therefore gives `floor = None`, `exact = True`,
`hold = 0.0`, and falls through to `ok 0.0 exact`; the call site breaks its retry on
anything that is not `pending`, so it captures.

Against task 097's own send→press-read latencies:

| Tab | send → press read | at the 0.7 s look | today |
|---|---|---|---|
| 121 | 7 ms | floor 693 ms | **void floor** ✓ |
| 111 / 117 | 655 / 657 ms | floor 45 ms → `pending` → retried | **void** ✓ |
| **103 / 105** | **1646 / 1565 ms** | **window empty** | **`ok 0.0 exact`** ✗ |

Reproduced on a fixture carrying only `repeat_info(25, 600)`: empty window → `ok 0.0 exact`;
the same look for Tab 121 → `void 692.7 3 floor`. **Three of five.**

**The fix is the rule you already applied to `unknown`:** a check that cannot see its
subject must not report `ok`. With `rate > 0` and **no press seen at all**, the keystroke is
unaccounted for — that is `pending`, not `ok`. The existing 2 s retry then does the rest: by
T+2.7 s both missed anomalies have their press, and their release, in the window.

- Rate 0 must still short-circuit to `ok` however long anything is down, so the evidence
  path cannot false-stop. Keep that property and pin it.
- **A self-test row with nothing in the window.** Today there is no row at all for an empty
  window, which is why the fixtures could not catch this; add it with repeat on (`pending`)
  and with repeat off (`ok`), and mutate the new branch away to show the row red.
- **Correct the comment.** `# a window starts before the key is sent, so a Tab's press is
  always in it` is true of byte offsets and false of time, and two of five recorded
  anomalies are the counterexample. Replace it with what is actually relied on.
- The README and `key-stress.sh`'s header may then say the probe stops on an unaccounted
  keystroke too. Not before.

That should close D-99.

## Item 2 — one question, answered in prose, with no run

D-96 killed task 096's **baseline** runs, not the probe. The general path (`ux_app_step`) is
therefore the one that actually matters for evidence, and it has braces — `repeat-rate 0`,
refused if absent — and **no belt at all**. Since task 103 it *could* have one:
`UX_APP_WAYLAND_DEBUG=1` gives the application its own wire log on any entry point.

**Should `run-configuration.sh` carry that log and check every keystroke the way
`key-stress.sh` does?** I am not asking you to build it. Answer in prose, in the review
request:

- What it would cost per six-frame run — log size and added wall time. The `d103a` run had
  `UX_APP_WAYLAND_DEBUG=1` set, so you may already know, or know roughly; **if the log was
  not kept and you would need a run to find out, say that and stop** — do not spend one.
- Whether the check can be made to mean anything on that path, given that the drive uses
  `ux_app_step`'s wait-for-a-state rather than a fixed settle, so there is no single moment
  "after the delay" to look at.
- Your recommendation, with the reason. **"The braces are enough and a belt here is not
  worth it" is a perfectly good answer** and is the one I would currently guess; I want it
  argued rather than assumed, because the braces being enough is precisely the claim nobody
  has tested.

## Not in this task, and settled

- `global_key_message_on` keeps `repeat` for Tab. Ruled at task 103, recorded in D-96.
- No escape hatch for key repeat in the rig until something needs one.
- D-98's fix: MK-028, with D-90, when the colour rules are in view.

## Decision

None needed. If item 1 turns out to need more than the one branch — if, say, the retry's 2 s
is not enough for a press read 1.6 s late once the look itself is at 0.7 s — report the
numbers rather than lengthening the wait on your own; a longer wait is a cost on a probe
that already measures slowly.
