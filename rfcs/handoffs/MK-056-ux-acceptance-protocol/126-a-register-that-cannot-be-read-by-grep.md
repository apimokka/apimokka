# Task 126 — a register that cannot be read by grep

**RFC:** MK-056. **Written:** 2027-01-02, architect. **Cycle:** C8, after 125.
Register: no D-row — **this is a defect in my own instrument, not in the application.**
Small, and deliberately the whole of it: I re-read every open row before writing this and there is
no product work schedulable before M6.

## Why

Each row's Disposition cell accretes history — the original plan, my corrections, the closure, and
what the review found. That is deliberate and I am keeping it. The cost is that **a row's current
state stopped being readable**: 59 of 68 rows mentioned "closed" somewhere in that cell, so neither
a grep nor a careful reader could tell what was outstanding.

Two harms, both already real:

* In the task 115 cycle, **four rows recorded pending work that had already shipped** — D-42, D-75,
  D-84, D-85 — and went unnoticed because nothing could list what was open.
* **D-80 read as closed to any scan**, although part (b) is deliberately held as an M6 observation
  point. That is the exact loss the register exists to prevent, and it was live until today.

I have normalised the file: every D-row's Disposition now begins with ``OPEN``, ``SCHEDULED``,
``CLOSED``, ``HELD``, ``RULED`` or ``PART``, followed by `·` and the history unchanged. The token
was inserted and nothing else touched — I verified line by line that 68 rows changed and none
changed in any way other than the insertion. The register now reads: 58 closed, 5 open, 3 held, 1
ruled, 1 part.

## What to build

**One assertion in `scripts/check-roadmap-tables.sh`:** every row whose first cell is a `D-nnn` tag
must have a Disposition cell beginning with one of those six tokens, in backticks, followed by
` · `. A row with no token, an unknown token, or a token that is not first **fails, naming the row
and the line**.

It belongs in that script rather than a new one because it is the same subject — the register's
shape — and because that script already runs in the gate, so the convention starts being enforced
without anything else changing.

**Self-test rows** beside the existing ones: a row with each valid token passes; a row with no
token fails; a row with `CLOSED` in the middle of the cell rather than at the front fails (this is
the case the whole task is about, and it is the one a careless implementation will pass); an
unknown token fails; a token without its `·` separator fails.

## Two things to get right

1. **Do not extend the check to the other tables.** 267 tables in 196 files go through this script
   and only the D-rows carry state. A check that demands a token from the risk tables or the cycle
   tables will fail the gate on its first run, and widening it is not a kindness.
2. **The token is the *first* thing in the cell.** Asserting only that a token appears *somewhere*
   reproduces exactly today's defect in a test that passes. Say in the write-up which self-test row
   fails if the check is written that loose.

## Evidence plan

Unit level, no real UI. Run the checker over the real `ROADMAP.md` and report the row count it saw,
so a check that scanned nothing cannot report `ok` — and say how many `D-` rows it found, which
should be **68**. Then the gate.

## Not in this task

Nothing. If the checker disagrees with the file I normalised, **the checker is probably right** —
report the row it names rather than editing `ROADMAP.md`, which is mine.
