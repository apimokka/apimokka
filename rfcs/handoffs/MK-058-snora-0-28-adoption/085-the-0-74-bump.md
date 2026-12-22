# Task 085 — the 0.74 bump

**RFC:** MK-058 (adoption), under the standing practice set with C7's
conditional authorization. **Written:** 2026-12-22, architect. **Cycle:** C8.

**This is a version string and a confirmation, and I have already done the
first half so that you do not repeat it.** snora 0.74.0 is published. Its three
headline items — the writing-direction argument on `design::button`'s `_maybe`
variants, `design::chip::filter` and the two `control`s; disabled widgets no
longer faded and **44 px wider**; a new `snora::text_input` — are all in widgets
**we do not instantiate**. The notice paragraph in MK-058 records the
assessment; what follows is only what is left to do.

**What I ran, on 2026-12-22, in the worktree, and reverted:** `Cargo.toml`'s
`snora = "0.73"` → `"0.74"`, `cargo update -p snora`, then the full gate.
**My lockfile claim here was wrong — see the decision file of 2026-12-23**;
`Cargo.lock` moves 18+/17−, not two lines, and the task was correctly stopped
on it. The gate exits **0** with **767 tests**, the
same count as `774ae74`. So the compile break is proven not to reach us, rather
than argued from a grep.

**And unlike 0.73, there is no open pixel question to investigate.** I diffed
the published sources: `snora-design` has **no source difference at all**
between the two versions (Cargo metadata and README only); `snora/src/design/
render.rs` is **identical**, only its tests differ; the facade's `design.rs`
changes are `control`'s new argument and the `text_input` re-export. Every
widget diff sits in `button.rs`, `chip.rs`, `form.rs`, `progress.rs` and
`toast.rs`. **The frames should therefore be unchanged, and your capture pass
is there to confirm that — not to find out.**

## Do

1. **Bump and lock.** `snora = "0.74"` in the workspace `Cargo.toml`, `cargo
   update -p snora`, nothing else. If anything beyond `snora-style` and
   `snora-widgets` moves in `Cargo.lock`, **stop and tell me** — that would
   contradict what I measured and is a finding, not something to absorb.
2. **The canonical gate**, as the 0.73 bump ran it: `cargo audit`, `cargo deny
   check licenses sources`, clippy `-D warnings --all-targets`, the oracles and
   the rig self-test. `sound` and `system` stay off; **say so from the audit
   output rather than from this sentence.** (**This item was wrong as written —
   corrected 2026-12-23.** It claimed the two features being off keeps MK-054's
   three unmaintained advisories out of the tree. They are in it, and they come
   from iced, not snora. You were right to decline to assert it.)
3. **One capture pass, the same worst case the 0.73 bump chose:**
   `scripts/ux/run-configuration.sh --theme light`, because `light` carries a
   non-zero shadow alpha where the two high-contrast presets carry `0.0`.
   Compare all six frames by MD5 against the standing baselines —
   `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`.
   **If any one of them moves, do not adjust anything**: report which frame,
   and what the pixels differ by. A moved frame would mean the source diff I
   read is not the whole story, and that is worth more than a green capture.
4. **Push, and confirm CI green on all six legs.** The 1.91 leg is the MSRV
   check; snora declares `rust-version.workspace` and ours is 1.91, so that leg
   is the one that can actually fail here.

## Do not

- **Do not adopt `snora::text_input`**, or any other snora widget, in this task
  or in any task before M6. It is a real candidate — it would retire
  `theme::text_input_style`, which exists only because D-15 found iced's
  default running unexamined — but Settings' fields carry recorded frames and
  M6's sittings are the critical path. It is C7's to weigh, after.
- **Do not take `targets`, `TextScale`, `elevation` or the new presets.** Same
  reason the 0.73 bump did not: each is a design question, and MK-062 is where
  design questions about snora go.
- Do not touch `scripts/ux/`'s geometry, `MIN_SIZE`, or anything in
  `top_bar.rs`. If you find yourself wanting to, that is the finding in item 3.

## Evidence I will check

- The `Cargo.lock` delta, as two lines and no more.
- The audit output, for the advisory count and for `sound`/`system` staying off.
- **Six MD5s against the six baselines**, from a run whose load the machine
  guard recorded — task 072's rig refuses a busy machine and that refusal is
  part of what makes a byte-identical claim mean anything.
- **CI green on all six legs.**

## One thing to carry forward, not to do

The 44 px widening cannot reach us because we instantiate no snora widget. But
the top bar's floor was set at 1040 px with **10.7 px** of headroom on the same
day this letter arrived, and 44 px would consume that four times over. **The
window floor and the widget library are one decision, not two.** If a later
cycle moves our controls to snora's, D-35 re-opens and the floor is re-measured
**before** the move, not after. That sentence belongs in your commit message's
reasoning or in the MK-058 paragraph, not in code.
