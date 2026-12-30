# Task 115 — two jobs that cannot queue together, and a gate nobody can forget

**RFC:** MK-054 (the gates). **Written:** 2026-12-30, architect. **Cycle:** C8, after 114.
Register: **D-104** (part 1), **D-103** (part 2), plus two nits recorded on D-100 and D-102.
Authorised by the owner, 2026-12-30.

**Nothing under `crates/` changes**, so the full gate is owed but the supersession argument holds
for CI — and part 1 is the fix for the very thing that would otherwise block it. Its proof is not
the gate: it is the **shape of the next run**, which is why the acceptance evidence below is an
API read and not a green tick.

---

## Part 1 — D-104: the macOS pair must not queue at the same time

Measured on run `52732563269` (`ada9c46`), five cancellations out of five, each **901 s to the
second**, none with a step run. **What is proven five times** is the ceiling: a macOS job that has
not been given a runner is cancelled at 901 s. **What rests on one observation** is the cause —
attempt 2 created both macOS legs in the same second, `stable` got a runner and finished in about
seven minutes, `1.91` waited out the full 901 s. Treat the first as fact and the second as the
working explanation; the fix below helps under either, because it replaces two concurrent waits
with one wait at a time.

**Split the macOS cells into their own job with `max-parallel: 1`.** Not `needs:` between two
hand-written jobs, and **not** one macOS job running both toolchains in sequence — I costed both
and this one is the only shape that keeps every true sentence true:

- `build-and-test`: the existing job, matrix `[ubuntu-latest, windows-latest] × [stable, "1.91"]`
  → four legs, unchanged.
- a macOS job: matrix `["1.91", stable]` with `strategy: max-parallel: 1`, `runs-on: macos-latest`
  → two legs that **cannot be queued concurrently**, because `max-parallel` is per job.
- Keep `name: ${{ matrix.os }} / ${{ matrix.rust }}` producing the **same six leg names**. Set
  `os` in the macOS job's matrix (or hard-code the name) so the printed names do not change.
- `fail-fast: false` stays on both. Under `max-parallel: 1` a failing first cell must not cancel
  the second.
- **Run the MSRV cell first.** It is the one that has never executed, and whichever cell runs
  second is the one that eats a queue wait if capacity is short.

**Why not the five-job shape.** Collapsing macOS to a single job running both toolchains uses one
runner instead of two, which is tempting — but *"six legs"* is the programme's vocabulary, and I
inventoried it before choosing: `ROADMAP.md:183`'s live cadence diagram says **CI six legs**, and
roughly fifteen accepted handoffs record acceptance *"on all six legs"*. Those handoffs are
records and must not be rewritten. A five-job CI would make every one of them ambiguous to the
next reader, to save one runner on a job that already has its answer. The vocabulary follows the
facts, and under this shape the facts are still six.

**Two things I checked so you do not have to, and one you must.**

- `scripts/ci-run-status.sh` needs **no change**: it iterates whatever jobs the run has and
  classifies each by `steps == 0` and its conclusion — it hard-codes no count and no name. Do not
  "fix" it. Confirm it prints six rows after the change; that is the point.
- The live sentence this falsifies is `.github/workflows/gate.yml:8` — *"ci.yml is a six-leg
  build-and-test **matrix**"*. It stays six legs and stops being one matrix. Amend it in the same
  commit, saying why there are two jobs, with the 901 s number in it, so nobody simplifies it back.
  `docs/src/development-and-gates.md:550` and `ROADMAP.md:640` also say "six legs" and are
  **records of specific runs** — leave both alone.
- **The duplication is yours to judge.** Two jobs means the step list appears twice, byte-identical
  (the CJK font step is already `if: runner.os == 'Linux'`, so it costs nothing on macOS), and two
  step lists that must stay the same are how legs drift apart. Either keep them duplicated with a
  comment that they must match, or factor them into a composite action under
  `.github/actions/`. I am not choosing for you: say which you did **and why**, and if you
  duplicate, say what would catch a drift.

**The acceptance evidence is the next run's shape, not a tick.** After the push, read the two
macOS jobs' `created_at` and `completed_at`
(`gh api repos/apimokka/apimokka/actions/runs/<id>/jobs`) and show that the second was **created
after the first completed**. A green six-leg run alone does not prove it — a run where capacity
happened to be plentiful would look the same. If the first macOS cell starves anyway, that is
still a result: it tells us the ceiling is not about concurrency at all, and I want the numbers
rather than another re-run.

---

## Part 2 — D-103: the commit-message rule becomes a gate

This register records the 400-character rule broken at `b37056a` (471) and `7cf0c61` (407), names
the cause — *measuring is not gating* — and declares the remedy to be
`scripts/check-commit-message.sh` used as a gate *"or linked as a `commit-msg` hook"*. The remedy
is not itself gated: no hook is installed, no hooks directory is tracked, `core.hooksPath` is
unset, and the install line is a comment inside the script. It has been broken twice more since —
**task 112 at 424**, which reached me and which I amended, and **task 114 at 410**, which you
caught and reported. Both were stopped by somebody remembering.

**Add a step to `gate.yml` that checks every commit message in the push**, through the script that
already exists — do not reimplement the limit, and do not change the script's interface.

- The range on a `push` event is `${{ github.event.before }}..${{ github.sha }}`. Two cases need
  deciding and stating, not discovering: **a new branch**, where `before` is all zeros, and a
  **force-push**, where `before` may no longer be an ancestor. Pick a defined behaviour for each
  (checking only `github.sha` is a defensible answer for both) and write it in the step, with its
  reason. For `pull_request` events, say what you do rather than letting the expression evaluate
  to something empty and pass by vacuity — **that is this cycle's own rule**, and a message check
  that silently examines zero commits is exactly the shape of it.
- `actions/checkout@v4` fetches one commit by default. The step needs enough history for the range
  to resolve; `fetch-depth: 0` is the simple answer and this repository is small.
- **Print what it checked.** One line per commit — the short hash and the character count — so a
  run that examined nothing is visible, the way `check-roadmap-tables.sh` prints its counts.
- A hook is the **weaker** half and is optional here: per-clone and opt-in, it binds nobody who
  skipped the install step. If you ship one, ship it tracked (`scripts/hooks/commit-msg`) with the
  one-line install documented, and say plainly that CI is the gate and the hook is the convenience.

---

## Part 3 — the two nits from task 114

- `scripts/check-roadmap-tables.sh`'s header says a missing `git`, `awk` **or `grep`** is a death
  and that *each* is pinned by the self-test. The `grep` one is not pinned — only `awk` exercises
  that loop. The behaviour is right (I ran it with a `PATH` holding only `awk`:
  `required utility not found: grep`, exit 2). Either pin it or narrow the sentence to what the
  self-test actually covers.
- `widgets/mod.rs`'s doc comment breaks the pin's own test name across two lines mid-identifier
  (`…_one_` / `highlight_and_six_fields`), so a reader cannot copy or `grep` the name it is telling
  them to look at. Put the identifier on one line.

---

## What I will check when it comes back

The workflow's two jobs and six leg names; `ci-run-status.sh` untouched and printing six rows;
`gate.yml`'s header sentence true again; the message check's behaviour on each of the three event
shapes, including whichever one you chose to make it refuse rather than pass by vacuity; and both
nits. I will mutate the message check (a 401-character message in a branch pushed nowhere) and the
`max-parallel` line, and read the next run's macOS timings myself.
