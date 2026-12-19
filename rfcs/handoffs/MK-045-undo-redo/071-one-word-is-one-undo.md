# Task 071 — a run of typing is one undo entry (D-48)

**RFC:** MK-045. **Written:** 2026-12-19, architect. **Cycle:** C8.
**The design decision the register was waiting for is below.** The dev team
raised this in task 048 §3 and correctly declined it there.

Today an entry is pushed whenever a stored value changes, so each digit of `17`
is its own undo step, uniformly across the delay, URL path, weight and priority
fields. `UNDO_STACK_DEPTH` is 50 and the oldest entry drops without a word, so
typing a sixty-character response body can push *"Deleted rule set"* off the end
and out of reach.

## The decision: coalesce by field identity, never by time

**A new entry merges into the previous one when both describe the same field of
the same node and nothing else has been pushed between them.** The merged entry
keeps the **original** before-value and takes the **latest** after-value. Any
other entry — a different field, a different node, a delete, a save, a revert —
ends the run.

**No idle timer, and no focus hook.** A timer makes undo depend on how fast
someone types, which is untestable without sleeping in tests and unexplainable
to a user. Focus is not in the history's vocabulary, and adding it would couple
MK-045 to the widget tree. Field identity is already there, deterministic, and
it is what the user means by "what I just typed".

## Do

1. **Coalesce in the one place entries are pushed**, not per call site. It
   applies to every text field at once — that is why this is MK-045's question
   and not a per-field fix.
2. **The merged entry's label is the field's**, unchanged. A user who typed
   `17` should see one entry naming the field, not "insert 7".
3. **Redo is unaffected in shape**: undoing a merged entry restores the value as
   it was before the run began.
4. **A test that fifty keystrokes no longer evict a structural entry** — the
   concrete loss the register describes: delete a rule set, then type sixty
   characters into a response body, then undo twice and find the deletion still
   reachable.

## Do not

- Do not raise `UNDO_STACK_DEPTH`. Depth was never the problem; granularity
  was, and a bigger stack hides it at a different length.
- Do not announce the drop when the stack does overflow. That is a separate
  question about telling the user what they can no longer undo, and I have not
  decided it.
- Do not coalesce across a value that returns to its starting point — if typing
  ends with the field as it began, the merged entry is a no-op and should not
  be pushed at all. Say which you implemented; I expect this one to be the
  fiddly case.

## Evidence I will check

Gate, CI, the six default frames, a test per field family (delay, URL path,
weight, priority, response body) showing one entry per run, the eviction test
above, and mutations: merge across different fields (wrong), keep the latest
before-value instead of the original (wrong), merge across a delete (wrong).
