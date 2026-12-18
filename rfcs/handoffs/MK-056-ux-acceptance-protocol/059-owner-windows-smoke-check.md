# Task 059 — does it come up on Windows at all? (owner, ten minutes)

**RFC:** MK-056 (L1/L2 boundary). **Written:** 2026-12-19, architect.
**Yours, because only you have a Windows machine.** Not before task 058 has
turned CI green — until then you would be testing a tree whose own tests fail
there, and a failure would tell you nothing.

**What is already known and what is not.** CI builds the workspace and runs 560
tests on `windows-latest` under stable and 1.91. It has never *started the
GUI* — no CI runner has a window. So the open question is narrow: does the
window appear, draw, and respond on Windows.

## Do this, and stop when ten minutes are up

```powershell
git clone <this repo>; cd mockup-git     # or pull on a clone you have
cargo run -p apimokka
```

1. **Does a window appear at all**, and roughly how long after the command.
2. **Is the first screen readable** — text not clipped, boxes not overlapping.
3. **Click through three screens**: the mode picker, then Guided, then make a
   workspace with the default starter.
4. **Type into one field** — any text field — and confirm characters appear in
   the order you typed them.
5. **Resize the window smaller** until it stops shrinking, and note roughly
   where it stops.

## What to tell me

One line per step above, plus a screenshot of the first screen if one is easy.
**"It did not build"** or **"the window never appeared"** are complete answers
and the most valuable ones — do not debug it, that is ours.

## What this is not

Not a UX session, not an evidence level, not something anyone is judged on.
Three platforms are a stated project goal and two of them have never had the
application started on them; this closes the cheaper half of that gap for the
price of a coffee. If it does not fit today, it waits — nothing downstream of it
is dated.
