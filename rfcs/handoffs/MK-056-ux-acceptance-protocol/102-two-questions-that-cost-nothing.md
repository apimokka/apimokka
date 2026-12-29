# Task 102 — two questions that cost nothing (D-96, D-98)

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 097.
Review: `.git-exclude/reviewed/2026-12-29-task097-review.md` §4.

**No GUI runs. Nothing on the owner's machine. No application change.** Both
questions here are answered by the headless path, and both have to be asked
before I will spend any more of that machine on D-96.

If either turns up the cause outright, stop and report it — do not carry on to
the other.

## Why this, and not the instrumented probe you asked for

Your probe found that every D-96 anomaly is the same transition: **Search → Tab**.
Reading the view function says why that is the only place it *could* show up:
`screens/dashboard.rs` reads `focused_region` at lines 24, 74 and 76, and never
for the search field, whose only indicator is its native focus ring. So the
frame at that stop is identical whether `focused_region` is
`Some(DashboardSearch)`, `None`, or something outside the Dashboard's four. That
is **D-98**, and it means your classifier's "Search" is a class of model states,
not a state — so the model may already have been wrong when the Search frame was
taken, and the Tab after it is merely where the wrongness became visible.

Meanwhile `focused_region` has six writers (`app.rs` 1846, 1851, 1905, 4414,
4438, 4683) and the application's only subscription returns `None` for every
event that is not a `KeyPressed`, so **nothing reaches `update()`
asynchronously**. A model that can only change on a key, under a key stream your
wire log shows to be clean, ought to be deterministic. It is not. One of those
statements is false, and the cheapest way to find out which is to drive the model
without a compositor in the room.

## Part 1 — can the model diverge at all?

Drive the model headlessly through the sequence the rig sends: a fresh Guided
launch, through to the Dashboard, then Tab round the four stops many times.
**Assert `focused_region` after every single Tab**, against the order
`regions.rs:1337` declares.

- If it never diverges over a large number of Tabs, **that is a real result**:
  the cause is not in `update`'s own logic, and must involve something the
  headless path does not have — a real event stream, widget focus, the window,
  or the compositor. Say so, and say what the headless path does *not* cover, so
  the next step starts from a smaller space.
- If it does diverge, you have it without a compositor. Report the sequence that
  does it and stop; the rest of this task can wait.

Two things to vary, because they are the parts of the real sequence a headless
drive might otherwise skip: **how the Dashboard is entered** (the path the rig
takes, not a direct construction), and **whether the search `text_input` is
focused**, since the real run always has it focused at that stop.

Do not simulate a defect you have not seen. If you find yourself injecting a
message the rig cannot send to make it fail, you have left the question.

## Part 2 — pin the blind spot, so it is recorded rather than rediscovered

A test asserting that the Dashboard's view output is **identical** with
`focused_region = Some(Region::DashboardSearch)` and with `focused_region = None`,
everything else equal.

This is an unusual test: it asserts a **defect**, deliberately, so that D-98's
fix has something that notices. **Write it so its failure is the signal** — name
it for what it pins, and say in the test's own words that when D-98 is fixed this
test must be inverted, not deleted, exactly as you did for the shield's guard.

Two notes on making it mean something:

- `inspect` collects text and bounds. If that does not carry the border colour,
  it will pass whether or not the ring is there, and you will have written an
  assertion a wrong implementation also satisfies — the thing we keep catching.
  **Establish what the comparison can actually see before you trust it**, and if
  it cannot see a border colour, say so plainly and pin what it *can* see, with
  the limitation in the test's doc comment.
- Prove it is not vacuous the way you have been: mutate the product so the search
  field *does* take a cursor style, and show the test goes red. Revert.

## Not in this task

- **D-98's fix.** It is a product change, it will be its own task with the
  designer's colour rules in view, and it changes what your probe's "Search"
  reference frame looks like. Not from here.
- Any GUI run, instrumented or not. When these two are done, come back with what
  they said and I will authorise runs with a count and a time if they are still
  needed.
- The application. Including a temporary trace: that was correct for one run, and
  this task does not need one.

## What I expect back

A short report, no frames: what Part 1 did and did not show, the test from Part 2
with its mutation evidence, and — if Part 1 came back clean — **your list of what
the headless path cannot reach**. That list is the next task.
