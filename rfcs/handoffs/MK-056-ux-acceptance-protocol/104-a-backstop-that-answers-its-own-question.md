# Task 104 — a backstop that answers its own question (D-99)

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 103.
Review: `.git-exclude/reviewed/2026-12-29-task103-review.md`, §5 for item 1.

**No GUI runs. Nothing on the owner's machine. No application change.** Task 103 is
accepted and pushed and **D-96 is closed** — the fix works and is proven to reach the
application. This task repairs the backstop behind it and clears two small debts.

## Item 1 — the void detector cannot see the holds it exists for (D-99)

`key-stress.py void` is right as a function. The call site defeats it: `key-stress.sh`
runs it after `sleep "$settle"` with **`settle=0.5`**, over a window about half a second
wide, and **every hold it exists for is 652.6–1000.1 ms**. At that moment the window holds
the press and not yet the release, so `longest` stays `0.0`, `repeat_info(25, 600)` is
found in the file so it is not `unknown`, and it prints `ok 0.0`. I ran it:

```
press alone           -> ok 0.0
release appended      -> void 1000.1 11
```

**It would have answered `ok` at all five of task 097's anomalies.** And the hold is lost
for good: the release arrives in a later window where `down` is a fresh dict and an
unmatched release is ignored.

The self-test case `a 653 ms Tab is VOID, with its repeats counted` passes because its
fixture carries both the press and the release — **it does not model the in-situ window.**
That is the shape of my own `no_tool()` fixture bug at task 100: a case that passed for a
reason the real call site cannot supply.

**The fix, which makes it better rather than merely correct.** A key **still down** at the
end of the window should be measured as **elapsed since its press** — a *lower bound* on
the hold. If that lower bound already reaches the delay, the keystroke is **already** void
and there is no reason to wait for a release. That is exactly what "stop before capturing"
wants, and it fires sooner than the present design could even in principle.

- Report the bound as a bound: the printed hold for a still-down key is a floor, not a
  measurement, and whatever reads it should be able to tell which it got.
- The `repeats` figure for a still-down key is likewise a floor. Say so.
- **Self-test rows, at least:** a window with a press and **no** release past the delay is
  `void`; the same under the delay is `ok`; and the existing both-ends row stays. Mutate
  the new branch away and show the new rows red — the present fixture cannot catch it,
  which is the whole point.
- `REPEAT_INFO.search(whole)` takes the **first** `repeat_info` in the file. The last one
  before the window is what is in force. One line, and it closes a question nobody has to
  ask later.
- **The prose must not outrun the code.** `key-stress.sh`'s header and the README both
  claim today that the probe stops on a keystroke whose press→release gap reaches the
  delay. Either make them true in the same commit or narrow them; do not leave a sentence
  standing that §5 disproves.

Note while you are in `void()`: it reads the whole log to find `repeat_info` and then
re-reads the window, on **every** Tab. For a 200-Tab run on a growing log that is
quadratic. Read the rate once, before the loop, and pass it in — or say why not.

## Item 2 — two precisions from the task 103 review

- `ux_nested_config_disables_key_repeat` greps for `repeat-rate 0` **anywhere** in the
  file, not inside `input { keyboard { } }`. Sound today, because
  `ux_nested_disable_key_repeat` is the only writer and writes the whole block. Tighten it
  if it is cheap; if it is not, say so in a comment beside the grep and leave it. **Do not
  invent a KDL parser for this.**
- In `the_holds_recorded_in_task_097s_run…`, `assert_eq!((1 + 11) % 4, 0, …)` and
  `assert_eq!((1 + 10) % 4, 3, …)` are assertions on literals: they cannot fail under any
  implementation. They read well as documentation and the real assertion is the
  `repeated_presses(1000.1, …) == 11` above them. Keep them if you like, but mark them as
  the comments they are — the week's own rule applies to good tests too.

## Not in this task, and settled

- **Whether Tab should filter `repeat` in the product.** **Ruled: no change.** Holding Tab
  to traverse focus repeats in the browser, GTK and Qt, so filtering it would be the
  divergence a user notices, and task 089's reasoning was right. `global_key_message_on`
  stays as it is; your two signature tests are the guard if anyone reverses this. Recorded
  in D-96's row and in the review §6 so it is not re-opened.
- **An escape hatch for key repeat in the rig.** Deliberately absent, and it should stay
  absent until something needs it. The rig never intends a hold.
- **D-98's fix.** Still MK-028, with D-90.

## Decision

None needed. If item 1's lower-bound reading turns out to interact with something in
`ux_app_step` I have not thought about, stop and say so rather than widening the change.
