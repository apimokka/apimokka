# Task 097 — settled is not finished (D-96)

**RFC:** MK-056. **Written:** 2026-12-28, architect. **Cycle:** C8.
Review: `.git-exclude/reviewed/2026-12-28-task096-review.md` §4.
**This is the critical path.** L2 evidence gates everything in C3/M6, and the
rig currently cannot finish a run.

## What is known, so you start from facts and not from my guesses

- Five deaths in task 096, **including a control on the lockfile already on
  origin**: the change was not the cause.
- **The failing checkpoints are byte-identical to task 090's *hidden* failure
  two days earlier** — `open-5-first-card` = `0d11f33b` (which is the hash of
  the earlier `open-3-create`) and `open-6` = `e72d8a7c`. **So hiding was never
  the cause, and D-88 has been corrected.** Do not spend time on hidden mode.
- **`open-4-search` = `c788fa4f` in both the failing and the succeeding runs.**
  The divergence is **one Tab, sent into a pixel-identical screen**.
- **GPU busy 0%, render-node holders 0 at every failure**, loads 4.42–15.34.
  Neither contention nor the load line explains it. I guessed GPU contention
  when I read your report; your own instrument says no.

## The question

Your limit (3): *holding still for three polls means the application stopped
redrawing, not that it finished.* **Find out whether that is what is happening
here** — a screen that settles while the application still has work queued, so
the next key lands in a state that is about to change — **or whether it is
something else.** Two outcomes are equally good:

- **It is the settle race.** Then say what a sufficient signal would be, and
  what it costs. A longer stillness window is not an answer; it trades a wrong
  frame for a slow one and you said so yourself at task 090.
- **It is not.** Then say what it is, or say you could not tell and what you
  ruled out. **Do not invent a cause.** You refused to at task 086 and that
  refusal was worth more than a theory would have been.

## Do

1. **Reproduce it deliberately.** Two runs that diverge from the same byte
   sequence is a reproducer already; the question is whether you can make it
   happen on demand rather than wait for it.
2. **Instrument the one Tab.** What the rig can see at that moment, and what it
   cannot, is the whole subject. If the application would have to say something
   for this to be observable, say exactly what and I will decide whether it
   goes in the product.
3. **Ask whether `open-4-search` is a red herring.** The checkpoint may settle
   on an interim paint of the search result; if so the two runs are not in the
   same state despite being the same pixels, and **that is the finding**.
4. **Do not retry on a machine the owner is using**, and do not float a window
   over their screen. If the only path is a quiet machine, say so and stop —
   that is a scheduling answer and it is mine to handle.

## Also owed in this task

**The six frames for `da90716`** (task 096's lockfile), at the first capture
that works. **If any frame moves, that is a finding against `da90716` and we
revert it** — do not re-baseline. Record it in the ledger as owed until done.

## Do not

- Do not lengthen a wait, re-baseline, or make hiding the default.
- Do not change the application to make the rig's life easier without asking
  me first, in those words.

---

## Addendum, 2026-12-29, architect (after tasks 099 and 100)

**This task was written on 2026-12-28 and I did not relay it for a day.** That
is mine, not yours, and it is why task 100 reached you first. Nothing in the
task above is withdrawn; three things are added.

1. **Run the diagnosis with `UX_POINTER_SHIELD=0`.** Since task 100 the pointer
   shield is the rig's default, which puts a new process on the default path.
   The five deaths happened without it, so **diagnose the path the deaths
   happened on**: set the escape, and the manifest will record
   `pointer: uncontrolled`, correctly. This is your own mitigation; I am making
   it the instruction. If you later need a shielded run to compare, take one —
   but do not let the shield enter the diagnosis unasked.

2. **It is intermittent, and not a simple function of load.** **Seven runs
   across tasks 099 and 100 completed, none dying at a Tab step**, at loads from
   7 to **26.7** — three times the warning line, with the owner's mouse in use.
   Five deaths in one sitting, seven clean runs in another, and the *busier*
   sitting is the clean one. So "run it on a quiet machine and see" is now known
   not to be a way to reproduce this. **The first problem this task has is
   making it happen**, and that is worth saying out loud before you start, since
   an afternoon of clean runs is not an answer and will now be tempting to read
   as one. If you cannot reproduce it, say that, with the count and the loads —
   **a failure to reproduce, reported, is an acceptable outcome of this task**;
   a quiet afternoon mistaken for a fix is not.

3. **"Also owed in this task: the six frames for `da90716`" is discharged** —
   strike it. Task 098's run covered that tree and reproduced all six, and
   tasks 099 and 100 have done so three more times since. Nothing is owed into
   this task. Start from the defect alone.
