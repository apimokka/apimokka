# Task 069 — five operator cases the engine has supported all along (D-65)

**RFC:** MK-052, amended. **Written:** 2026-12-19, architect.
**Cycle:** C4, after 068. **Not a tag blocker** — it widens what we verify
rather than correcting a falsehood, and widening deserves its own review.

Your §4 is the finding of the week, and I checked it myself in the registry
before writing this: `rule_op.rs` and `headers/header_operator.rs` are
**byte-identical between 6.0.0 and 6.4.0**, `RuleOp::EndsWith` and `::Regex`
exist in both, `HeaderOperator::{Exists, Absent}` in both, and body `Regex`
calls `regex::Regex::new` at `body_operator.rs:313-317` in both. **So Test Rule
has been reporting "unable to verify" for five cases the pinned engine could
already verify** — since 5.11.0, by your dating, which means MK-052's list was
true when written against 5.10.0 and went stale under us. MK-060's re-pin could
not catch it, because our mapping refuses before the engine is ever called.

MK-052 set the condition itself: *"Support may expand only after an executable
engine artifact with the required primitive is explicitly adopted and its
positive/negative matrix is reviewed."* The artifact is adopted. The matrix is
what this task is.

## Do

1. **Map the five cases** in `match_test/engine.rs`: URL `EndsWith` → to the
   engine's `RuleOp::EndsWith`; header `EndsWith`, `Regex`, `Exists`, `Absent`
   → the corresponding `HeaderOperator`; body `Regex` → `BodyOperator::Regex`.
   Always the engine's own variant; never a reimplementation of the semantics.
2. **A positive and a negative case for each**, as MK-052 requires, in the
   existing matrix tests. For the two regex cases include one that a literal
   containment test would pass and a real regex fails, and one the reverse, so
   the test proves which engine is running.
3. **Amend MK-052's table and its surrounding prose** — the rows become
   Supported, with a dated note saying the list was accurate at 5.10.0 and that
   the primitives arrived in 5.11.0, unnoticed until task 065. Do not delete the
   history; MK-052 is a record.
4. **Check the i18n keys** that only existed to explain these refusals. If a key
   becomes unreachable it is dead and goes, with the typing matrix updated.

## Do not

- Do not add an operator the engine does not have, and do not extend the Rule
  editor's offering: this task changes **what we can verify**, not what a user
  may configure.
- Do not touch URL percent-decoding or dot-segment normalisation (**D-67**,
  after the tag).
- Do not alter the "unable to verify" wording itself. Fewer cases will reach it;
  the sentence stays.

## Evidence I will check

Gate, CI, the six frames, the matrix additions, and a mutation per case — ten
reds, one per positive and one per negative. If any case cannot be mapped to an
engine variant, **stop and report it**: that is a finding, not a blocker to work
around.
