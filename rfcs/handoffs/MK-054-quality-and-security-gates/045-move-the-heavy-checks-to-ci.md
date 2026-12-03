# Dev-team task 045 — move the heavy checks to CI, and respect the budget locally

**Issued:** 2026-12-03
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-03
**Design:** [MK-054](../../done/MK-054-quality-and-security-gates.md),
amendment of 2026-12-03
**Why:** the project owner reported that local runs were holding this machine
at ~100% load and near its thermal ceiling. That is a hardware risk, and the
remedy is not to check less — it is to check the same things somewhere else.

---

## Evidence plan

| Question | Level | Evidence |
|---|---|---|
| Does CI prove everything the local gate used to? | CI | one run of the new workflow, green, with its step list quoted |
| Did the local gate get cheaper? | measurement | wall and CPU time before and after, on the same warm tree |
| Does the capture rig stay inside the budget? | measurement | peak load during one rig run, stated |

## 1. What has already changed, so you do not redo it

The architect has already, on 2026-12-03:

- capped the gate's parallelism — `CARGO_BUILD_JOBS` defaults to **8** of 32
  threads inside `scripts/check-release-gates.sh`;
- **removed the two MSRV legs** (`cargo +1.91 test`, `cargo +1.91 build`),
  because `ci.yml` already runs them under 1.91 on three platforms. The
  `+1.91` probes stay;
- updated the gate's self-test so the contract is still pinned.

A warm gate now measures **10.3 s wall, 7.5 s user**. The cost that remains is
a cold or invalidated build, and the capture rig.

## 2. What this task adds

**A CI workflow that runs the exhaustive gate**, so the local one never has to
grow back. `.github/workflows/gate.yml` (or a job in `ci.yml` — your call, say
which and why):

- on `ubuntu-latest`, stable;
- install `cargo-audit` and `cargo-deny` — prefer `taiki-e/install-action` or
  `cargo-binstall` over `cargo install`, which compiles them from source and
  would spend on a runner exactly what we are trying not to spend here;
- run **`bash scripts/check-release-gates.sh`** itself, not a copy of its
  command list. The script is the contract; duplicating it in YAML is how the
  two drift apart (`ROADMAP.md`'s gate-cadence section says this already);
- cache the cargo registry and target directory as `ci.yml` does.

**This closes C6 item 5** — *"the Clippy, `fmt` and gate legs CI does not run
today"* — which the 2026-11-13 toolchain regression made concrete: stable
1.100 red-lined the gate on untouched code while every CI leg stayed green,
because CI runs build and test only.

## 3. The rig, inside the same budget

`scripts/ux/` builds the application and runs a nested compositor, and it is
the other sustained load on this machine.

1. **Cap its builds the same way**: the rig's own build step takes
   `CARGO_BUILD_JOBS` with the same default, so a capture run cannot
   out-consume the gate.
2. **Measure one run and state the peak** — load average and, if `sensors` is
   available, the temperature at the end. One number each, in the review
   request; this is the baseline the budget gets judged against.
3. **Do not run a capture set to prove this task works.** The rig's own
   self-test (`rig-selftest.sh`, no display) plus one existing recorded run is
   enough; the repeat ledger applies.

## 4. Non-change scope

- **Do not weaken a check to make it cheaper.** Nothing is dropped, skipped or
  softened; work moves from one machine to another.
- **No `crates/` change.** No application behaviour, no pixels.
- Do not re-add the MSRV legs locally.

## 5. Acceptance criteria

1. CI runs `scripts/check-release-gates.sh` on a runner, green, with
   `cargo-audit` and `cargo-deny` installed without compiling them from
   source.
2. The workflow calls the script rather than restating its steps.
3. The rig honours `CARGO_BUILD_JOBS`, and one run's peak load is stated.
4. Local gate timing quoted before and after, warm tree.
5. The gate's self-test still passes; no check was removed to achieve any of
   this.

## 6. Known risks

- **A runner may lack a prebuilt `cargo-deny`** for its platform. If so, say
  so and pin the version rather than falling back to `cargo install` silently.
- **CI minutes are not free either.** If the full gate on every push is too
  much, propose a trigger (push to this branch, or a schedule plus
  pre-release) with the reasoning — do not quietly narrow what it runs.

## 7. Required review-request content

The evidence plan; what the workflow runs and how the tools are installed; the
local timing before and after; the rig's measured peak; gate status; review
focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*, amended 2026-11-08) you may push work you authored once it is
reviewed and approved. Check `git log origin/mockup-v0-01..HEAD` first and say
what a push would carry. Commit messages: digest plus optional body within 400
characters.
