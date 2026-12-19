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

---

## Result — passed, 2026-12-19

**The owner ran this on a Windows 11 VM and reports all five steps passed.**
That is the first time apimokka has been *started* on a platform other than
Linux, and it closes the cheaper half of the three-platform goal: CI says the
workspace builds and its logic holds on Windows, and now a person says the
window appears, draws, accepts typing and resizes there.

**What the record does not have**, and nobody should pretend otherwise: the
step-5 number — where the window stops shrinking on Windows — was not captured,
only that it stopped. Our 880×700 floor is a Linux measurement. Worth a glance
if the VM is ever open again; not worth opening it for.

**macOS has still never had the application started on it.** CI covers it at the
same level Windows had before today. That gap is now the only one of its kind
left, and no one on this project has a Mac.
