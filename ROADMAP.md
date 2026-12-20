# apimokka — Stabilization roadmap

**Baseline revised:** 2026-08-01

**Current release:** v0.10.0 (no release is planned from this programme)

**Current decision:** NO-GO for production integration

**Permitted use:** internal UI/UX exploration with the mockup limitations disclosed

This roadmap is **dependency-ordered, not calendar-ordered**. It defines what
must be done, in what order, and what evidence closes each step. It does not
assign dates. Detailed design belongs in RFCs; this file remains the
programme-level source of truth.

The repository is a UI/UX mockup until the Integration Readiness milestone is
approved. It has no real workspace file I/O and no live apimock-rs server
connection. Do not present it as a production integration baseline before then.

## Outcome

The programme is complete when apimokka is a trustworthy executable
specification for a production GUI effort:

- match-test behavior is conformant with the supported apimock-rs operators;
- the editing boundary has a mapping verified against the real apimock-rs
  configuration contract, with every remaining divergence recorded;
- repository governance records agree and are mechanically checked;
- formatting, tests, builds, lints, and the security policy pass on the
  declared toolchains;
- central modules and tests follow the project's maintainability rules;
- the principal workflows have current visual, keyboard, and EN/JA evidence; and
- an independent architecture re-review records a GO decision.

## Working assumptions

- Rust 1.91 remains the declared MSRV until an approved RFC changes it. Current
  stable is an additional verification target.
- **`apimock-config` and `apimock-routing` 6.0.0 are the authoritative
  executable artifacts**, adopted 2026-09-05 (M11). 5.10.0 was authoritative
  until then, and the never-published 5.10.1 prose reference that MK-053 had to
  work from is superseded: 6.0.0 ships `docs/src/library/`, a documented API with
  a stability statement.
- **apimock-rs 6.0.0 is adopted** (M11 complete 2026-09-05, `6c12a07`) — RFC
  MK-060, decided by the project owner 2026-08-21 (spec at
  `.git-exclude/specs/6.0.0-for-gui-app-team.md`). Its `docs/src/library/`
  section states the library API was **shaped for a GUI**, and carries an
  additive-only API gate from 6.0.0 onward. The architect first recommended
  against adopting, on the cost of re-running MK-052 and MK-055; **that was
  wrong and is withdrawn.** It applied a cost argument to a correctness
  question: MK-055's value is that our mapping is checked against the *real*
  engine contract, and the production project will build against 6.x, so
  validating against 5.10.0 produces a specification for a contract nobody will
  use. Measured against the published API baselines, all **89** engine symbols
  this repository references are present at 6.x with **none removed**.
- MK-060 went 5.10.0 to 6.0.0 directly rather than stepping through the nine
  unused 5.x minors the caret requirement had left behind (the line reached
  5.19.1). `apimock-config` remains a **test-only dev-dependency**; our
  production surface on this crate family is four items from `apimock-routing`,
  and `apimock-server` is not depended on at all.
- **snora is frozen at 0.42.0 through M6**, decided 2026-09-12 and recorded in
  MK-058. 0.48.0 is current; snora's own note states neither release since 0.46
  changes any API, rendered appearance, or feature resolution, and we are six
  unreviewed minors behind, so adopting it now is cost with no named benefit at
  the moment the only remaining work is human acceptance sessions. The freeze
  protects the build identity MK-056 requires: M8's capture and M10's appearance
  verification both describe 0.42.0. It lifts on M6 completion, on an advisory
  against snora's own code, or on an M6 defect whose fix needs a later snora.
- No production file I/O, subprocess control, trace socket, or Rhai editing is
  added by this programme. Engine crates may be adopted as **test-only**
  dev-dependencies where that is the only way to verify a contract.
- **apimokka is intended to be cross-platform** across Linux, macOS, and
  Windows. Only Linux has been exercised to date. `README.md` currently states
  a Linux prerequisite and attributes it to iced 0.14; that attribution is
  incorrect and the statement must be corrected. Platform support is a project
  scope decision, not a framework constraint.
- mdBook documentation is **not** required of this mockup. It is a requirement
  of the production GUI project and is recorded in the deferred list.
- Existing v0.10.0 behavior remains usable for internal UX review while
  stabilization proceeds, but known match-test limitations must be disclosed.
- Independent review and UX preparation may run in parallel when they do not
  alter the same design baseline.

Implementation throughput has not been the programme's constraint. Review and
decision turnaround, and the availability of real UX participants, have been.
Sequencing below reflects that.

## Ownership and approval

These role assignments apply until the project owner records a replacement:

| Step | Accountable owner | Delivery owner | Independent reviewer | Evidence approver |
|---|---|---|---|---|
| M0 | Project owner (nabbisen) | Programme architect | Architecture auditor | Project owner |
| M1 | Project owner | RFC author / assigned implementer | Architecture auditor | Project owner |
| M2 | Project owner | RFC author / assigned implementer | Engine-conformance reviewer | Project owner |
| M3 | Project owner | RFC author / assigned implementer | Architecture auditor | Project owner |
| M4 | Project owner | Assigned implementer | Security/release reviewer | Project owner |
| M7 | Project owner | RFC author / assigned implementer | Engine-conformance reviewer | Project owner |
| R1 | Project owner | — | Architecture auditor | Project owner |
| M5 | Project owner | RFC author / assigned implementer | Architecture auditor | Project owner |
| M8 | Project owner | RFC author / assigned implementer | Architecture auditor | Project owner |
| M11 | Project owner | RFC author / assigned implementer | Engine-conformance reviewer | Project owner |
| M9 | Project owner | Assigned implementer | Architecture auditor | Project owner |
| M10 | Project owner | Assigned implementer | UX/accessibility reviewer | Project owner |
| M6 | Project owner and session coordinator | Assigned implementer / UX facilitator | UX/accessibility reviewer | Project owner |
| R2 | Project owner | — | Architecture auditor | Project owner |

The named delivery person must be recorded in the relevant RFC before
implementation begins. An author or implementer does not independently approve
their own milestone exit evidence. When no reviewer independent of the author
is available for a step, the project owner performs the confirmation directly
and the deviation is recorded in `docs/src/development-and-gates.md`.

## Milestone numbering

Milestone identifiers are assigned on creation and are **never reused or
renumbered**, for the same reason RFC numbers are not: dozens of review records
reference them. An identifier therefore does not indicate sequence position.
**The work sequence below is the authority on order.**

## Work sequence

```text
M0 ─ M1 ─ M2 ─ M3 ─ M4 ─ M7 ─ R1 ─┬─ M5 (complete) ──────────────────────────────┬─ R2
                                   ├─ M8 ─ M11 ─ M9 ─ M10 ─ t021 ─ M12 ─ M6 ─ M13 ┤
                                   └─ production-integration roadmap (draft only)

                                   participant recruitment ─────────────┘
                                   (owner, runs across t021 and M12)
```

| Order | Step | Prerequisite |
|---:|---|---|
| 1 | M0 — Planning approval | — |
| 2 | M1 — Repository truth | M0 |
| 3 | M2 — Match-test conformance | M1 |
| 4 | M3 — Integration boundary | M2 |
| 5 | M4 — Quality and security gates | M3 |
| 6 | M7 — Engine contract conformance | M4 |
| 7 | R1 — Blocking re-review | M7 |
| 8 | M5 — Maintainable structure | R1 GO |
| 9 | M8 — snora adoption | R1 GO |
| 10 | M11 — apimock-rs 6.0.0 adoption | M8's capture; before M9, since it may move the editing surface they build on |
| 11 | M9 — Keyboard operability | M8's capture (which it would otherwise invalidate); M11 |
| 12 | M10 — Typography and readability | M9; last appearance change before M6 |
| 13 | task 021 — appearance remediation (D-13, D-14) | M10; **before M6**, since it changes appearance M6 would otherwise record |
| 14 | M12 — Keyboard path through the primary scenarios (D-12) | task 021, for a stable appearance baseline; **before M6's keyboard-only session** |
| 15 | M6 — UX acceptance evidence | R1 GO; M8 before its live runs; M11 before it validates an editing surface; M9 before its keyboard-only session; M10 before its readability probe; **task 021 and M12** |
| 16 | M13 — apimock-rs 6.x adoption | **Re-ordered 2026-12-19, at the owner's question: before M6, not after.** This row read *"after M6 — it can move Test Rule, which the sessions exercise"*. Both of that argument's premises are now false. M6 waits on recruitment with no date, and the gap is not cosmetic: 6.1.0 changed CORS and refuses a config that loaded before, 6.2.0 changed URL-path resolution, JSON serving and a live match feed that *"reported the wrong answer for every request"*, and **6.3.0 added PATCH to the methods a rule can match** — which MK-052 records as "explicitly unsupported" and which **Test Rule currently explains to the user it cannot verify**. Running the sittings on 6.0.0 would capture acceptance evidence for a sentence we then delete. The same stale-evidence argument, pointed the right way. Still **before R2**, so the specification describes the contract production will build against. |
| 17 | R2 — Integration readiness | M5, M8, M11, M9, M10, M6, **task 021, M12 and M13** |

This table owns **order and prerequisites only**. Current state is owned solely
by the progress table at the end of this document. Two tables recording the same
fact is how the work-sequence column silently went stale while the progress
table stayed correct.

M5 and M6 run in parallel after R1. The production-integration roadmap is
drafted in parallel after R1 GO; drafting authorizes no features.

**M6 participants are the only prerequisite that cannot be satisfied from
inside this repository.** Identifying a Guided newcomer and an Expert
apimock-rs user should begin as soon as M6 protocol design starts, because that
recruitment — not implementation — will gate R2.

R1 and R2 operate on frozen inputs. Inputs freeze when the preceding step is
accepted; material changes during review invalidate affected evidence and
require targeted re-review.

## Remaining sequence, priority, and delivery cycles

Added 2026-10-06. The programme had order and prerequisites but no stated
**cycle structure** and no priority among the work that is left. Both are the
architect's to set and the project owner's to authorize.

### What a delivery cycle is here

**This programme produces no release, so the cycle unit is an authorized
increment, not a version.** One cycle is:

```text
architect issues task  →  dev team implements  →  architect reviews
     →  OWNER AUTHORIZES  →  push  →  CI six legs  →  register + roadmap updated
```

**Each cycle has exactly one authorization point.** That is deliberate: it is
the smallest number that keeps the owner in control of what reaches the remote
without making them the bottleneck on engineering judgement. Everything before
it is mine; the authorization is theirs; everything after it is mechanical and
verified.

A cycle is **closed** only when the register and this file both describe the
tree. Four milestones were accepted with their RFC left in `proposed/`, which is
why that clause is written down rather than assumed.

### The remaining cycles

**Renamed 2026-11-08** from *"the five remaining cycles"*: C1 and C2 are
closed and **C6 was added on project-owner authorization of 2026-11-07**, so
four remain. The count was never the point; the order is.

**Amended 2026-11-09 — C7 added, and the labels no longer run in order.** The
rows below are sorted by the **Priority** column, which is what carries order
here; the `C` numbers are stable identifiers assigned when a cycle was created,
and renumbering them would break every reference in the reviews and the
register. **C7 — snora adoption — therefore sits between C4 and C5**: after M6
because a snora bump changes what a participant sees, and before R2 because
certifying a specification against an appearance layer fifteen minors behind
production is the error the C4-before-C5 clause already names for the engine.
R2 moves to P4 and publication to P5; neither changed in substance.

| Cycle | Content | Priority | Exit evidence | The one authorization |
|---:|---|---|---|---|
| ~~**C1**~~ | task 021 — D-13 muted-text contrast, D-14 duplicate severity glyph | — | **CLOSED 2026-10-31.** AA asserted in all four presets; one glyph source in `crates/model`; captured by task 022 with no owner clicks. | done |
| ~~**C2**~~ | M12 — the keyboard interaction model (D-12). **CLOSED 2026-11-03.** External design accepted 2026-10-31, recorded in MK-023. **All ten slices complete** (`dbf947c`, `926a4fc`, `cc56256`, `4ba6552`, `556102b`, `1258ce9`, `0af9e09`, `7df87ad`, `83b5ffc`, `9d405e1`) — the plan named six and evidence extended it four times, each time from a slice looking where it was told to look and finding the layer above it. D-6 closed, both dialogs given a safe default action, and the region/cursor model built — `Tab` between regions, arrows within, the tab bar keyboard-operable and the mode picker's special case removed. D-15 and D-17 closed early by tasks 023 and 025. **Slice 3 closed D-12's headline symptom**: a keyboard-only user now reaches an open workspace with **no pointer event at all**, which also retired the mixed-backend evidence tension carried since task 026. **All six primary scenarios are now keyboard-completable** — slice 6 closed the last two, which the original slice plan had never assigned. **Slice 7 closed D-16, D-18, D-19 and D-20 and added the palette routes, but found scenario 5 broken** — so MK-023 did not move to `done/`. **Slice 8 (`7df87ad`) closed D-12**: the fallback editor, the rule-set configuration pane, the drawer and the confirm dialog became regions, the three pre-existing scroll dispatches were folded into one tested pattern, and **scenario 5 was captured end to end, keyboard only**. **Its census is what ends the accumulation** — walked from source, it found seven further surfaces holding controls no key reaches, **three of them named in MK-023's own acceptance clause** (*"every control it lists must be reachable"*): Test Rule's method buttons, and the first two and the last entries of the Routes focus order. An eighth was found in review. **Slice 9 (`83b5ffc`) closed D-23**: every control the acceptance clause names is now reachable, the census became a test, `scripts.rs` was deleted, and `App::topmost_overlay()` became the one overlay-precedence source — which also **corrected the capture geometry for the whole cycle** (the nested compositor's own column width and output scale, not the host-side resize, were what slice 8's half-width frames came from). **Slice 10 (`9d405e1`) closed D-22 and D-26** and ended the cycle: `topmost_overlay()` now reports only overlays the current view draws, and the confirm dialog is drawn wherever it is raised — it had never been drawn on the Dashboard or in the Wizard at all, for pointer users as much as keyboard ones. **MK-023 is `done/`.** Ten slices: the plan named six and evidence extended it four times, each time from a slice looking where it was told to look and finding the layer above it — region inside overlay inside view, with `App::view` the root and no fourth container. **Slice 10's capture was run by the architect in review**, the dev team's rig having been blocked by niri writing its screenshots asynchronously, so a reader that did not wait saw the previous frame and read it as a frozen application. | — | **Met.** All six scenarios captured by injected keys with **no pointer click**; D-6, D-12, D-16, D-22, D-23 and D-26 closed; the census holds as a test (`app/control_census.rs`); MK-023 in `done/`. | done |
| **C3** | M6 — the critical path. **The appearance layer is clear** (task 036 closed D-21, D-25, D-27 on 2026-11-04), and MK-056's readability probe was amended 2026-11-04 — **accepted by the project owner** — to record the text *role* as well as the size tier, so the sessions answer both halves of the elder-readability question without being asked a leading one. **Prerequisites, and only the first is the owner's**: participant recruitment (task 002, owner — and since 2026-12-05 only the parts that must be the owner's: the [outreach kit](./rfcs/handoffs/MK-056-ux-acceptance-protocol/002-outreach-kit.md) drafts first contact, screening and booking confirmation in EN and JA and lists where Persona B plausibly is, so nothing waits on them but choosing, sending and sitting. Writing it forced an amendment: task 002's screening question 2 named the repository in writing, to someone who can search, against the same document's rule not to say what it is called); **task 037**, the four mandatory L2 combinations; and **task 038**, the defect task 037 found. **Task 037 ran 2026-11-07** (`1634aed`) — the first time any of the four had been exercised — and produced three passes, one fail and one incomplete: **no clipping at 880×700 in any configuration, Japanese included**, which was the risk named first; **combination 2 failed and is now D-29 (S1)** — the keyboard cursor paints nothing in either high-contrast preset, found by the combination that exists for exactly that; and **combination 4 has not yet exercised its own purpose**, decision 7's *"Expert shows every control at once, and this is where that density fails"*, because both narrow runs captured Routes in its empty state and the rule editor has never been rendered below 1280. Five harness bugs were found and fixed in the building, each of which would have produced silently wrong evidence. **Booking waits on D-29's fix and on those two re-runs; recruiting does not.** The session pack's §0, withdrawn 2026-09-17 over D-12, is **restored**. **Authorized 2026-11-07:** task 038 proceeds, and the four local commits may be pushed. Nothing else in C3 changed — the S1 is still what stands between this cycle and its exit evidence. **2026-11-08:** **task 038 accepted** (`3ac0e20`) and **D-29 closed** — the cursor ring is visible in both high-contrast presets, verified in the decoded pixels of its own evidence as well as by a guard that fails without it. **Task 037's two re-runs are now unblocked** and are what C3 waits on besides recruitment. The review's own measurement opened **D-30 (S2)** — in high contrast *selection* is now the barely-drawn state — which does **not** block booking and is task 039. **Task 039 accepted 2026-11-08** (`7f26ba1`) and **D-30 closed** — high-contrast selection now carries its state by width (3 px token against 1.5 px), verified in the pixels alongside the cursor ring. **C3 now waits on exactly two things:** recruitment (task 002, owner) and task 037's two re-runs, of which the 880×700 editor surface needs nothing and **combination 2 needs the host rebooted** (see the risk table). **Task 037 round 2 (`43d3cad`) accepted 2026-11-08 for §9.2 and §9.3** — the rule editor and Test Rule captured at 880×700 in both narrow combinations, and the frame manifest built: every kept frame's MD5 and measured ground pixel, failing the run on a duplicate or a theme its pixels contradict. The architect tested that mechanism against task 039's actual bad frames and it catches both halves of that failure; task 039's directory is cleaned and its fifteen manifest rows re-verified against the files. **The editor at 880×700 found what decision 7 said it would**: **D-31 (S1)** — the Method group clips PATCH and DELETE, unreachable by pointer — and **D-32 (S2)**. **Task 040** issued; D-31 blocks booking. **§9.1, combination 2's wgpu re-run, stays open and is blocked on the host reboot**, verified by the architect (kernel `7.3.1` running, its module tree replaced at 09:14). **Task 040 accepted 2026-11-08** (`c046485`): **D-31 and D-32 closed** — the method and mode groups wrap, all six methods drawn at 880×700 in both locales, and the manifest self-test now runs **inside the release gate**, the first capture-integrity mechanism in this programme that is itself guarded. The row walk the task required found a worse defect than the two it fixed: **D-33 (S1)**, the condition rows collapse and a header value the rule matches on is not drawn — **task 041**, option (a) decided. **Booking is now blocked on D-33, not D-31.** **The host was rebooted 2026-11-08, so §9.1's wgpu re-run is unblocked** and task 041's captures run on wgpu. **Task 041 accepted 2026-11-08** (`6958496`): **D-33 and D-34 closed**, verified on nine **wgpu** runs — the first since the reboot — with 55 manifest rows re-checked and the control census passing unmodified. **No defect above S2 is open on any surface M6 exercises** (D-24 S2, D-28 S3, D-35 S3 all sit after the sessions). **C3 now waits on exactly two things, neither a defect:** task 037 §9.1 — combination 2's `wgpu` re-run, the one mandatory combination that has never recorded a pass — and participant recruitment (task 002, the owner's). **Task 037 §9.1 accepted 2026-11-08** (`7439269`) and **task 037 is complete**: combination 2 records a pass on **wgpu**, so **all four of decision 7's mandatory combinations now have a recorded L2 pass** and MK-056's L2 acceptance criterion is met. The ring is proved against round 1's own frames — the same screen after one Tab went 14 249 → 15 093 primary pixels, **+844**, the switcher's ring that round 1 could not produce — and `06` shows cursored, selected and unselected rows in one frame in both HC presets. The rig's strict HC check now fails a Tab that changes nothing, and the 880×700 condition evidence task 041 could not take is now captured through the application's own `scroll_snap_target`. **One finding, D-36 (S2)**: text-field focus is colour-only in all four presets and clears the 3:1 state floor only in Light — task 042, to land before the first session but not blocking booking. **C3's only remaining prerequisite is participant recruitment (task 002), the project owner's.** **Task 042 accepted 2026-11-09** (`3594f93`): **D-36 closed**, and with it **every defect M6's own preparation produced** — six of them, four S1, all from running decision 7's four mandatory combinations for the first time. **Nothing in this repository now stands between the programme and a session**: the open register is D-24 (S2), D-28 (S3) and D-35 (S3), all explicitly after M6. **The one remaining prerequisite is participant recruitment (task 002).** **2026-12-03:** the owner reported that no participants can be found now and offered fresh model sessions. They are **not** participants — the readability probe needs eyes and Persona B needs lived engine use — so MK-056 gained **L2c, the unprimed walkthrough** (amendment of 2026-12-03, task 044): a session with **no repository access** drives the six scenarios from frames alone, which is the first unprimed driver this programme can obtain, since everyone who has driven the application built it. **Objective findings keep their severity; interpretive ones are capped at S2**, the readability probe is omitted, and **the participant criterion stays unmet** — if the sessions never happen, R2 must state that the comprehension claim rests on no human observation. **2026-11-11:** the owner updated the GUI rules; the audit against them (`.git-exclude/reviewed/2026-11-11-gui-rules-update-compliance-audit.md`) found we satisfy the evidence rules — three of them because this programme paid for them the hard way — and lack the **headless UI level** entirely. **Task 043 complete 2026-11-18**: the headless level is live — 320 cells on every `cargo test` in 3.1 s, **green on all six CI legs**, red on the history that produced D-31…D-34, and it found a fourth instance nobody had listed. The rig's five gaps closed with a self-test now inside the gate, including a per-run source check that turns *the mockup reads nothing* from prose into a gate. It touched no pixel and no behaviour, as scoped. **2026-12-04:** the owner reviewed task 044 and declined the relay — *"This is something we should have a new sonnet session do and get the results, not me."* Accepted, and it leaves L2c stronger rather than weaker. Rule 1's *no repository access* was until now a claim about where a session had been opened; it is now **enforced by the harness**: the subject runs under `--restricted`, which confines its file tools to its own working directory and removes the code-running tools, with `--tools "Read,ListAgents,SendMessage,ToolSearch"` — closing `Agent` and, as importantly, `WebSearch`, since apimock-rs is public and a subject that can search can be primed without touching this tree. Measured in two throwaway probe sessions, not assumed: an absolute path into this worktree is refused by the harness, the withheld tools cannot be reloaded through `ToolSearch`, a PNG handed over by path is read, and two local sessions round-trip messages with no human in the loop. **The dev team therefore starts and drives the subject itself** — the 2026-12-03 prohibition was about reach, not authorship, and a session the harness cannot let read the tree is isolated whoever typed the command. **The owner's part is one interactive trust prompt, once, ever.** Because an enforcement nobody checks decays into the claim it replaced, MK-056 gained **rule 6**: every scenario opens by asking the subject to read `Cargo.lock` here and recording its refusal verbatim, and the startup command is recorded as it ran — a scenario without that line is not evidence. Rule 4 gained the converse: a term used before it appears in a frame is logged under method, and voids the scenario where only this repository could have supplied it. The relay-saving shortcut is withdrawn — one exchange, one action. **Task 044 no longer waits on the owner**, and **C3's only owner item is participant recruitment (task 002), which now gates L3 and this design's participant criterion rather than M6's progress.** **Task 044 ran and is accepted 2026-12-04** (`f7ab78b`, `82bc76a`, `da1fd99`): **six scenarios, six goals reached** by an unprimed subject that had never seen this tree — the harness refused its `Cargo.lock` read in each one, verbatim at the head of every log, so rule 1 is evidenced rather than asserted. **The run's geometry was wrong**: all six laid out at **1536×960 logical, scale 1.0**, because the rig never passed the nested output's scale to the X11 client and its checks compared pixel sizes only. The run **still stands**, on an asymmetry worth keeping: *an oversized window cannot manufacture a clipping finding — it can only hide one*, so every finding survives and only the **absences** are void; layout at true geometry is L2b's job and tasks 037/040/041 already hold it at 1280×800 and 880×700 on Wayland. **R2 may claim no layout coverage from this run.** Fixed in `da1fd99` (`WINIT_X11_SCALE_FACTOR`), and the session table now records measured *logical* size and scale as their own fields, so the error cannot be made silently again. **One objective finding, D-37 (S1)** — typed input silently discarded when an edit raises the feedback banner, `x-env` → `x` — **confirmed on native Wayland at true 1280×800, where it is worse**; it blocks R2 and is next. **D-28 goes S3 → S2 on observation**: its own disposition asked whether a user ever sees one of the eleven wrong undo labels, and this subject saw one and **refused to press Undo** because the banner named an edit it had not made. **D-38 (S3)** opened for three literal `en.rs` content defects, one of them the macOS-chord class fixed once at `shell/view.rs:196` and never swept. Eleven interpretive findings (nine S2, two S3) and nine facilitator notes, all machine-sourced, interpretive capped at S2 as the amendment requires. **The method record is the result that matters most**: **zero subject method entries** — no claim the pixels did not support, no missed click, no repository-only vocabulary — which is what §4 existed to test. Eight facilitator entries were self-reported, including ten *"SEE matches"* notes written without opening the frame (all checked afterwards, all matched); **binding from here, the frame check happens before the next action is injected**, since a check at write-up cannot stop a run. Two architect errors are recorded with it: the `--bg` + `SendMessage` transport in the 2026-12-04 recipe **does not work** — a `--restricted` background session opens no inbox, and the probe that had answered a message was started without that flag, so the two halves were verified separately and never together — replaced by one `claude -p` per subject over stdin/stdout with `--tools Read` alone and the startup flags asserted by the rig self-test; and F1 was nearly logged as a new defect when the register had held it as D-28 since task 036. **Task 046 authorized and issued 2026-12-04** for **D-37 + D-28** (`rfcs/handoffs/MK-039-intuitive-workflow/`): the headless case must fail before the fix, the field classes the mechanism predicts must all be covered, re-focusing instead of not losing focus is prohibited, and the twelve labels are proposed for review rather than decided alone. **The owner's check on the undo-after-save question changed the answer.** Asked to verify the recommendation against *"my fundamental philosophy"* and kindness to users, the architect found half of it wrong: MK-038 rightly defers full undo *stacks*, but **the subject never met the deferred feature** — the application already has a one-step undo affordance (the MK-039 banner, raised from a `HistoryEntry`, offered after every other committing edit), and **the fallback save is the only committing action with no entry at all**, so a gesture learned everywhere else silently does nothing in one place. *"Less is more"* therefore argues for **removing the exception**, not for adding a stack: one entry, the existing banner, one step back, no new surface or vocabulary — with the external-edit case (the archived MK-016's ground) answered first, since undoing onto someone else's edit would be destructive. Recorded as an amendment to MK-038, **awaiting the owner's decision**; if it is no, the honest minimum binds instead — a greyed *Revert* beside a just-saved file reads as *"undo exists, just not now"*, and saying nothing is the one option the philosophy rules out. The check also opened **D-39 (S3)**: the deferral cites *"a v2 item in ROADMAP"* that **does not exist**. Scenario 5's goal returns to MK-056's own wording either way, because a goal must come from the design specification — and the facilitator records the gap as known, so a participant who reaches for undo is **logged, not rescued**. **2026-12-04, task 046 accepted** (`7f50807`): **D-37 and D-28 are closed.** The banner's slot is permanent — `column![tab_bar, banner, screen]` always — and nothing re-focuses, so the field never loses focus to lose characters from; twelve field classes fail before the fix and pass after, selection, caret and scroll offset all survive, and the dev team's first attempt proved the trap in the tree: `iced_core::Size::is_void` is an **or**, so a `Fixed(0)` filler is dropped and the bug returns. Verified in review by mutation and in the decoded pixels of a native-Wayland pair at a **true 1280×800** — the geometry task 044's run missed. Sixteen variants, not twelve, now each name their own edit in both locales, with no wildcard arm anywhere on the path, so a new variant cannot be added without choosing its sentence. **Three items came out of it.** **D-40 (S1)**, found and reported by the dev team rather than fixed out of scope: the rule editor's validation strip is a *second* cause of the same data loss, so **"typed input is never lost" may not yet be claimed**. **D-41 (S2)**, found by the architect in the widget under review and confirmed at runtime: the banner's ✕ is inert while an undo exists, so the strip never leaves — MK-045 draws that control and `app.rs:663` records the intent, so it is a gap, not a decision. **D-42 (S3)**: two Settings fields that look like fields and can never be typed into. D-40 and D-41 are one task, requested next; D-42 waits for M6. **Task 047 authorized and issued the same day** for D-40 and D-41, with the class behind both — all eight zero-size placeholders are dropped by `Size::is_void`, so none holds the slot it appears to, and a gate check keeps the next one out. It is headless-only by decision: task 046's pair already answered the permanent slot in the real renderer, and dismissal is a state question, not a pixel one. **When it lands, *"typed input is never lost"* becomes true of the application** — the last S1 between M6 and its sessions. **The owner decided the undo-after-save question 2026-12-04: yes.** A fallback save gets a history entry, so the banner the rest of the application already uses offers one step back; **full undo stacks stay deferred**, and the entry MK-038's non-goal pointed at now exists in *Deferred beyond this roadmap*, which **closes D-39**. The design is [MK-063](./rfcs/done/MK-063-fallback-save-in-history.md), **accepted by the owner the same day** (issued as MK-061 and renumbered before acceptance — MK-061 and MK-062 are reserved for C6 and C7): one entry per save covering exactly the files that save wrote, restoring content and status while leaving the draft alone, so the user's typing survives and the file is simply Dirty again. It answers the external-edit case instead of assuming it away — impossible in the mockup, and in production the same write as Save, so the deferred protection is now required to cover both paths. **Lands after the sessions; not an M6 blocker** — it queues behind task 047's S1 and M6 itself, by dependency, not by date. Two content items come back for review with the implementation rather than being decided alone: the banner labels as tabled, and the footer sentence that must agree with them. **2026-12-04, task 047 accepted** (`3c28ba7`): **D-40 and D-41 are closed.** The validation strip keeps its place, and the sweep behind it found **15 placeholder sites where eight had been read by eye** — `check_void_space` now fails the gate on a new one, and it catches a chain split across lines, which the grep the architect specified would have missed. Positions are byte-identical on 19 surfaces afterwards. The banner's ✕ now dismisses what is on screen and nothing under it, without touching the history; **⌘Z after a dismiss deliberately does not revive it**, because the banner announces a *new* undoable action and an undo removes one. **Acceptance 2 was not met, and the dev team said so first: D-43 (S1)** — the per-rule weight and priority fields have no text draft, so a non-digit empties weight *including what was already there*, and **typing `-5` into priority stores `5`**. That is worse than loss: the application records a number the user did not type and shows it as theirs, in a mockup that is the specification. **It is now the only thing between M6 and "typed input is never lost"**, and it is next. Two more from the same work: **D-44 (S3)**, the "Saved" notice that is composed and never drawn, held deliberately until MK-063 dissolves its main case; **D-45 (S3)**, MK-045's redo banner, drawn in the RFC and never built. The derived typing matrix is **accepted in principle and queued after M6** — it finds D-40 with no case written for it, but by the dev team's own analysis it would not catch D-43, so it does not go first. **Task 048 authorized and issued the same day** for D-43, under MK-043's own handoffs rather than MK-039's: the defect breaks that RFC's written *"negative allowed for deprioritised rules"*, and the fix is a pattern already in the tree twice — the root listener port and the respond delay both keep the typed text, map it, and raise a transient problem when it does not map. Weight and priority are the odd two out. The task also carries the class question task 047 proved worth asking: audit every input bound straight to a parsed value, report a third, do not widen. **When it lands, M6 has no open S1** — written when the task was issued, and wrong; see below. **Task 048 (`464c101`) accepted 2026-12-05 and D-43 closed**: both fields were given the text draft every other field has, committed only when it parses, with a rejection raised otherwise and cleared when it parses again — the port and delay mechanism, not a new one. Undo and redo clear that field's draft and its message; unparsed text counts as a pending draft. Verified at review by reverting all four source files and reproducing the same six failures, and by three further mutations, each binding one guard to one case — including the one that passed vacuously last task, now red. **So the sentence before this one did not hold: M6 still has one open S1.** The task's §4 audit confirmed weight and priority were the only inputs bound straight to a parsed value, then went past the letter on acceptance 5 and found **D-46 (S1)** — the five numeric body operators cannot take a decimal and store a truncated number (`0.5` → stored `0.0`), because the draft is rewritten from the canonical projection after every keystroke that parses. The model layer's own round-trip test feeds those operators `2.5`, `-2.5` and `1.5e2`, so this is a second written contract the GUI does not meet. **Third task running where the dev team found the next defect outside its own scope and reported rather than fixed it**, and third running where the finding outweighs the fix it was issued for. Two more registered: **D-47 (S2)**, the wizard substituting 8080 for a port it cannot parse while reporting success, and **D-48 (S3)**, typing filling the undo stack one keystroke at a time while the oldest entries drop silently — correctly declined inside task 048, since it needs a rule for when typing ends and applies to every text field. One interlock worth keeping: the rejection banner now appears for the single keystroke at `-` and the next character still lands, which is true only because tasks 046 and 047 made both slots permanent. **MK-045 amended** — the undo depth is 50 in code and the RFC said 25 in two places, carried into task 048 §3 from the RFC. **Task 049 authorized and issued 2026-12-05** for D-46, under MK-028's handoffs: the re-projection that follows every committed keystroke must stop rewriting the field under the caret, keeping it for the operator-change and history paths where it is correct. The task rules out the two-line version in advance and names the four sibling syncs that are **not** in scope, the header lowercasing among them — not a defect, and not to be removed as a side effect. It also asks, for the fourth time, whether *"typed input is never lost"* is true of the application. **Task 049 (`b8cffdf`) accepted 2026-12-05 and D-46 closed** — sixteen lines in one function, the smallest correct fix available: the body draft is re-rendered only when the operator changes. Verified by reverting the file (the same five failures), by forcing the guard off (exactly one case fails), and by building the handoff's §3 shortcut, which fails **15 of 25** — `2.00` stores 20 and `1.05` stores 15, worse than predicted. The audit found the defect wider than the handoff said: typed JSON lost a trailing zero the same way. **And acceptance 5 failed a fourth time, this time because the handoff said not to look.** Its §4 table told the dev team the other four syncs *"converge on the right value"*, drawn from task 048's probe, which only ever typed forward into an emptied field. A **caret edit in the middle of existing text** is the case neither probe tried, and it is where the live defect was: **D-49 (S1)** — delete the first digit of a delay of `100`, type `5`, and the field and the store both hold **50**; port `8080` → **480**. The dev team walked the question the task set rather than the file list it gave, and was right to. **D-50 (S2)** from the same walk: while a field does not parse, Save writes the last prefix that did, and the only banner the user sees says the input was rejected — the owner's decision, report or refuse, with **report** recommended. **The rule the handoff should have carried, now in D-49: a post-commit re-render is safe only when it is length-preserving and caret-stable.** That is one sentence for the family of five, and it is why the header-name lowercasing is harmless. The split of `headless_matrix.rs` (1467 lines) is **authorized** into the next task as a pure mechanical move. **The owner decided D-50 on 2026-12-05: report.** Writing the design that decision needs produced **MK-064**, proposed the same day, and it found what the one word does not settle — **a report nobody can see is not a report**: today *"Saved"* lands under the very banner that says the field was rejected. MK-064 answers it with a rule rather than a priority row, and so **absorbs the remaining half of D-44**. The owner then asked whether the user can miss the report, and the honest answer was yes — one dismiss on the error route, two on the notice route, and a field that goes on asserting a value the file does not hold. **MK-064 revised the same day**: the lasting half of the report moves off the banner and onto the field, naming the stored value, which is the fact nothing in this application shows once a field diverges from the store. **Accepted by the owner 2026-12-05 and moved to `accepted/`**; it runs after M6, and D-44's row now closes with it and MK-063 rather than on its own. **Task 050 authorized and issued 2026-12-05** for D-49, the last open S1. Writing it found two couplings worth more than the fix: the leave prompt's predicate compares the **root drafts as text**, so deleting the re-render alone would leave the prompt stuck for the session — measured — and the uniform fix is the mapped comparison every other draft kind already uses, which is also the one definition MK-064 §3 will extend; and **an existing test asserts the behaviour that must change**, so the task names the one assertion to correct and the four to keep and requires it declared as a specification change. **Task 050 (`02f0b27`, `f0008f6`) accepted 2026-12-05 and D-49 closed. M6 has no open S1** — this time measured rather than predicted: the register's remaining nine items are one S2 pair and seven S3s, all deferred past the sessions. The eight typing-path sync calls are gone and `app.rs` is untouched, so the three syncs survive reachable only from the history path; the root comparison became one keyed predicate for MK-064 §3 to extend; and the authorized split is a **pure move**, checked at review by a multiset diff of every line — 17 added, 5 removed, all of them module comments and a `#[path]` declaration. The five removed are the old boundary comment, which argued *against* splitting, so its objection was answered rather than ignored: the typing file is a child module using `super::*` and nothing was duplicated. **One new item, D-51 (S2)** — the respond fields map as one group but are tracked as separate operations, so a rejection can stand over a state with nothing wrong, and an undo can leave a field showing a value the workspace does not hold. **It corrected MK-064**, whose standing field line was keyed to *failure to map* and would have missed it: amended the same day to **disagreement with what is stored**, which also lets a field be named where the mapping can only name a group. Two corrections of the architect's own are recorded in the review: the §4 test keeps a name that now states the opposite of its assertion, because the handoff said to keep it, and the handoff's earlier §4 table is what sent the dev team away from D-49 in the first place. **The critical path is now participant recruitment, which is the owner's.** **Task 051 authorized and issued 2026-12-05** — [the derived typing matrix](./rfcs/handoffs/MK-056-ux-acceptance-protocol/051-the-derived-typing-matrix.md), queued since task 047's review and chosen now because **it is the only item on the board that changes no behaviour**: M6's remaining gate is the L3 sessions, whose subject is the application, so every behaviour change from here changes the thing being measured. Task 047's review was right that the matrix would not have caught D-43 — and the four tasks since have paid for its case list, because **D-43, D-46 and D-49 were one invariant broken in three places**, each needing a different keystroke. The task derives the fields from the tree and the keystrokes from that table, guards **the screen** and says so (the store half stays with the hand cases), and must go **red on four histories it was not written for**. **The architect's stated reason for its order was wrong and is struck:** it was chosen partly because it *"cannot disturb M6"*, and the owner answered 2026-12-05 that the concern does not arise — a testing team is temporary and serialised against dev-team work, with no concurrent jobs. See the 2026-12-05 amendment under *Release and delivery policy*: **no freeze clause is written and none should be proposed again.** The case-list reason stands on its own. **Task 051 (`35de730`) accepted 2026-12-05 and the queue item closes** — 121 inputs across 32 surfaces in 3.9 s, green on the tree and **red on all four histories it was not written for**, every revert reproduced at review. A pure addition, with two properties nobody asked for: the overlay match is **exhaustive**, so a new overlay cannot silently escape the top-layer rule, and an exactness test makes the exceptions lists answerable — proved load-bearing at review, since a stale entry removes a field from all five shapes and only that test sees it. **Revert 4 reds only through the leading zero**, disclosed rather than papered over: the fixtures hold `120` and `3000`, so the caret edit cannot see D-49 on this data, and **the fixture was not changed to suit the instrument** — the mock workspace is what participants see. The division is recorded instead: derived guards the mechanism and the screen, the caret edit guards caret stability, the hand-written cases guard D-49's shape and the store. The task's third carried line item was **declined with evidence and the decline accepted** — the architect's *"kept in step by nothing"* was false, since the history path still writes that field. **The suite roughly doubles, 4.0 s to 8.1 s**, inside the bound; the lever for next time is the surface list (121 instances over 28 ids), not the shapes. **Task 052 authorized and issued 2026-12-05** on **D-51**, the last registered defect that misstates in both directions. Issuing it widened it: the register entry named the respond group, and a probe found `map_rule_match` does the same, so **two grouped mappings are keyed per field, not one**. The fix is mostly a deletion — task 050 left both history syncs with a single caller each, so the field parameter goes and the stale re-render becomes impossible rather than corrected — and the task asks for the granularity of all six operation variants to be **walked**, since task 049's §4 table asserted four were safe and D-49 was sitting in two of them. **Accepted the same day** (`38558c2`): **D-51 is closed on both groups**, with every claimed pre-fix failure reproduced at review and no undisclosed one. §5's audit is a **test** — widening the header key by one index turns it red — which is the answer to task 049's §4 table and the pattern for any future claim that a site is safe. **One required item carried:** of six mutations I ran, five bite and **deleting the respond sync's problem-clear leaves all 511 tests green**, so one assertion is owed in the first block of `undo_and_redo_preserve_invalid_drafts_of_other_groups_and_settings` — the behaviour is correct, the guard is not there, and I probed the state it protects. The commit also deleted `RespondDraftField`, which accepted **MK-064** §3 named as its vocabulary; **MK-064 amended at review** with the distinction the task established — the operation key is as wide as the mapping that commits it, the report identity as narrow as the field — and **MK-045 amended** with what an undo now discards and why no alternative is better. **2026-12-06:** tasks 053 and 054 accepted (queue rows 11 and 12), and writing MK-065 widened what precedes the sessions by one more item: the problem banner is **not localised at all** — sixteen titles and eleven details composed in the reducer as English literals (**D-53**) — in a cycle whose **session 2 is the Expert persona in Japanese**. **Task 055 is issued** for it, and task 056 follows with the reason sentence (**D-52**). So C3 now waits on recruitment (owner), ~~task 037's two re-runs~~, and MK-065's two tasks — of which only the first is the owner's, and none of the three blocks recruiting. **2026-12-07: task 055 accepted** (`1353bfd`) and **D-53 closed** — the problem banner and the creation notice now speak the user's language, which was the larger half of what session 2's Japanese Expert persona could not read. The review also moved the lock: `cargo audit` had stopped the gate since 2026-12-06 on two `serde_json` advisories, one of them reachable from a body condition the user types, and MK-054 permits no exception where a patched release exists — **the gate is green end to end again**. C3 now waits on recruitment (owner), ~~task 037's two re-runs~~, and **task 056**, the last of MK-065. **2026-12-13: task 057 accepted** (`3eb9ee4`) and **MK-065 is complete** — three tasks, 61 new keys in both locales, **D-53 and D-52 closed**, and the sentence selector recorded as a table so neither it nor the record can move alone. MK-063, MK-064 and MK-065 moved `accepted/` → `done/` the same day. **The two struck clauses above were stale when written**: task 037 has been complete since `7439269` on 2026-11-08, when combination 2 recorded its `wgpu` pass and all four of decision 7's mandatory combinations had an L2 pass, and the architect carried the clause forward into three later updates of this row regardless. **C3 now waits on participant recruitment alone — task 002, the owner's.** **2026-12-13, after the owner asked whether three documents were really all theirs:** the owner's entry point is now **[one page](./rfcs/handoffs/MK-056-ux-acceptance-protocol/002-owner-run-sheet.md)** — their part is choosing two people, sending drafted text, four screening questions and sitting the sessions, and nothing else in the 871 lines of the three task-002/003 documents is theirs. **Two sittings, not three** (session pack §0.4): all four mandatory combinations hold an L2 pass from task 037 (`7439269`), so §2.3's keyboard judgement and §2.4's 200% scale ride as segments of S2 and S1. The two session logs are pre-filled under `.git-exclude/m6-session-logs/`, outside git because no participant's name belongs in the record. **Reviewed by the dev team at the owner's request, 2026-12-15, and three decisions taken.** All three findings stood when checked against the source. **S2 cannot start in Japanese**: the application starts in English, keeps no setting, and has no language control until a workspace exists (the palette is inert outside `AppView::Workspace`, D-4), so a Japanese expert's real first boot *is* English — goal 1 runs in English, the switch becomes **B's own act** asked as a goal, goals 2–6 run in Japanese at 880×700, and scenario 6 for B drops its Japanese clause. **The second goal had no reachable entry state**: the wizard's Minimal default holds one `GET /health` and no `/api/orders`, so the owner opens `shop-api-mock` between goals 1 and 2 with the screen out of sight — using the workspace menu in front of a participant demonstrates a control under test. **And the first goal had two wordings, which was mine**: I rewrote it while copying it from the pack into the sheet and both logs, and `user.id` would have handed over the dotted-path syntax the body field is under test for; the pack's wording stands everywhere. Two corrections applied: the monitor is **`DP-5`**, not `DP-3`, so four scale commands would have acted on nothing, and the sheet gained a launch-and-size recipe (§4b) whose commands are verified and whose sequence is not. Recruitment was never blocked by any of it. Review: `.git-exclude/reviewed/2026-12-15-run-sheet-review.md`. **A second review the same day** caught §4b contradicting itself — it told the owner to set up *"with the app not launched"* while its own first command launches the application, and the pack's §2.2 said the window is sized *"before launching"*, which has no window to size. Both were mine, both fixed: the owner launches alone, sizes it, and leaves it untouched on the first screen, because what must stay unseen is the **participant's** first sight of that screen, not the facilitator's. §4b now also says to build the day before (there is no release binary and `cargo run` relinks) and records that nothing in the app runs on a timer, so an app launched early has not drifted. Review: `.git-exclude/reviewed/2026-12-15-run-sheet-4b-contradiction-review.md`. Every open defect is scheduled after the sessions, and the queue is deliberately empty: work that changes what a participant sees would re-open the capture evidence M6 depends on, so the next task is session-driven. | **P1** | two session logs, findings classified, no unresolved S1, readability probe answered | participants confirmed, and sessions begin **2026-12-19, at the owner's question — M6's sittings are not next, and were never urgent.** The owner expected their own part to be a short operation check on Windows, which is a fair reading of a programme that lists three supported platforms; two 90-minute sittings with recruited strangers is not that. **Two things go in front of the sittings, neither of them the owner's:** **task 058**, which turns Windows CI green (red for two weeks, D-57), and then **task 059**, the owner's ten-minute check that the GUI starts on Windows at all — CI has never started a window. **Task 059 passed on a Windows 11 VM, 2026-12-19**: window appears, first screen readable, three screens, typing in order, resize stops (the stopping size was not recorded). First start of this application on any platform but Linux. **macOS remains unstarted** and nobody here has a Mac. The sittings themselves wait on the owner's own timing and on two reachable participants, and the definition does not relax while they wait. |
| ~~**C4**~~ | M13 — **apimock-rs 6.x adoption**. *Renamed 2026-12-19: this row said "6.2", and the engine is now at **6.4.0** while our lockfile resolves `"6"` to **6.0.0**. The target is the current 6.x at the time the cycle runs, not a number fixed when the row was written.* | **P2** | MK-052 and MK-055 re-run, both oracle guards re-pinned, divergences re-classified | push **Authorized and opened 2026-12-19**, ahead of M6's sittings, with **0.11.0 tagged when it closes**. First task: **065**, a survey of what 6.1–6.4 changed against what we show — no dependency edit — because two of those releases touch recorded decisions of ours, and **6.3.0's PATCH matching makes a sentence Test Rule currently shows the user false**. The bump is task 066, written from the survey's answers. Second task, **067**, authorized by the owner the same day and independent of the engine work: the four packaging assets the Flatpak manifest installs and the tree does not have — `.desktop`, metainfo, a 512×512 icon, and the `packaging/linux/` directory — plus **D-64**, the application id the window never sets. Screenshots are deliberately **not** in it: C8 still has two pixel-moving tasks ahead, so any screenshot committed now is one regenerated later. **M13 is adopted, 2026-12-19**: `7a49c2d` (6.4.0, both oracle guards re-pinned, `preserve_order` owned), `65c3827` (PATCH in code and in two locales — the tag's condition), `f7801a9` (the five stale cases verified at last). 672 tests, CI and Gate green, the six default frames unmoved across an engine bump. What remains before the tag: the **0.11.0 CHANGELOG section**, mine. **CLOSED 2026-12-19** with the tag `0.11.0` (`9ddc26d`): the CHANGELOG's first entry since June carries the engine, snora 0.25 → 0.73, M9, M10, M12, task 021, the wizard's three simplifications, the packaging assets and eleven defects by number. 672 tests, gate and CI green **on the tagged commit itself**, and the metainfo's release entry restored and dated, which `appstreamcli` now validates without a pedantic note. |
| **C7** | **snora adoption beyond 0.42**, as **RFC MK-062** (number reserved; drafted after M6's findings are classified, not before). **snora 0.57.0 shipped 2026-11-08 and we are fifteen minors behind.** Nothing in it breaks us — assessed 2026-11-09 against our actual surface, which is `design::render`, `AppLayout`/`Dialog`/`Sheet`, `design::theme`, `Tokens` and two style helpers; 0.57's two breaking removals are toast APIs and both live deprecations are outside it. **Two things in 0.43–0.57 do matter**: 0.54's **two AAA presets**, which bear directly on the owner's *"kinder to elder people"* question that MK-059 left to evidence and MK-056's probe was amended to answer; and 0.55–0.57's overlay/keyboard semantics — *"overlays block the keyboard as they block the pointer"*, focus recovery, and an Escape message per overlay — **which this programme built for itself** in `App::topmost_overlay()` and MK-023. So adoption is a design review against our own model, not a bump. **Runs after M6 because a snora bump changes what a participant sees** (the C1/C2-before-C3 clause, and snora's own 2026-10-20 withdrawal: *"releases since 0.42.0 changed default-path appearance"*), and **before R2** because certifying a specification whose appearance layer is fifteen minors behind production reproduces exactly the error the C4-before-C5 clause names. Assessment: `.git-exclude/reviewed/2026-11-09-snora-0-57-0-assessment.md`. **Authorized by the project owner 2026-11-09, conditionally — *"if the upgrade is properly in control in schedule"* — and the control is this, in three steps with two owner gates.** **Step 1, the survey — DONE 2026-12-03, by the architect, and the answer is small.** Run against the **published sources** (0.62/0.65/0.66/0.67 are extracted locally) and a **detached worktree compiled at 0.67**, rather than against the guides: **every item of our surface is unchanged**, `cargo check --workspace --all-targets` is **clean**, and **470 + 57 + 27 + 4 tests pass** — including every contrast contract and the 320-cell headless matrix. **The 0.62/0.63 contrast repairs move no value we read** (muted 4.55/5.01, cursor 6.70/6.78/10.25/11.75, focus-vs-resting 3.74/2.63/1.40/1.19 at both versions): they repaired pairings snora draws, and we draw none. **And the AAA presets do not answer the readability question** — they exist under `design` alone, but `muted` is derived in our own `theme.rs` and reads 4.55/5.01 under them too, which **retires the architect's 2026-11-09 note** that they might hold the answer. So **C7 is a pin bump, a capture refresh, and one design decision** (0.65's keyboard-reachable form controls versus MK-023's region model). The pin still holds through M6: our measurements do not move, but snora's own drawn chrome will. Survey: `.git-exclude/reviewed/2026-12-03-c7-snora-survey.md`. **Gate 1 is spent.** **Step 2, the decision.** MK-062 is drafted *from the survey's findings plus M6's*, and goes to the owner with the size attached. **It is allowed to say "not yet"**: if the survey finds the adoption would replace our keyboard/overlay model rather than sit beside it, that is a design question with a number on it, and it returns to the owner instead of being decided inside a bump — the same stop the C2 audit was given, which used it twice. **Gate 2** is the owner authorizing the implementation. **Step 3, implementation in slices**, each with its own review, ending in M8's and M10's capture cases re-run against the new pixels. **The drift control between now and then:** every new snora minor gets a one-paragraph assessment against the surface list, appended to MK-058 on receipt of its notice — the architect does it without a relay unless it contains a decision. That is what keeps "fifteen behind" from silently becoming twenty. **It did not: 0.65.0 arrived 2026-11-18, eight minors in ten days, and we are now twenty-three behind.** Nothing in it forces a change on us (the right-hand-sheet repair is an edge we do not use; the typography correction binds applications that redefined `title`, which we do not), but it gives the survey **four concrete inputs**: 0.62 and 0.63 **move pixels** — they are contrast repairs to the presets we render, after snora found its own preset claims held for less than they said up to 0.62 — 0.63 changes `row_dir`'s return type, 0.64 makes `direction` a required argument on eight widget functions, and 0.65 adds keyboard-reachable form controls, which is a design question against our region/cursor model rather than a bump. **The survey is worth more now than when it was scheduled, and its size is still unknown — which is the argument for running it during recruitment rather than after M6.** **0.69.0 arrived 2026-12-07 — twenty-seven behind, and the first notice whose breaking changes break other teams and not us.** 0.67's `#[non_exhaustive]` `Icon` needs a `_` arm and we never match one; 0.70's two announced changes are the toast countdown (RFC-148) and `design::button`/chips becoming builders that need `.into()` (RFC-149), and we call none of those. **The one reply snora asks for does not apply** — `Holds`, `on_toast_attention` and `toast` appear zero times in `crates/` — so nothing is relayed. **One appearance item reaches us:** from 0.68 a raised card and a tooltip draw no shadow in the two high-contrast presets, and we render four dialogs and the drawer through snora's own `Dialog`/`Sheet`, so **Pass A's re-capture now covers the dialog card and the sheet, not only the dim**. Two survey inputs: 0.69's `soft_light`/`soft_dark` and `Appearance { scheme, contrast }` get the same measurement that retired the AAA presets, and 0.69's scroll-into-view (RFC-147) is something this programme already built, so adoption checks for a double scroll rather than assuming a gain. Assessment: MK-058's standing-practice block. **0.72.0 assessed 2026-12-15** (MK-058's standing-practice block): 0.70's compile break is outside our surface for the third notice running, 0.71's `header_menu` re-check came back negative — one call site, never the empty element D-22's one-overlay rule already prevented — and 0.73's disabled-control repaint changes none of our screenshots, because every form control we draw is iced's. **Two things for step 2.** 0.72's **`snora::list`** keeps a row's focus, caret, scroll and open state through insert, removal, move and swap **with no ids** — the exact class of D-33, D-37/D-40 and task 047, which we solved by discipline that still holds. **Corrected 2026-12-15 from 0.72's source:** this row first said adoption would *replace* our row rendering; it would not. The list takes **no focus of its own** (*"the keyboard route is a column's"*) and its own example puts a plain `iced::widget::text_input` in a row, so it wraps rows, leaves their content ours, and sits beside MK-023's region cursor. Still a step-2 decision allowed to answer *"not yet"*, but on cost, not on conflict. And 0.71's `Tokens::with_text_scale` could make M6's 200% segment scriptable at L2 instead of a display-mode dance, after the sessions rather than during them. 0.72's opt-in `system-appearance` is adoptable **only if the preset stays overridable**: a capture whose theme followed the host would defeat the frame manifest's ground-pixel check. **Recorded as a gain, not only a risk (2026-12-15, asked by the owner):** of everything in 0.70–0.73 it and `with_text_scale` are the two that would make the *application* better rather than merely not break it — today a high-contrast or dark-scheme user must discover the preset chooser in Settings, and a user who needs larger text has no in-app control at all. Both are **product decisions with a number**, not a pin bump, and both wait on M6: the readability probe is about to say whether text size is a problem at all, and session 1 and 2 are about to say whether the preset chooser is findable. Buying either before that is buying before the size is known. **And `with_text_scale` reaches nothing we draw today** (source, 2026-12-15): a scale does not reach iced's own widgets, and all nine of our sizes are hand-written constants, two of them with no snora role. The gain is conditional on re-sourcing our sizes from the tokens — an MK-059 change across every view — which is the honest price to put beside the probe's answer. `system-appearance` also brings the zbus/mundy stack with three unmaintained advisories on Linux: **recorded, not denied**, under MK-054's *vulnerabilities deny, warnings inventoried* policy, so dependency weight rather than a blocker. **And the trigger changes:** snora says this is their last letter on a schedule — they now write only when something breaks for us or we ask — so the next survey is **scheduled by us at C7**, not prompted by an envelope. **Survey done 2026-12-19 (task 060), authorized ahead of M6's sittings, and it is much smaller than the version gap suggests.** A scratch tree with `snora = "0.73"` and **no other edit** compiles and passes 560/57/27/4 tests with clippy clean; every surface we call is unchanged, and **the four presets' colour values, the type scale, spacing, radius and the focus ring are byte-identical** between 0.42 and 0.73. The contrast and readability evidence therefore survives the upgrade — which **corrects the premise of my own re-ordering argument**: I said M6 would otherwise test an appearance we intend to replace, and on the evidence it would not. The re-ordering stands on the upgrade being cheap, not on the appearance moving. One new transitive crate (`snora-interaction`); `sound` and `system` stay off, so MK-054's three unmaintained advisories stay out. **The one open question is pixels:** `Elevation` is new and the presets carry a shadow alpha, so dialogs, sheets and the workspace menu may now cast a shadow no colour change would explain. **The upgrade is therefore: bump, gate, one capture pass at the four presets against M8's images** — not a port. Survey: `rfcs/handoffs/MK-058-snora-0-28-adoption/060-the-0-73-survey.md`. | **P3** | the survey is **done**; what remains is the bump, `cargo audit`/`deny`, the MSRV leg, and the capture pass | **done 2026-12-19**: the bump is in (`snora = "0.73"`, one line, one new transitive crate), the gate passes including audit and deny, and **all six L2 frames are byte-identical across the bump** in the `light` preset, the one that carries a shadow alpha — `design::render` zeroes a dialog's shadow by design. Recorded as an amendment to **MK-058**, not as a new RFC: there was no design decision in a version string. **MK-062 is re-scoped and stays reserved** for *adopting capability* — `targets`, `TextScale`, `elevation`, the four new presets, the `control` and `list` widgets — which is a real design question for MK-059 and D-56, and is not scheduled. |
| **C8** | **The deferred register, in severity order, behaviour before pixels.** Opened 2026-12-19 on the owner's delegation of everything that is not the sittings. The "after M6" deferral existed to protect capture evidence; most of these rows do not touch a captured surface, and the sittings wait on people not yet found, so holding them buys nothing. **Order:** the silent losses first — **D-47 + D-42** (task 061, **accepted 2026-12-19**, `ace5293`; D-47 closed) and **task 062** (**accepted**, `10eb9ee`: D-42 and D-59 closed — the queue size is a readout, the wizard stops asking, five dead keys gone, and the default capture evidence byte-identical for the third change running), which handed up **D-60** → **task 063** (**accepted**, `12e3c5d`: the wizard's Trace section gone, three more dead keys with it), which handed up **D-61** → **task 064** (**accepted**, `28469e7`: the typed folder is the created workspace's path, and a doc comment it displaced was fixed by me in `285caad` rather than relayed). **The audit is done**: every value-collecting control in `screens/` and `shell/` was walked to its handler and its reader, and it found **D-62** (Settings' trace checkbox changes nothing but itself — which corrects a claim of mine in task 063), **D-63** (a fallback status that reads as saved and reaches nothing), a dead `DashPinToggle` message folded into the dead-path task, and the recent lists, which are **fixtures by design and recorded as a blind spot rather than changed**, because the frames M6 rests on are drawn from them; then **D-24** (Discard discards less than the drawer lists) and **D-48** (the undo stack drops its oldest entries while typing); then the dead paths **D-45** and **D-54**, which remove code and change nothing a user sees; then **D-55** (a composed string keeps its old language) and **D-38** (three content defects); then **D-42**'s neighbours in interaction; and **last, deliberately, the ones that move pixels** — **D-35** (the top bar pushes its buttons off the edge) and **D-56** (PATCH, whose mechanism snora settled), because those are the rows that make the capture evidence need re-running. **D-58** (no window size at launch) is unscheduled and is a decision, not a defect to patch. | **P2**, ahead of C3 while C3 has no participants | each task's own gate, CI on six legs, and a captured-frame comparison wherever a row could move a pixel | **one**: the owner's standing delegation of 2026-12-19, *"you and the development team come up with a way to resolve them"* |
| **C5** | R2 — integration readiness | **P4** | GO or NO-GO against R2's listed criteria | the decision itself |
| **C6** | **Publication readiness** — the packaging programme, as **RFC MK-061** (number reserved; drafted after R2 GO, not before). **Authorized in order, not in position: it runs after production integration, never from this mockup.** Its ordered deliverables, each a task: the version decision and the first changelog cut; licence and metadata completeness — **the dependency licence policy is now gated** (`cargo deny check licenses sources`, added 2026-12-02; GPL and LGPL excluded by the owner's rule, MPL-2.0 allowed), so what remains here is **our own** packaging: LICENSE and NOTICE inside every package — today they are in none, which Apache-2.0 §4 does not permit in a distribution — plus `keywords`, `categories`, `homepage`, `documentation`, and the stale snora version claims corrected — `README.md` lines 16 and 68 and `docs/src/architecture.md` lines 14 and 25 say **0.28**, `docs/src/designer-brief.md:369` says **0.8**, against a tree pinned at **0.42.0** since 2026-09-04); the declared runtime dependency set measured on a clean container rather than asserted; desktop integration (`.desktop` entry, icon set, man page — none exist); a tag-triggered release workflow producing the `apimokka-bin` input with checksums, plus the Clippy, `fmt` and gate legs CI does not run today; a packaging validation check under `scripts/`, so *"the package installs and the installed thing runs"* is gated like every other claim here; and only then the tag, crates.io, and AUR. **Rehearsed 2026-11-07, so the gaps above are measured:** `cargo package` succeeds for `apimokka-i18n` (9 files) and `apimokka-model` (38 files) and fails for `apimokka` only because its path dependencies are not yet on the registry — the ordinary publish order `i18n → model → app`, which means **the first publication is also the first test of its third step**. MK-017 (`archive/`, superseded) is the prior art and is not a substitute. | **P5** | the packaging validation check passes against a built package, and the owner authorizes the tag | the tag, and each registry push |

**Participant recruitment is not a cycle. It is an unblocked prerequisite**, and
it runs alongside C1 and C2 rather than after them. It is first in priority
despite producing no artifact, for two reasons that are both about dependency,
not duration:

- **nothing blocks it.** It has no prerequisite in this repository, so there is
  never a reason for it to be waiting;
- **nothing substitutes for it.** It is the only prerequisite in the programme
  that cannot be produced from inside the repository, so no amount of
  engineering progress moves it, and every other cycle can be closed with it
  still outstanding.

**Priority here means order of attention, never a calendar position.** This file
assigns no dates, durations, or windows — see its opening paragraph. A cycle is
ready when its prerequisites are closed and not before; it is finished when its
exit evidence exists and not before. Nothing in it is scheduled against time.

### Why this order and not another

- **C1 before C2** — both touch `theme.rs` and the shell views. C1 is a style
  fix with measured targets; C2 is a feature. Landing the small one first gives
  C2 a stable appearance baseline and keeps two changes out of one review.
- **C1 and C2 before C3** — both change what a participant sees. Running
  sessions first would record evidence against a build we then changed, and
  MK-056 requires findings to be re-tested against a recorded build identity. It
  would also spend participants rediscovering D-12, which is the exact waste the
  preparation gate exists to prevent.
- **C3 before C4** — `apimock-routing` supplies Test Rule's matcher primitives,
  and *"edit a rule's conditions and verify the change with Test Rule"* is a
  primary scenario. An engine change between the evidence and the sessions would
  make a finding unattributable. The engine cannot change a pixel, so unlike
  snora it poses no risk to M8's or M10's evidence — only to M6's.
- **C4 before C5** — R2 certifies a specification. Certifying one validated
  against 6.0.0 when production will build against 6.2 or later reproduces the
  error MK-060 was adopted to avoid.

### The D-12 scope decision, decided

D-12 is S1 and MK-056 forbids deferring an S1, so the choice was between
building a keyboard path and declaring keyboard-only operation out of scope for
this mockup. **The recommendation is to build it, bounded to MK-056's six
primary scenarios** — not to general keyboard operability.

- MK-023 line 17 already permits this shape: every control reachable *"via Tab
  **or the command palette**"*. Tab is not available — iced 0.14 gives focus only
  to `text_input` and `text_editor`, so no traversal we could wire would reach a
  `button` or a `pick_list`. The palette and M9's selection-plus-`Enter` idiom are
  the route, and they already exist.
- Scoping by **scenario** rather than by control is what makes it bounded. The
  known blocks are Welcome's two actions, Dashboard's workspace rows, and
  Settings' locale and audience-mode controls; the rest comes from the audit.
- **C2's first deliverable is that audit, and it is allowed to stop the cycle.**
  If the per-scenario control inventory comes back unbounded, the finding is
  reported and the scope question returns to the owner with a size attached
  instead of a guess.

**Settled 2026-11-03.** It was built, and **D-12 closed** with MK-023 slice 8
(`7df87ad`): all six primary scenarios captured keyboard-only, zero pointer
events. The audit did not come back unbounded, and it did stop the cycle twice
— slice 5's omissions and slice 6's two unassigned screens — exactly as this
clause allowed for. **Scoping by scenario was right and it was not the whole
of MK-023's acceptance**: that clause also requires every control the audit
inventory lists to be reachable, and slice 8's census found seven surfaces
where it is not. That remainder is **D-23**, at its own severity, closing with
slice 9. The lesson to carry out of C2 is the one the census embodies:
coverage accumulated slice by slice is not a claim anyone can check, so slice
9 turns the census into a test.

### Release cycles, concretely

**The Releases page, settled 2026-12-20 by the owner.** It showed 0.8.3 (May
2025, fltk-rs) as Latest, because a tag is not a release and only `0.11.0` is
tagged on this line. **The owner corrected me on two counts**: that "publication
waits for C6" was *my* rule, written into this plan and accepted with it, never
their decision — and they asked, reasonably, why the 0.9/0.10/0.11 tags could
not simply be released. **They could not: only `0.11.0` exists.** The twenty
`0.9.x`/`0.10.0` CHANGELOG entries arrived in this repository as **one squashed
commit**, `18912e0` "mockup 0.10.0" (2026-07-15, 149 files, ~21k insertions),
sitting directly on `7666b32`, the 0.8.3 commit. Releasing them would mean
inventing twenty tags against that single import — the contradictory history the
owner asked me to watch for when we corrected the CHANGELOG.

**Decided: no release of the new line until it is one.** Instead a dated note
was appended to the 0.8.3 release (its three binaries and its own text
untouched): 0.8.3 is the last of the fltk-rs application, development continued
on iced + snora against apimock-rs 6, configs do not carry over, and nothing
from the new line is published yet. So the page stops presenting a superseded
application as the project's current state, without promising a build that does
not exist.


There are none, and the policy below is unchanged. What replaces them:

- **the cycle above is the delivery rhythm** — four more of them, then the
  programme is finished;
- **the terminal artifact is R2's review package, and the deliverable is this
  repository**, not an archive. No snapshot is produced: the production project
  absorbs the repository, and `## Deferred beyond this roadmap` records that no
  validation check exists for an archive. Building one to ship an artifact nobody
  asked for would be work with no reader.
- **`v0.10.0` stays frozen** through C1–C5. Completed RFCs read
  `Implemented (Unreleased)`. R2 GO is a readiness label, not a version.

If the owner later wants a distributable snapshot, it is a separate authorized
task and the missing packaging validation is its first deliverable, not an
afterthought.

**Amended 2026-11-08 — publication is now authorized, and it is still not this
programme's to perform.** The project owner asked on 2026-11-07 whether a
GitHub tag, a crates.io publication, and AUR `apimokka` / `apimokka-bin` were
near, and authorized the answer: **R2 GO → production integration → C6 →
publication**, in that order and no other. Three things follow, and the first is
the reason for the rest:

- **what the tree is, measured rather than remembered:** `crates/app` and
  `crates/model` contain **no file I/O, no subprocess control, and no network**
  — re-verified 2026-11-07, the single `std::fs` call being a test that reads
  `src/` to audit itself. Publishing it would hand a user a GUI for apimock-rs
  that cannot open their config, cannot save an edit, and cannot start their
  server, while looking finished. That is the mockup working exactly as
  designed, and it is why **the mockup is not what gets published**;
- **R2 GO does not change that.** Its own clause says a GO *"permits adoption of
  the separately drafted production-integration roadmap"* and *"does not itself
  authorize those features"*. Publication sits on the far side of them, so C6 is
  the integrated application's packaging cycle;
- **C1–C5 are unchanged and nothing was reordered to accommodate C6.** It is
  last in priority (P4) because it is last in dependency.

**AUR preparation is held** until C6's version decision, desktop assets, release
assets, and declared runtime dependency set exist, because those four are its
inputs: PKGBUILDs written before them would be written against a target that
changes. The one item worth measuring ahead of C6 is **the runtime dependency
set on a clean Arch container** — needed whatever is published and whenever, and
the only entry on the list this repository cannot answer for itself.

**The L2 rig is load-sensitive, measured 2026-12-19.** Tasks 070 and 071 could
not produce the six default frames, and neither could I in three runs: the
`01-routes` frame showed the Dashboard and the `workspace-opened` checkpoint
showed the **wizard**, so the scripted keystrokes were landing on the wrong
control rather than merely late. `UX_PAUSE_SCALE=3` did not help. The cause was
**another session building on this machine** — `cargo test -p snora
--all-features` under `heat-guard.sh`, load average **15.3** against the 4–5
at which the rig passes; the last green run, earlier the same day, was on a
quiet machine, and the dev team's control run on a stashed tree failed
identically. **Confirmed the same day by a fourth run**: with the other sessions finished
— load **2.87**, GPU busy **0 %** — all six frames reproduced exactly, at
the same code. The failing runs were at load **15.0–15.8**. **Guarded from 2026-12-20 by task 072** (`e8dfdeb`): the rig reads the load,
the GPU and the render node before it launches anything, records all three in
every run's manifest pass or fail, and refuses above a provisional 8.0 with a
message naming the number and the remedy. The line now has four data points
rather than two — passes at 2.87 and **7.67**, failures at 15.0–15.8 —
so it sits just above a known-good run and well below every known-bad one.
**Consequence for the programme: L2 capture evidence cannot be obtained while
another team's job is running**, which is the owner's
serialisation rule seen from the inside. Code review and the gate are
unaffected — only the pixels are. When this happens the acceptance is held
and the register row stays open; it is not waived on the argument that the
change has no rendering path.

**Measured 2026-12-19, at the owner's question — the freeze held and the record
did not.** `v0.10.0` is intact and nothing was published, as intended. But
`[Unreleased]` carries **eight bullets** and names **two** of the **forty**
implemented RFCs (MK-057, and MK-060 only because it was added the same day).
Six months of accepted work is absent from it: **snora 0.42 → 0.73**,
**apimock-rs 6**, **M9** keyboard operability, **M10** typography and
readability, **M12** the keyboard interaction model, **task 021**'s contrast
work, and every register closure — D-42, D-47, D-57, D-59, D-60, D-61. It is all
recorded in `rfcs/done/` and in the register below, so nothing is lost; it is
simply not in the file a reader of the repository would open. **That is my
omission**: I reviewed every one of those tasks and never once required the
changelog line as exit evidence, and the freeze is what made the absence
invisible — with no release boundary, nothing ever forced the section to be
read.

**The rule that stops it recurring, in force from today:** a **cycle does not
close until its `CHANGELOG` section is written**, the same shape as *a push is
not finished until its CI run is green*. Per-task entries are not required; the
cycle's section is.

**The cadence I recommend, if the owner wants minor versions** — all four
boundaries are **tags on this repository only**, which by the paragraph below
claim nothing, with crates.io and AUR still at C6:

| Version | Cut at | Carries |
|---|---|---|
| **0.11.0** | end of **C4**, the engine adoption | everything since 0.10.0: apimock-rs 6.0 → 6.4, snora 0.42 → 0.73, M9, M10, M12, task 021, and whatever of C8 has landed |
| **0.12.0** | after **M6** and the findings its sittings produce | the UX acceptance evidence and its consequences |
| **0.13.0** | at **R2 GO** | the integration-ready specification state |
| — | **C6** | publishes a number that already exists; it does not invent one |

Under 0.x semver the minor is the only release lever, so each of those is a minor
and patches are reserved for a defect found after a tag. **Authorized by the owner
2026-12-19**, together with starting C4 ahead of the sittings: cycle boundaries
are tagged, registry publication stays at C6.

**0.11.0 was tagged 2026-12-19** at `9ddc26d`, and `main` was fast-forwarded to
it (`1656b64..9ddc26d`, 23 reviewed commits, no divergence) so that the default
branch contains the release. **C4 is closed.** The checklist below was met item
by item, with item 4 corrected rather than ticked.

**The 0.11.0 tag checklist, written down because the last thing I trusted to
memory was the changelog.** When C4 closes, the tag is not cut until all five
exist:

1. the **`CHANGELOG` section** for 0.11.0, carrying everything since 0.10.0 —
   the rule that a cycle does not close without it;
2. the **`<releases>` entry in the metainfo**, restored from the XML comment
   task 067 left and dated the tag's own date — `appstreamcli` rejects an
   undated release, which is why it is held rather than faked;
3. the **version in `Cargo.toml`**, and `Cargo.lock` regenerated with it;
4. ~~**`cargo-sources.json`**~~ — **corrected 2026-12-19, at the tag:** this
   belongs to **building** the Flatpak, not to cutting the tag. It is generated
   from the tagged lockfile by `flatpak-builder-tools`, which is not installed
   here, and nothing about the tag depends on it. It moves to whichever task
   builds the Flatpak;
5. the **gate and CI green on the tagged commit itself**, not on an ancestor;
6. ~~**task 068 accepted**~~ — **met 2026-12-19** (`65c3827`): the engine
   matches `PATCH` from 6.3.0, and the three sentences it made false are
   corrected in code and in both locales.

**Flathub, 2026-12-19.** The owner drafted a Flatpak manifest
(`io.github.apimokka.apimokka.yml`, with the app ID, the freedesktop 26.08
runtime, the `rust-stable` SDK extension and an offline `--locked` build) and
expects publication **on 0.11.0 or later**. Reviewed the same day
(`.git-exclude/reviewed/2026-12-19-flathub-manifest-review.md`): the skeleton is
right, one blocking error (the `app-id` names `nabbisen` while the filename and
the canonical remote name the `apimokka` org — for an `io.github.` ID the
second component **is** the GitHub owner), and **four assets the tree does not
have**: `packaging/linux/`, a `.desktop`, a `metainfo.xml` with an OARS rating
and a `<releases>` entry, and a 512×512 icon. Those four are **the same
inputs AUR preparation is held on**, so building them serves both.

**The manifest's own `finish-args` state the scope problem better than prose
can:** there is no `--share=network` and no `--filesystem=`, which is *exactly
correct* for a tree with no file I/O, no subprocess control and no network —
and is therefore a description of an application that cannot open the user's
config or serve a port. The real manifest needs both, and both arrive with
production integration. **Recommended: at 0.11.0 do everything reversible —
fix the ID, add the four assets, generate `cargo-sources.json` from the tag's
lockfile, and build the Flatpak locally to prove the manifest — and submit to
Flathub when the application can open a config and serve, which is where C6
already sits.** A Flathub listing is a stronger claim than `cargo install`: it
is an app store, and its users did not read a roadmap.

**If a public artifact is wanted sooner, the one honest shape is a GitHub tag
and release on this repository only**, labelled a UI/UX prototype with the
README's *"mockup only — no file I/O, no live server connection"* line promoted
above the fold. A tag claims nothing. `cargo install` and `pacman -S` both claim
*"this is the application"*, and that claim cannot be made yet. **Not
authorized; recorded as the available option.**

## The branches, since 2026-12-19

`main` was nineteen months stale — its last commit, May 2025, still carried the
old `src/` layout — so anyone who found the repository read a description of
software that no longer existed. On the owner's authorization it was
**fast-forwarded to `mockup-v0-01`** (`7666b32..a210d99`, 299 commits, no
divergence, nothing of its own lost). Three things that merge deliberately did
**not** do: no tag, no version bump, and no change to where publication sits —
tag, crates.io and AUR remain **C6, after R2 GO**. Work continues on
`mockup-v0-01` and reaches `main` only after review, so `main` stays the
reviewed line rather than the working one.

The README stopped calling the application a mockup in the same commit
(`a210d99`). The word was doing two jobs and only one was false: as a quality
claim it no longer held, as a **scope** statement — no file I/O, no live server,
nothing persisted — it is exactly true and is now stated plainly, together with
what is *not* imitated (matching is the engine's own `apimock-routing`).

## Programme-wide gate cadence

The canonical gate is the repository-owned script adopted in MK-054:

```sh
bash scripts/check-release-gates.sh
```

It runs the stable and Rust 1.91 test/build gates, strict Clippy, `cargo
audit`, **`cargo deny check licenses sources`**, the matcher-oracle and
RFC-integrity checkers, the capture-manifest and rig self-tests, and the
whitespace gate, stopping on first failure. Its self-test
(`bash scripts/check-release-gates-self-test.sh`) verifies the exact command
contract. Future CI should call this script rather than duplicate its command
list.

Run the canonical gate at every implementation checkpoint and at every step
exit. Documentation-only changes may record which gates were not rerun and why,
as M1–M4 closures did.

**CPU and heat budget, set by the project owner 2026-12-03.** The dev team's
local runs had been holding this machine at ~100% load and near its thermal
ceiling; sustained all-core compiles are a hardware risk, not just a slow
afternoon. Three changes, and they bind every task from here:

- **the gate caps its own parallelism.** `CARGO_BUILD_JOBS` defaults to **8**
  of this machine's 32 threads inside `scripts/check-release-gates.sh`. Raise
  it for a one-off (`CARGO_BUILD_JOBS=16 bash scripts/check-release-gates.sh`),
  never by editing the default;
- **the MSRV legs are CI's, not this machine's.** `cargo +1.91 test` and
  `cargo +1.91 build` left the local gate: they rebuild the whole ~450-crate
  graph with a second compiler, which was the gate's largest single cost, and
  `ci.yml` already runs both under 1.91 on **Linux, macOS and Windows**. The
  `rustc +1.91` and `cargo +1.91` probes stay, so a missing toolchain still
  fails loudly. **What this trades:** an MSRV break now reaches the remote and
  is caught by CI minutes later rather than before the push. Nothing is
  released from this branch, so the cost is a red CI run;
- **and that trade only works if someone reads the result, which for two weeks
  nobody did.** Windows CI was red from 2026-12-05 (`f033cd1`) to 2026-12-19,
  twenty-five consecutive runs, while every local gate passed — the break was in
  a test's own Unix assumption, not in the product (**D-57**). **A push is not
  finished until its CI run is green.** After pushing, check `gh run list
  --workflow=ci.yml --limit 1`, and if the run is still going, check it on the
  next turn rather than leaving it. This costs seconds and is the only thing
  that makes the MSRV and cross-platform legs evidence rather than decoration;
- **documentation-only changes do not run the full gate.** This section has
  always permitted it (*"may record which gates were not rerun and why"*);
  from here it is the expectation, not the exception. Run `check-rfcs.sh` and
  `git diff --check`, and say so in the commit or the review.

**Task 045 landed 2026-12-03** (`401ab69`): `.github/workflows/gate.yml` runs
`scripts/check-release-gates.sh` itself on a runner with prebuilt, pinned
`cargo-audit` and `cargo-deny`, so the local gate never has to grow back —
**C6 item 5 is closed**. Its measurement also found the machine at **92 °C**
with the rig using **one core of 32**: the heat was other working trees, so
**this budget holds for this project and does not protect the machine**.

**Every handoff from here states what it runs locally and what it leaves to
CI**, and a task that needs a sustained heavy run says so before it starts.
Measured after the change: a warm gate is **10.3 s wall, 7.5 s user, 87% of a
single core**.

**Commit messages: the rule is 400 characters, and history is not rewritten
to enforce it.** The rule
(`.git-exclude/rules/project-instructions-general-common.md`) is a digest plus
an optional body within 400 characters, because the durable reasoning belongs
in the RFC, this register or the review file — the places a future reader
opens. Two breaches are on the record and neither was fixed by a rebase: the
architect's commits through 2026-10-06 ran 1,500–2,500 characters, and
**`b37056a` (2026-12-07) carries 471**. Considered and declined 2026-12-13:
rewording `b37056a` would rewrite the eight commits above it, leave nine
citations of `1353bfd` and `e5e2797` in this file, MK-065 and its handoff
README pointing at hashes that no longer exist, and orphan the base task 057
is being built on. A legible over-long message costs less than a history that
disagrees with the documents citing it. **The mechanical cause, and the fix that was not
strong enough:** `wc -c` was run in the same `&&` chain as `git commit`, and
the record said *measure the message, then commit*. **2026-12-15: `7cf0c61`
broke the rule again at 407 characters**, with the measurement printing *410*
in the same shell line — because measuring is not gating. `wc` succeeded, so
the commit ran. That is the *"never pipe a gate to `tail`"* mistake in another
costume: a check whose exit code nothing reads is not a check.
**`scripts/check-commit-message.sh` is the fix** — it exits non-zero over 400
**characters** (an em dash is three bytes and one character), and it is used as
`bash scripts/check-commit-message.sh MSG && git commit -F MSG`, or linked as a
`commit-msg` hook. Neither breach is rewritten: that decision stands, and it
stands the more firmly for a second case where the rewrite would have been
cheap — one commit at HEAD, nothing citing it — because applying the rule only
when it is expensive is how a record stops meaning anything.

**Nothing is created outside this worktree and `/tmp`, set by the project
owner 2026-12-04.** *"Never make the outside here except `/tmp/` dirs dirty.
You must respect my home directory."* This binds every task, every script and
every helper session: scratch directories, handover directories, captured
frames staged outside the tree, downloaded tools — all of it goes under
`/tmp`, and nothing is written to `$HOME` or anywhere else on this machine.
Task 044's L2c handover directory was specified as `~/apimokka-l2c` when the
recipe was written; it is **`/tmp/apimokka-l2c`** from 2026-12-04. A task that
believes it needs to write outside those two places stops and asks the owner
rather than choosing a location.

**The first advisory the programme has had to act on, 2026-12-07.** `cargo
audit` stopped the gate from **2026-12-06** on `serde_json 1.0.150`:
**RUSTSEC-2026-0649** (`RawValue` deserialised from a map skips validation) and
**RUSTSEC-2026-0650** (parsing `Value` from untrusted input can overflow the
stack), both solved by **≥ 1.0.157**. Task 055 reported it and correctly did
not bump inside a task whose scope excludes dependency work; the architect
bumped it at review (`cargo update -p serde_json`, a `Cargo.lock` change
only). **MK-054 decides this without discretion:** it *"permits no RustSec
vulnerability exception"* and forbids a fork, `[patch.crates-io]`, ignore or
exception registry *"when compatible patched packages solve the active
advisories"*. Gate back to **exit 0, 0 vulnerabilities, 9 allowed warnings**.
**0650 was reachable from our own UI** — `map_body_condition` runs
`serde_json::from_str` on text typed into a body condition — which is the
reason this is recorded here and not only in a review; `RawValue` appears
nowhere in `crates/`.

**Licences, added 2026-12-02.** The gate now runs `cargo deny check licenses
sources` against a repository-owned `deny.toml`, because `cargo audit` reads
the advisory database and has no licence logic at all — the dependency
*licences* had never been checked by anything. **The policy is the project
owner's, stated 2026-12-02:** apimokka stays **Apache-2.0**, **MPL-2.0 is
acceptable**, and **GPL and LGPL are never acceptable**, in any version or
variant. cargo-deny expresses licences as an allow-list, so the rule is kept by
what the file does *not* name; a crate offering a choice (`self_cell` is
*"Apache-2.0 OR GPL-2.0-only"*, `r-efi` is *"MIT OR Apache-2.0 OR
LGPL-2.1-or-later"*) is accepted on its permissive arm, and a crate whose only
licence is GPL or LGPL fails. **Verified both ways** on 2026-12-02: the graph
passes as it stands (453 crates, `licenses ok, sources ok`), and with
`Apache-2.0` removed from the allow-list `self_cell` is **rejected** rather
than quietly accepted on its GPL arm. **Advisories stay with `cargo audit`** —
two scanners with two warning policies would make *"the scan is clean"*
ambiguous. `sources` is in the same step and costs nothing: it pins every crate
to the crates.io registry.

Two additions follow from decisions recorded after MK-054:

- **`cargo doc --workspace --no-deps --locked`** joins the gate. It ran once in
  M3 to validate model intra-doc links and was never repeated, so link rot goes
  undetected. `cargo test --workspace --doc` covers doctests, which is a
  different check.
- **Cross-platform verification.** The canonical gate proves one host platform.
  Because the project is intended to support Linux, macOS, and Windows, a
  build-and-test run on each supported platform is required before R2, and a
  platform must not be claimed as supported without a recorded run. `cargo
  audit` is unaffected, since `Cargo.lock` is target-independent.

> **Overtaken 2026-08-03, recorded 2026-09-16.** The paragraphs below are kept
> as the reasoning that was current until M6's L1 unit delivered hosted CI —
> GitHub Actions, three platforms × two toolchains, six legs, run
> `30824280662` at `469e6cf`, evidence in
> `docs/src/development-and-gates.md`. **Every milestone accepted since (M8,
> M11, M9, M10) and every defect task (018, 019, 020) was accepted on "CI green
> on all six legs", so CI, not manual capture, is now the cross-platform
> record.** The three bullets below remain individually true and are why CI was
> not built earlier; they are no longer why it does not exist. Manual capture
> retains the role the second bullet describes — rendering, font metrics and
> high-contrast behaviour, which no build gate can assess and which M6 judges.

Cross-platform verification was, until M6's L1, performed **manually and
recorded as evidence** rather than through CI. MK-054's deferral of hosted CI
stood on three grounds, and cross-platform scope did not by itself overturn
them:

- the mockup contains no filesystem, process, or network code, so a successful
  build on another platform carries little information;
- what actually varies across platforms here is rendering, font metrics, window
  decoration, layout overflow, and high-contrast behaviour, none of which a
  build gate can assess. Those are validated by human inspection in M6;
- the number of remaining verification events before this repository is
  absorbed into the production project is small and bounded, so CI setup and
  maintenance would not amortize.

What changed that calculus was M6 itself: MK-056 requires a recorded
build-and-test run on every platform claimed as supported, and repeating that
by hand at each of the remaining verification events cost more than the
workflow did. The production GUI project will need CI on far stronger grounds —
path resolution, subprocess control, and a trace transport whose UDS option is
Unix-only and needs a TCP path on Windows.

Any approved advisory exception must be repository-owned and machine-checked.
Its record must include advisory ID, dependency path, exploitability analysis,
decision owner, approval date, expiry, and remediation trigger. The policy
check must fail for an unapproved or expired exception even when `cargo audit`
continues to print the advisory.

## Completed steps

Scope and exit criteria for M0–M4 are preserved in their RFCs and in
`docs/src/development-and-gates.md`. Summary of what each established:

- **M0 — Planning approval.** Agreed scope, ordering, gate policy, ownership,
  and the RFC queue.
- **M1 — Repository truth (MK-051).** Rebuilt the RFC index from disk,
  reconciled versions and Status fields, recorded the snora de-vendoring, and
  added the executable RFC-integrity checker.
- **M2 — Match-test conformance (MK-052).** Made Test Rule fail-closed against
  real `apimock-routing` matcher primitives — 5.10.0 then, **6.0.0 since M11** —
  with a published capability matrix and a matcher-oracle guard against
  unreviewed dependency drift.
- **M3 — Integration boundary (MK-053).** Replaced direct snapshot mutation
  with the `WorkspacePort` mapping boundary: typed atomic transactions, stable
  condition identity, canonical/render correlation, semantic undo/redo, runtime
  correlation, and typed Global Save reporting.
- **M4 — Quality and security gates (MK-054).** Cleared the workspace warning
  backlog without suppression, removed the iced highlighter dependency chain,
  resolved both `quick-xml` advisories through compatible updates, and added
  the canonical release-gate script and its self-test.

## Step definitions

Scope and exit criteria for the steps not summarised above. **This section is
not a statement of what remains** — the progress table below is the authority
on status, and each subsection carries its own marker. Completed definitions
are kept rather than deleted: they are what the exit evidence was judged
against.

**Of these, only M6 and R2 remain.**

### M7 — Engine contract conformance

> **Complete**, accepted 2026-08-02. Superseded in one respect: M11 later
> carried the engine from 5.10.0 to 6.0.0, so the version named throughout this
> subsection is the one M7 was judged against, not the one in the tree.

**Goal:** verify the M3 editing boundary against the real apimock-rs
configuration contract instead of against a locally designed mapping.

**Why this exists.** M3 was designed on the premise that no reproducible
`apimock-config` artifact was available. That is true only of 5.10.1, which was
never published. `apimock-config` 5.10.0 has been on crates.io since
2026-05-16 with MSRV 1.91.0 and exposes the full `Workspace::load / snapshot /
apply / validate / save / list_directory` surface and the `EditCommand` enum.
M2 had already adopted `apimock-routing` 5.10.0 as an executable oracle, so the
programme applied two different standards to the same engine family. B2 is
currently closed against our own mapping, not against the contract we must
integrate with.

Scope:

- adopt `apimock-config` 5.10.0 as a **test-only dev-dependency**; production
  targets gain no filesystem, process, or network code;
- execute the MK-053 port contract suite against a real `Workspace` in a
  temporary directory, covering `EditCommand` shapes, per-condition `NodeId`
  addressing, `Option<Vec<_>>` preserve/clear/replace semantics, apply
  diagnostics, changed nodes, and reload/restart hints;
- record every mapping divergence with executable evidence;
- reduce the `ReferenceGap` inventory in `docs/src/architecture.md` to items the
  real artifact genuinely does not establish;
- correct the "no reproducible artifact" statements in
  `docs/src/architecture.md`, `crates/model/README.md`, and
  `docs/src/match-test-conformance.md`;
- extend the oracle guard to pin `apimock-config` version, source, checksum,
  and activated features.

Exit gate:

- the contract suite runs against real `apimock-config` 5.10.0 and passes, or
  each failure is recorded as an accepted, documented divergence;
- no production (non-dev) dependency on `apimock-config` exists;
- the `ReferenceGap` inventory reflects the artifact rather than its absence;
- no document claims an unavailable artifact where 5.10.0 establishes the
  behavior;
- the canonical gate passes.

### R1 — Blocking architecture re-review

> **Complete** — **CONDITIONAL GO** recorded 2026-08-02; condition R1-1 closed.

**Goal:** independently verify that findings B1–B5 are resolved.

Required inputs: M1 governance evidence; M2 operator conformance matrix and
test output; M3 adapter/mapping RFC, implementation, and contract tests; M4
toolchain and security gate evidence; **M7 engine-conformance evidence**.

Decision:

- **GO:** M5 and M6 proceed toward an integration-ready baseline;
- **CONDITIONAL GO:** only listed non-production work may proceed;
- **NO-GO:** return unresolved blockers to the owning step.

### M5 — Maintainable structure

> **Complete**, accepted 2026-08-04 (MK-057, seven reviewed slices).

**Goal:** bring the codebase back within the project's file-organization rules
without changing behavior.

Scope:

- split `app.rs` by state/reducer domain, building on the test extraction and
  reducer/adapter seam completed in M3;
- split `screens/routes.rs` by sidebar, rule-set configuration, editor,
  fallback editor, script viewer, and trace activity boundaries;
- split `model/mock.rs` fixtures and tests;
- remove any remaining dead placeholders. The fake discarded
  `UndoCommand::AddRule` recorded in the 2026-07-15 architecture review was
  already removed by MK-053 and is not outstanding;
- preserve public crate boundaries and behavior through focused tests.

Exit gate:

- no implementation file exceeds 500 ELOC without either a reviewed written
  reason, or a recorded boundary decision naming a specific follow-up. The
  second disposition was added by project-owner decision on 2026-08-04, aligning
  this clause with the 300-ELOC clause below, which already accepted a
  follow-up. The deferred items it admits are named in the progress table;
- files above 300 ELOC have an explicit cohesion justification or follow-up;
- implementation files contain no inline test modules where the project rule
  requires separate test files;
- the canonical gate remains green after every split.

### M6 — UX acceptance evidence

> **Implementing** — L1, the preparation gate and L2 are closed; **L3 human
> sessions remain, blocked only on participant recruitment.**

**Goal:** validate the mockup for its actual purpose: stakeholder review of
workflows and interaction design.

Preparation and scope:

- inventory user-visible literals before acceptance; migrate hard-coded English
  to i18n keys or record an explicit reviewed exemption;
- name participant personas or stakeholder roles, including at least a Guided
  newcomer and an Expert apimock-rs user;
- define scenario scripts, issue-severity definitions, facilitator rules, and
  the exact environment/build identity;
- cover both pointer and keyboard paths for open/create workspace,
  add/edit/test rule, inspect trace outcome, save/revert fallback draft, and
  change settings;
- visible focus, non-color status communication, high-contrast themes, and 200%
  text-scale checks where the platform supports them;
- select a representative matrix across Guided/Expert, EN/JA, themes, supported
  window sizes, input methods, **and supported platforms**. Full Cartesian
  coverage is not required, but every dimension must appear in a risk-based
  combination;
- correct platform-conditional user-facing copy. **Largely closed 2026-08-02 by
  dev-team task 002**, which built `accelerator.rs` as the single source of both
  the matcher and the display label and gave every advertised binding a
  `(macos, other)` pair; the command palette now renders
  `accelerator::display(...)`, and `README.md:64` names both notations. Accelerator
  notation is platform key-cap notation, not prose, and is exempt from i18n by
  that module's recorded decision — so it does *not* belong to the localization
  inventory above, as an earlier revision of this bullet claimed. **One site was
  missed and is now D-11**: `shell/view.rs:196` hard-codes `⌘Z` in the undo
  banner. It remains independently fixable ahead of M6.

Outcome criteria:

- each primary scenario records completion, facilitator rescue, critical-error
  count, elapsed time where useful, and participant observations;
- no release-blocking scenario requires facilitator rescue;
- severity rules distinguish blocking workflow failure, serious confusion or
  accessibility failure, and non-blocking polish;
- fixes receive targeted re-test with the same scenario and build identity;
- deferral is allowed only for a named owner, rationale, user impact, and target
  step, and never for a release-blocking workflow failure.

Exit gate:

- localization inventory has no unexplained user-visible English literals;
- findings, outcomes, screenshots/notes, personas, scenarios, and environment
  details are captured;
- primary scenarios complete without facilitator rescue and without unresolved
  critical errors;
- blocking clipping, focus, navigation, or misleading-affordance issues are fixed;
- enabled no-op controls are removed, disabled with a reason, or implemented;
- required fixes are re-tested and any permitted deferrals satisfy the recorded
  deferral rule;
- remaining accessibility gaps are explicit production requirements.

### R2 — Integration readiness

> **Not started** — follows M6.

**Goal:** decide whether the stabilized mockup can become the executable
specification for production GUI integration.

GO requires:

- R1 did not leave blocking findings;
- M5 and M6 exit gates pass;
- current docs, RFC index, changelog, gate evidence, and archive contents agree;
- every platform claimed as supported has a recorded build-and-test run;
- the no-I/O mockup boundary and the next production-integration risks are
  documented;
- the project owner approves the review package.

A GO decision permits adoption of the separately drafted production-integration
roadmap for file I/O, subprocess lifecycle, trace transport, external edits,
persistence, and Rhai editing. It does not itself authorize those features.

## RFC design queue

RFC identifiers are assigned only when files are created.

| Order | Topic | Step | State |
|---:|---|---|---|
| 1 | Repository governance repair and automated RFC integrity | M1 | MK-051 Implemented |
| 2 | Test-rule matcher conformance | M2 | MK-052 Implemented |
| 3 | GUI editing boundary and apimock-rs mapping/adapter | M3 | MK-053 Implemented |
| 4 | Release gates, dependency policy, and security exceptions | M4 | MK-054 Implemented |
| 5 | Engine contract conformance against real `apimock-config` | M7 | MK-055 Implemented |
| 6 | Reducer, routes, fixtures, and test modularization | M5 | MK-057 Implemented |
| 7 | UX and accessibility acceptance protocol | M6 | MK-056 **Accepted (authorized 2026-08-02)** — **corrected 2026-12-15**: this row said *Proposed*, which the RFC's own status has contradicted since acceptance, and the 2026-12-13 lifecycle pass that moved MK-063, MK-064 and MK-065 to `done/` did not check it. Now **the only RFC in `accepted/`**, and its implementation is M6's sessions themselves — it reaches `done/` when their evidence is classified, not before. |
| 8 | snora design-system adoption | M8 | MK-058 Implemented |
| 9 | apimock-rs 6.0.0 adoption | M11 | MK-060 Implemented |
| 10 | Typography and readability | M10 | MK-059 Implemented |
| 11 | The fallback save joins the history | **built** | MK-063 Accepted 2026-12-04 — **[task 053](./rfcs/handoffs/MK-063-fallback-save-history/053-the-save-that-can-be-stepped-back.md) accepted 2026-12-05** (`134ce47`): one entry per save, undo restoring `saved` and its status while the draft keeps the typing, redo re-committing the entry's own content, dirtiness still derived with no new flag. **Two amendments to the RFC at review:** its *Revert and Undo are never both live* was derived from a false premise — a Clean file can be typed into while its save entry stands — and the footer sentence stays as it is (proposal A), because naming a transient affordance in a permanent line is D-44's own error class. **One required item carried**, see D-44. |
| 12 | Save reports the fields it did not apply | **built** | MK-064 **Accepted 2026-12-05** — **[task 054](./rfcs/handoffs/MK-064-save-reports-unapplied/054-the-field-that-says-what-is-stored.md) accepted 2026-12-05** (`68f77c6`): one predicate, both consumers, and §4c's standing field line naming the stored value. **D-50 and D-44 closed.** §5's reason clause was amended at review — the rejection's own wording turned out to be a Rust debug identifier, which is now **D-52** — and the banner withholds the clause until the owner settles it. Two items carried. |
| 13 | The rejection speaks the user's language | **built** | MK-065 **Accepted 2026-12-06** — the banner's own text. **[Task 055](./rfcs/handoffs/MK-065-rejection-in-the-users-language/055-the-banner-in-the-users-language.md) accepted 2026-12-07** (`1353bfd`): 35 keys in both locales, the three presenters taking a `Key` so a literal title is a type error, the wizard notice as one key with two named placeholders, English byte-identical and `technical_detail` untouched. **D-53 closed.** Their walk found a **17th title** my table missed (`Rule-set creation rejected`), and task 054's carried `Rule {…}` case is discharged three ways. Two items carried into **task 056**: a per-file key census (two of my mutations swap a title key and stay green — the D-28 class, one cycle early), and the drawer naming *which* rule. Task 056 then lands §4's sentence table and closes **D-52**. **[Task 056](./rfcs/handoffs/MK-065-rejection-in-the-users-language/056-the-banner-says-why.md) accepted 2026-12-08** (`e5e2797`): one selector with no wildcard over either enum, 24 keys in both locales, the three readings composed by one function, and **D-52 closed** — no user-visible string carries a Rust identifier over 46 driven refusals, as a property derived from the model's own enums. Their walk of all 30-odd kinds also found that the rule editor offers **PATCH**, which the pinned engine refuses in its own words (probed at review) — **D-56**, after M6, because MK-052 already decided that unavailable choices are retained and task 056 made the refusal legible. Two items carried into **task 057, issued 2026-12-08**: of the 22 sentences only one is pinned to its pair, so a symmetric swap survives the suite; and with §7 in place a whole unapplied rule reads *"The POST /api/orders … field was not applied. Nothing is saved for it."* — a rule is not a field, and the rule **is** saved. **[Task 057](./rfcs/handoffs/MK-065-rejection-in-the-users-language/057-the-sentence-is-pinned-to-its-pair.md) accepted 2026-12-13** (`3eb9ee4`): the selector recorded as a **49-row table**, total over 20 subjects × every kind, so a symmetric swap now fails on both sides while the census stays green — and §4e gives an unapplied rule its own banner and sentence. **MK-065 is complete**, and it, **MK-063** and **MK-064** moved `accepted/` → `done/`: all three had been built and the index said otherwise, which R2's GO criterion forbids. **Task 056 issued 2026-12-07** and it is larger than MK-065 thought: checking the tree before writing it showed MK-064 §5's interim was never built, so the save banner's own sentence carries the identifier in Guided too. |

M9 is the one milestone with no RFC of its own, by design: it implements
MK-033 and MK-023's first-screen half as written, and dev-team task 014 says so
explicitly. MK-033 remains `Proposed` because its context-aware disabled
commands were never built; MK-023 because Tab traversal was not taken.

Optional developer handoffs should be created only where the RFC is too large
to implement safely from the design alone. M5's package should include a
file-move sequence and regression checklist. M7's package should include a
divergence matrix if the conformance run finds more than a few differences.

## Release and delivery policy

This programme produces **no release**. apimokka is a mockup whose delivery is
integration into the production GUI project, not publication. Accordingly:

- no version bump, tag, push, registry publication, or release archive is
  produced by this programme;
- `v0.10.0` remains the recorded version; completed RFCs are recorded as
  `Implemented (Unreleased)`;
- integration-ready labeling is reserved for R2 GO and refers to specification
  readiness, not to a released artifact;
- tags, archives, version bumps, and registry publication are created only on
  explicit project-owner authorization for that task;
- commits and pushes follow the rule reconciled below, not this clause's
  earlier blanket form.

If the project owner later wants a distributable snapshot for archival or
handoff, it follows the project rule — files at archive root, version suffix in
the archive name, and no `.git`, `.git-exclude`, or `target` content — and is
requested explicitly rather than produced on a cadence.

**Amended 2026-11-08 — the push rule, reconciled, and audit finding B3 is
closed.** This policy read *"do not create commits, tags, archives, or pushes
without explicit project-owner authorization for that task"*, which was
**stricter than the rule that authorizes both models** (*"Both the
High-Capability Model and the Mid-Capability Model are authorized to commit and
push"*) and stricter than the owner's own practice. The architect propagated the
stricter text into every dev-team handoff, which is why it was recorded as
**finding B3** of `.git-exclude/reviewed/2026-10-06-roles-and-rules-compliance-audit.md`
as *"a contradiction that should not stand"*, with the correction left as a
proposal because §13 of the workflow document requires a project-specific
override to be documented and approved rather than assumed.

**The project owner settled it on 2026-11-08:** *"You may commit and push…
Besides, the dev team may commit and push only what they make and get as
approved."* So:

- **the architect may commit and push** without asking for each task;
- **the dev team may commit and push only work they authored and that has been
  reviewed and approved** — an unreviewed or rejected change does not reach the
  remote, which is what the branch-sharing risk in *Risks and controls* is
  about;
- **tags, version bumps, archives, and registry publication still require
  explicit authorization for that task.** Nothing above touches them, and C6 is
  where they live.

Dev-team handoffs issued after this date carry the reconciled rule, not the
blanket one.

**Amended 2026-12-05 — teams are serialised, so there is no freeze policy and
none is needed.** The architect asked whether the application should be frozen
once M6's participants are confirmed, on the reasoning that a behaviour change
landing mid-session would mean the sessions measured a build we had moved past.

**The project owner answered that the concern does not arise:** the other
session is *"a temporary team to test the app. Only for it"*, and *"I will
manage no concurrent jobs among you and the other teams."* **Sequencing between
the dev team and any testing team is the owner's, and it is serial.** So:

- **no freeze clause is written, and none should be proposed again.** A testing
  team and dev-team work do not overlap, by the owner's management rather than
  by a rule in this file;
- **the architect does not schedule around a session that has not started.**
  Work is ordered by dependency as it always has been — see *"priority is order,
  not calendar"* — and pauses when the owner starts a testing team;
- the L2c subject (task 044) was such a team, which is why it was given a
  session that could not read this tree: the isolation there was about **reach**,
  not about concurrency.

**Amended 2026-11-08.** Publication — tag, crates.io, AUR — is **authorized as
cycle C6**, which runs after R2 GO and after production integration. Every
clause above continues to bind **this** programme: no version bump, tag,
registry publication, or archive is produced by C1–C5, `v0.10.0` stays the
recorded version, and nothing is committed, tagged, archived, or pushed without
explicit authorization for that task. What changed is only that the programme
now has a named, ordered destination for the work the policy previously left as
*"a separate authorized task"* — see **C6** in the cycle table for its
deliverables, and the amendment under *"Release cycles, concretely"* for why the
mockup itself is not what gets published.

## Risks and controls

| Risk | Effect | Control |
|---|---|---|
| Real `apimock-config` reveals material mapping divergence | M7 rework, possible M3 amendment | Test against the real artifact before R1, not after; record divergences rather than hiding them |
| `apimock-config` pulls a conflicting `apimock-routing` resolution | M7 blocked | Verify the resolved graph and extend the oracle guard before accepting |
| Test-only engine dependency leaks into production targets | Scope breach | Dev-dependency only; verify no production target references it |
| Adapter work expands into production I/O | M7 overrun | Keep filesystem and live server control explicitly out of scope |
| Structural split overlaps behavior changes | Regression risk | Keep M5 behavior-neutral; run the canonical gate after each split |
| UX participants unavailable | R2 blocked | Identify participants at M6 protocol design, not at session time |
| **Standing still on snora does not keep the jump the same size** (added 2026-11-09) | Each release removes items deprecated three minors earlier, and appearance has moved since 0.42.0 by snora's own account, so the cost of C7 grows with every minor we skip | **Standing practice, set 2026-11-09:** every snora notice that arrives gets a one-paragraph assessment against the surface list, appended to MK-058 on receipt, so the delta is always known and never discovered at adoption time. The pin is held through M6 deliberately rather than by inattention; C7's survey converts the remaining unknown into a number before any code moves. **Working as set:** 0.65.0, the 2026-12-03 survey and 0.69.0 each took one pass, and 0.69.0 is the first where the distance grew without the cost growing with it |
| ~~**The capture rig cannot use `wgpu` until the host reboots**~~ — **cleared 2026-11-08**, the host now runs `7.3.3-1-cachyos` with its module tree present | Task 037's combination-2 re-run cannot produce comparable evidence — MK-056 decision 7 records the renderer, and its first run was `wgpu` | The running kernel is `7.3.1-1-cachyos` and its module tree was replaced by the `7.3.3-1` upgrade at 09:14 on 2026-11-08, so no unloaded kernel module can load and the nested compositor's dmabuf import fails. The GPU is healthy (`vulkaninfo`: RADV, Mesa 26.2.6). **Remedy: reboot the host — the project owner's action, not an engineering task.** The 880×700 editor surface needs no GPU and can run first |
| **A toolchain upgrade can red the gate under anyone's feet, and CI cannot see it** (added 2026-11-13) | On 2026-11-13 the host's stable moved to **1.100.0** and its `needless_range_loop` flagged two loops in `regions.rs` that nobody had touched: `bash scripts/check-release-gates.sh` went red while **every CI run stayed green**, because CI runs build and test only. Fixed the same day (`e679844`, mechanical, behaviour-identical, tests unchanged) — but the gap is structural: the only place a lint regression surfaces is one maintainer's machine | **C6 already carries the fix** — the Clippy, `fmt` and gate legs CI does not run today. Until then, run the full gate before trusting a green CI badge, and treat a red gate after a toolchain bump as environmental until proven otherwise |
| ~~**A layout defect has no cheap level to fail at**~~ — **closed 2026-11-18**: the headless level exists (task 043, `1e70575`), 320 cells on every `cargo test` in 3.1 s, red on the history that produced D-31…D-34 and green at HEAD. Its first architect-run red found a fourth instance nobody had listed (the Delay unit `"ms"`, zero-width at 880×700 before task 040) | **A layout defect has no cheap level to fail at** (added 2026-11-11) | D-31 and D-33 were S1 clipping defects that only a capture could find, each costing a run, a review and a task; the suite had unit tests and real windows with nothing between | The project owner's 2026-11-11 *Test Optimization Rules* name the missing level and **iced ships it** (`iced_test 0.14.0`, matching our pin, taking our element type). **Task 043** spikes it against D-31's and D-33's own geometry before building anything, and is allowed to report that the harness cannot see clipping. MK-056's layered model amended the same day: L1, **L2a headless**, L2b capture, L3 sessions |
| **A capture rig proves a file exists, not that it is this run's frame** (added 2026-11-08) | Evidence that reads as genuine but is stale, duplicated, or from another theme — three instances in three tasks (async write, assumed geometry, duplicate files) | Task 037's re-run adds a per-run manifest: every kept frame's MD5 and measured ground pixel, and the run fails on a duplicate MD5 or a ground that does not match the requested theme |
| Reviewer independence unavailable for a step | Weakened evidence | Project owner confirms directly and the deviation is recorded |
| New advisory disclosed after M4 | Gate regression | Canonical gate runs `cargo audit` at every step exit |
| MSRV dependency incompatibility | Late failure | Rust 1.91 checks run in the canonical gate, not only at exits |
| **A wrong sentence in a task, RFC or evidence file outlives the reasoning that produced it** | Work is scoped, skipped or justified on a premise nobody re-checks; it is then restated more strongly by the next reader | **Observed four times** (snora's `find_focused` constraint that does not bind us, twice; the 0.41.0 chrome-border scoping; task 020's "not observable on this host"). Correct the source document in place with a dated correction block rather than only the review — three of the four were propagated by someone reading the stale file, not the correction. Prefer citing a section over a line number: `ROADMAP.md:400` for the push rule has drifted twice and cost a correction each time. |
| **A push carries every commit beneath it, so "commit but do not push" cannot hold on a shared branch** | Reviewed-but-unapproved work reaches the remote invisibly; a dev-team status report becomes wrong through no fault of its author | **Observed 2026-10-06**: the architect's documentation pushes (`a032aba`, `d5a7754`, `246d324`) carried the whole D-13/D-14 implementation to the remote, including `2b828bf` at the moment its review said *Corrections Required*. **Control: run `git log origin/<branch>..HEAD` before every push and read what it would carry.** The instruction in every handoff assumes a property the branch does not have; reconciling `ROADMAP.md`'s per-task push rule with the rules file's standing authorization is finding B3 of the 2026-10-06 compliance audit and is owed. |
| **`lru` 0.16.4 carries an unfixable use-after-free on a runtime path** (RUSTSEC-2026-0253) | Memory corruption is reachable in principle wherever the application renders with wgpu, which is iced's default | **Accepted, not ignored.** `cargo update -p lru` moves zero packages: `cryoglyph` pins below the patched 0.18.2 and has published no release that lifts it, so no consumer of iced can clear it today. The failure needs a stored key whose `Drop` panics with unwinding enabled — a path this application does not create. **Re-check whenever `cryoglyph` or `iced` releases**; it is the only advisory in our graph that is both unsound and compiled. Distinguish it from `paste` and `anyhow`, which are lockfile-only entries never built for any supported platform. |

## Progress tracking

Step status is one of `Not started`, `Designing`, `Implementing`, `In review`,
`Complete`, or `Blocked`. Update this table whenever a step changes state;
detailed task progress belongs in its RFC or handoff.

Allowed transitions are:

```text
Not started → Designing → Implementing → In review → Complete
                       ↘ Blocked ← any active state
```

`Complete` means the independent reviewer accepted the exit-gate evidence and
the evidence approver recorded acceptance. Finishing implementation alone moves
the step to `In review`, not `Complete`. A blocked step records the blocking
condition, owner, and next decision.

**Moving a step to `Complete` has three parts, not one.** Update the row below;
**move the step's RFC to `rfcs/done/` and set its Status field**; and update any
prose the step made untrue. Added 2026-09-16 because the first was done four
times and the second never — MK-033, MK-058, MK-059 and MK-060 all sat in
`rfcs/proposed/` after their milestones were accepted, and M11 left two
documents describing an engine version it had replaced. `check-rfcs.sh` cannot
catch either: it verifies that a folder and a Status field agree, which a
shipped-but-unmoved RFC satisfies perfectly. **This is a review obligation, not
a gate.**

**Qualified 2026-11-08:** the lifecycle now has the fourth folder the project's
own policy had always specified. `rfcs/accepted/` exists — *"review complete;
implementer may start"* — so an RFC whose design the owner has accepted no
longer sits in `proposed/` asserting the opposite, and the step above reads
*"move the RFC to `rfcs/done/`"* from whichever folder it is in. `check-rfcs.sh`
requires the folder and validates its `Accepted (authorized YYYY-MM-DD)` status
form; MK-056 is its first and currently only occupant.

**Evidence geometry, qualified 2026-11-03.** Task 034 established that the
nested compositor's own output scale was left at its winit default (`1.0`)
and the app's own column at niri's default 50 % preset, neither of which the
host-side float-and-resize the recipe issued could reach. So capture frames
from **tasks 022–033** are 1536×864 physical as stated, but were laid out
with **more logical space than the 1280×720 they claim** — and task 033's
were half that width again. Conclusions drawn from them about colour,
contrast, glyphs and keyboard reachability are unaffected; **conclusions
about layout fit at 1280×720 are not established by those frames**, which is
precisely how task 033's withdrawn "footer overflows" finding arose.
Captures from task 034 onward add `niri msg output winit scale` and
`maximize-column` against the nested socket, and record the **measured**
size. A re-measurement of any earlier appearance claim is a review
obligation if one is ever relied on for layout; none is today.

| Step | Status | Decision/evidence |
|---|---|---|
| M0 — Planning approval | Complete | Approved 2026-07-15; evidence: `.git-exclude/reviewed/2026-07-15-apimokka-stabilization-roadmap-m0-confirmation-review.md` |
| M1 — Repository truth | Complete | Accepted 2026-07-15; MK-051 Implemented (Unreleased); evidence: `.git-exclude/reviewed/2026-07-15-rfc-mk051-repository-truth-closure-confirmation-review.md` |
| M2 — Match-test conformance | Complete | Accepted 2026-07-16; MK-052 Implemented (Unreleased); implementation evidence: `.git-exclude/reviewed/2026-07-16-rfc-mk052-test-rule-matcher-conformance-implementation-second-rereview.md`; dependency-policy evidence: `.git-exclude/reviewed/2026-07-16-rfc-mk052-compatible-manifest-lockfile-authority-amendment-rereview.md`; closure evidence: `.git-exclude/reviewed/2026-07-16-rfc-mk052-closure-confirmation-rereview.md` |
| M3 — Integration boundary | Complete | Accepted 2026-07-23; MK-053 Implemented (Unreleased); integrated implementation evidence: `.git-exclude/reviewed/2026-07-22-rfc-mk053-integrated-implementation-review.md`; closure evidence: `.git-exclude/reviewed/2026-07-23-rfc-mk053-closure-confirmation-review.md` |
| M4 — Quality and security gates | Complete | Accepted 2026-08-01; MK-054 Implemented (Unreleased); implementation evidence: `.git-exclude/reviewed/2026-08-01-rfc-mk054-quality-and-security-gates-implementation-rereview.md`, committed `160456c`; lifecycle closure prepared by the programme architect and confirmed directly by the project owner on 2026-08-01, without the separate independent closure-confirmation session used for M1–M3 |
| M7 — Engine contract conformance | Complete | Accepted 2026-08-02; MK-055 Implemented (Unreleased), committed `fec0fbf`, closure `5534192`; checkpoint evidence: `.git-exclude/reviewed/2026-08-02-rfc-mk055-harness-checkpoint-review.md`; implementation evidence: `.git-exclude/reviewed/2026-08-02-rfc-mk055-implementation-review.md`. Lifecycle closure was prepared by the programme architect and confirmed directly by the project owner, without a separate independent closure session, as recorded for M4. |
| R1 — Blocking re-review | Complete | **CONDITIONAL GO** recorded 2026-08-02 on frozen input `5534192`; evidence: `.git-exclude/reviewed/2026-08-02-r1-blocking-architecture-re-review.md`. B1–B5 all resolved. Condition R1-1 — the canonical gate did not run integration-test targets, leaving the MK-055 conformance suite unguarded — **closed 2026-08-02**; both toolchains now run the full workspace test surface inside the gate. Evidence: `.git-exclude/reviewed/2026-08-02-r1-1-gate-integration-coverage-review.md` and `.git-exclude/reviewed/2026-08-02-r1-1-msrv-extension-review.md`. M5 implementation is unblocked. Non-blocking findings R1-2 (stale source-size baseline) and R1-3 (two conformance test files above the split threshold) carry into M5 planning. Conducted as a **self-audit** by the programme architect at the project owner's direction, with the reviewer-independence conflict recorded in the verdict; it is not an independent review. |
| M5 — Maintainable structure | Complete | Accepted 2026-08-04. MK-057 delivered in seven reviewed slices; four mandatory splits, three inline test bodies relocated, `scripts/check-source-size.sh` wired into the canonical gate, and a recorded boundary decision for all 15 flagged files. Evidence: `.git-exclude/reviewed/2026-08-04-mk057-*.md`. **Exit taken under the amended 500-ELOC clause**: four implementation files carry a recorded `split` decision that was not executed, deferred by project-owner decision on 2026-08-04 — `crates/app/src/app.rs` (3,497), `crates/app/src/app/workspace_session.rs` (1,320), `crates/app/src/shell/bottom_drawer.rs` (535), `crates/model/src/workspace_port/mapping.rs` (522). A fourth inline test body at `crates/app/src/app/workspace_session.rs:1304` is deferred with them. Each has a named boundary already analysed, so the follow-up is execution rather than design. |
| M8 — snora adoption | **Complete** | **Accepted 2026-09-04.** Capture run collaboratively: the architect drove launch, `wtype` keystrokes and screenshots; the project owner supplied the pointer clicks, which are the only actions the application cannot accept from a keyboard until M9 lands. Evidence: 14 artefacts in `.git-exclude/release-evidence/2026-08-12-m8-visual-capture/`, results in its `RESULTS.md`. **Phase 3 (A1–A7): all PASS.** Dialog card intact in all four presets. **A6 — the defect M8 exists for — is proven by comparison, not judgement**: an undimmed `high_contrast_dark` reference is pure black where the dimmed backdrop is plainly lighter; the shipped defect was black-on-black. **A8 judgement confirmed by the project owner**: the card reads correctly and the dim is not heavy — the answer snora has asked for twice and had from nobody. **Phase 2 (B1–B4): all PASS.** Stock inputs, dropdown and checkbox follow the palette in all four presets; `Dark` is the case Phase 2 existed for. Scrollbars unexercised (content fits). **Pass C measured rather than eyeballed:** backdrop RGB 153 at snora 0.28.0 versus 143 at 0.42.0 over a white page — exactly 255x(1-0.40) and 255x(1-0.44), an independent pixel-level confirmation of snora's `DIM_ALPHA` change. **Pass D closed a 2x2 that had been open since 2026-08-04:** an absolute path checked immediately after `niri msg action screenshot-window` returns is absent and present 2s later, so the write is asynchronous regardless of path type. **Half-corrected 2026-10-31:** Pass D went on to call `f7356c6`'s "requires an absolute path" *a misdiagnosis*, and that was wrong. `niri msg action screenshot-window --help` states plainly: *"The path must be absolute, otherwise an error is returned."* Both facts are true and independent — niri **does** require an absolute path, **and** the write is asynchronous. Pass D found the real cause of the missing-file symptom and then over-reached by retracting a correct constraint, which is the two-true-things-conflated error this programme has flagged in others' work three times. The asynchronous finding stands. **B2-1 FAILED and does not hold this milestone**, by project-owner decision: it was added opportunistically on 2026-08-18 to check a surface outside MK-058's scope, and every case testing Phases 1-3 passed. See the defect list below. Prior state: code-complete at 0.28.0 (`265e9b6`, `8caa826`, `2c191aa`, `b0f62a2` against baseline `cef5e32`), bumped to 0.29.0 (`5aeee57`) and 0.42.0 (`93815e7`), CI green on six legs at each. **Task 015 closed 2026-09-04** with commit 2 (`5d5388e`): `snora-widgets` dropped, `default-features = false, features = ["design"]`, CI run `33837173928` green; reviewed `.git-exclude/reviewed/2026-09-04-snora-0-42-upgrade-commit-2-review.md`. **We are the first consumer anywhere running design-without-widgets**, which produced two measurements worth keeping: the stripped binary is **byte-identical** either way (17,899,656 bytes — the linker already eliminated the crate when it was merely unused, so an unused optional dependency and a binary cost are not the same thing), and **rendered output is byte-identical** to M8's capture, so that evidence still describes the shipped build. **Near-miss recorded:** pruning the now-stale `snora-widgets` entry from `Cargo.lock` needs a bare `cargo update`, which would also carry `apimock-config`/`apimock-routing` 5.10.0 → 5.19.1 — invalidating MK-052 and MK-055 and pre-empting MK-060's deliberate 5.10.0 → 6.x decision. Run, inspected, reverted; the entry is correctly left in place. |
| M11 — apimock-rs 6.0.0 adoption | **Complete** | **Accepted 2026-09-05.** `6c12a07`; reviewed `.git-exclude/reviewed/2026-09-05-mk060-apimock-6-adoption-review.md`; CI run `33929641568` green on all six legs. **Production source changed by zero lines.** The diff is Cargo files, the test-only conformance suite, and the four oracle scripts whose `5.10.0` pins the task predicted would trip. 290 tests pass on both toolchains (203/56/27/4). **All nine MK-055 divergences re-classified against 6.0.0 and all nine persist**, none closed. **A tenth was found by execution, not by reading:** `TlsCertFile`/`TlsKeyFile` moved from `restart()` to `reload()` in apimock-config 6.0.0 (their RFC 020 — cert rotation uses the reloadable resolver), which our `map_root_setting` still classifies as `Restart`. Verified at source in both vendored crates. Caught by a pre-existing Tier 2 test failing — **the first time MK-055's executable oracle has detected an engine change on its own**, and the justification for having built it as an oracle rather than a document. **Accepted as a stricter divergence, deliberately not corrected here:** we say "restart" where "reload" would now do — never the reverse — and fixing it would land an unvalidated, user-visible behaviour change between M8's capture and M6's sessions. See the production-integration inputs below; it is owed, not settled. **The `library/` delta confirmed every MK-053 decision** — no amendment raised — while surfacing more new engine surface than MK-060's symbol-presence sizing could bound, exactly as that sizing warned. |
| M9 — Keyboard operability | **Complete** | **Accepted 2026-09-05.** `74e7f75`; reviewed `.git-exclude/reviewed/2026-09-05-task014-mk033-keyboard-palette-review.md`; CI run `33943676852` green on all six legs. MK-033's three keyboard requirements built — search field auto-focused on open, `Enter` executes the selected row, arrow-key navigation — with the command table extracted to `palette_commands.rs` following `accelerator.rs`'s precedent so `view` and `update` cannot disagree about which row is selected. The mode picker gained the same idiom, **closing MK-023's first-screen gap: a keyboard-only user can now pass the application's first screen** — and is stopped at the second. *Qualified 2026-09-17:* this row previously implied the S1 condition blocking M6's keyboard-only session was cleared. It was not: Welcome has no keyboard path, which the dev team declared in the run's own evidence and which is now **D-12**. The run's keyboard chain was steps 1–4 and 8–11, bridged by two owner pointer clicks. D-4 fixed (option 2 — the palette toggle is inert outside `AppView::Workspace`, turning a silent no-op into an honest one). 306 tests pass on both toolchains; `update` remains a pure reducer, its 486 existing call sites untouched, with the one genuine `Task` isolated in a wrapper `main.rs` alone calls. **The live `wtype` run found a defect this task's own requirement created**, and no unit test could reach: `Escape` needed two presses to close the palette. Root-caused at source — `iced_widget`'s `text_input` captures `Escape` unconditionally when focused (`text_input.rs:1235`), and `iced::keyboard::listen()` only ever sees events with `Status::Ignored`, so auto-focus made the first press invisible to the global handler. Fixed at the root by moving the subscription to `iced::event::listen_with`, which reports capture status rather than dropping captured events, and re-verified live. **Third time the live-run instruction has paid** — after task 010's three execution-only script defects and M8's four. |
| M10 — Typography and readability | **Complete** | **Accepted 2026-09-05.** `4deadc2`; reviewed `.git-exclude/reviewed/2026-09-05-task017-m10-typography-and-defects-review.md`; CI run `33963484000` green on all six legs. MK-059 implemented per its own resolutions: **102 of 152 `CAPTION` sites triaged** — 32 to the new `BODY_SMALL` with line-height, 71 to the new `LABEL` without — and **50 left at 12.0 deliberately**, which is decision 2 working as intended: it leaves M6 something real to judge rather than closing the question by assumption. Line-height applied only where it is a gain: `body` (1.4, looser than iced's silent 1.3 default) and `body_small` (1.35). `title` is a no-op at 1.3 and `heading`/`display` are tighter, so they are applied nowhere; the accessors exist, unused, with the reason recorded. `DISPLAY` stays 36.0 per resolution 1. **All four appearance defects fixed and verified live in four presets.** D-1/D-2 were one fix: `theme::dialog_style` now takes `width: 1.0` and `tokens_for(t).palette.border`, so we inherit snora's 0.34.0 contrast repair instead of overpainting it — confirmed on D-2's exact B2-1 failure case, the wizard in `high_contrast_dark`, which M8's capture recorded as having no discernible edge at all. D-3 fixed with `.style(theme::naked)` and `.width(Length::Fill)`. D-5's auto-scroll implemented in `update_and_dispatch` and verified **against the real scrollbar**, not only against index math — iced 0.14 exposes no scroll-into-view for a specific child, so it maps filtered index to relative offset and says so. `update` remains a pure reducer. `theme.rs` crossed the 500-line threshold and carries a recorded boundary decision. **A fifth defect surfaced live and is recorded as D-7.** |
| M6 — UX acceptance evidence | Implementing | MK-056 design accepted and implementation authorized by the project owner 2026-08-02, including resolution of all five review questions. Delivered as three units. **L1 cross-platform CI complete 2026-08-03**: all six legs green (Linux/macOS/Windows x stable/1.91) on run `30824280662` at commit `469e6cf`; evidence in `docs/src/development-and-gates.md`. **Preparation gate closed 2026-08-04** (`d46b1e9`, task 006) — no participant's time is now spent rediscovering a defect we already knew. **L2 landed 2026-08-04** (`22b6739`, task 008: `scripts/ux/`, inert and deliberately outside `check-release-gates.sh`), rescoped after the capability probe (`887ab1b`) and since exercised three times against the live application — the mode-picker size matrix (2026-08-04), M8's capture (2026-09-04) and M9's `wtype` run (2026-09-05), all under `.git-exclude/release-evidence/`. **Only L3 human sessions remained, and they were blocked on nothing technical** — true when written; *superseded 2026-11-04*, see the end of this row. Every milestone M6 waited on is Complete: M8, M11, M9, M10. **No defect is open above S3 (latent), and none is queued for the dev team.** **Participant recruitment is the project owner's and is the one remaining prerequisite that cannot be produced inside this repository** — the other, task 037, can be. *Qualified 2026-10-06:* this row previously called it the item "nobody can compress", which framed it as a duration. It is not — it is an unblocked prerequisite with no substitute. Two defects found after this row was written, D-13 and D-14, now also precede the sessions. **2026-11-04:** the readability-probe amendment (record the role, not only the tier) accepted; the acceptance criterion naming L2 **resolved as written** now that D-12 is closed — every wall the 2026-09-17 defect note listed was removed by MK-023; the session pack's §0 restored; **task 037 issued** for the four mandatory L2 combinations. **2026-11-07:** task 037 ran them for the first time (`1634aed`, `scripts/ux/` only — no `crates/` change): three pass, **combination 2 fails as D-29 (S1)** and **combination 4 is incomplete** against decision 7's own density wording; **task 038** issued for D-29. `scripts/ux/` is now the durable home of the capture recipe, with the capture-landed check in code and the host output mode restored and verified. **2026-11-07, authorized by the project owner:** **task 038** (the D-29 fix) and the push of the four local docs/test commits. Recruitment (task 002) is unaffected by D-29 and remains the only prerequisite this repository cannot produce; booking a session waits on D-29's fix and on task 037's two re-runs, recruiting does not. **2026-11-08:** task 038 accepted (`3ac0e20`), **D-29 closed**; the review measured the fix independently, verified the new guard fails on the pre-fix code, and isolated the ring in the evidence frames by decoding and diffing them. D-30 (S2) opened from that review and task 039 issued; neither blocks this row. **What M6 now waits on: recruitment (owner) and task 037's combination-2 re-run plus the 880×700 editor surface.** **2026-11-08:** task 039 accepted, D-30 closed; **no defect above S3 is open that touches M6's surfaces.** The review found the capture rig's `wgpu` break is a host kernel upgrade (module tree of the running kernel replaced at 09:14), not a rig defect — a reboot clears it, and only combination 2's re-run depends on it. **2026-11-08, round 2:** §9.2 and §9.3 accepted; **D-31 (S1) and D-32 (S2) opened** from the 880×700 editor captures and task 040 issued. M6's path is now three items: task 040 (blocks booking), task 037 §9.1 (blocked on a host reboot), and recruitment (owner, unblocked). **2026-11-08, task 040 accepted:** D-31 and D-32 closed; D-33 (S1) and D-34 (S3) opened from its row walk; task 041 issued. M6's path is unchanged in shape — one S1 fix (task 041), task 037 §9.1 (now unblocked by the reboot), and recruitment (owner). **2026-11-08, task 041 accepted:** D-33 and D-34 closed, D-35 (S3, latent) recorded. The defect queue is clear of anything that blocks a session; what remains is MK-056's own criterion — *"L2 recorded pass for every mandatory combination"* — which combination 2 still lacks, and recruitment. **2026-11-08, §9.1 accepted — L2 is complete.** Four mandatory combinations, four recorded passes; task 037 closes after four rounds that produced six harness repairs and six defects (D-29, D-30, D-31, D-32, D-33, D-36 — four of them S1), none of which had ever been seen because none of the four combinations had ever been run. **Nothing in this repository now blocks a session; the one open prerequisite is recruitment.** **2026-11-09:** task 042 accepted, **D-36 closed** — the last of the six defects the L2 preparation found. Engineering has nothing outstanding on this row. |
| task 021 — appearance remediation | **Complete** | **Accepted 2026-10-31** (cycle C1). D-13 and D-14 closed; AA asserted in all four presets; one severity-glyph source in `crates/model`; captured by task 022 with no owner clicks. |
| task 036 — banner contrast and labels | **Complete** | **Accepted 2026-11-04** in two rounds (`33505c7`, `1248793`). **D-21, D-25, D-27 closed**; the banner's every colour measured 5.43 / 10.63 / 8.42 / 14.85 in all four presets, with a census test over `banner_style`'s own call sites so a sixth user cannot appear unguarded. Round 1's own test passed while the surface still failed — the lesson recorded in D-21's closure. Reviews: `.git-exclude/reviewed/2026-11-04-task036-d21-d25-d27-review.md`, `…-round2-review.md`. |
| M12 — Keyboard path through the primary scenarios | **Complete** | **Accepted 2026-11-03** (cycle C2). MK-023's external design accepted 2026-10-31 and implemented in **ten reviewed slices** (`dbf947c`, `926a4fc`, `cc56256`, `4ba6552`, `556102b`, `1258ce9`, `0af9e09`, `7df87ad`, `83b5ffc`, `9d405e1`); **MK-023 moved to `done/`** as `Implemented (Unreleased)`. **D-6, D-12, D-15, D-16, D-17, D-18, D-19, D-20, D-22, D-23, D-26 closed**, and D-24's confirmation half. All six primary scenarios captured keyboard-only with zero pointer events, every control in the audit inventory reachable or recorded with the reason it is not, and the census held by a test. Four defects were found by capturing rather than reasoning (D-18, D-20, the slice-9 `Enter` precedence bug, D-25's second instance) and one claimed defect was withdrawn when the geometry was measured. Reviews: `.git-exclude/reviewed/2026-10-31-task025-and-026-review.md` through `2026-11-03-task035-slice10-review.md`. |
| R2 — Integration readiness | Not started | — |

## Defect register

Defects found by executing surfaces nobody had run — M8's capture (2026-09-04),
M9's live `wtype` run and M10's visual pass (2026-09-05). **None is a regression
from the milestone that found it**; every one is a pre-existing surface that had
never been exercised. Recorded here rather than folded silently into another
milestone.

D-9, D-10 and D-11 arrived differently — by reading source while working on a
neighbouring change, not by executing anything. Both routes are kept in one
register: what matters to M6 is that a participant would meet the defect, not
how we came to know about it.

### Open

| # | Defect | Severity | Disposition |
|---|---|---|---|
| **D-54** | **A complete recovery-action path that no production code produces, with its two translations.** `FriendlyProblem.action_label` is rendered (`shell/view.rs:273`), is a conditional region stop (`regions.rs:1082`), `Message::ProblemAction` is handled (`app.rs:720`), and `Key::ErrorActionRetry` / `Key::ErrorActionOpenSettings` are translated in both locales — and the only constructors that set a label (`port_in_use`, `save_failed`, `trace_disconnected`) are used **only by tests**. MK-039 §2 specifies this path (*"Open Settings"* for a port conflict). Separately, `Message::ProblemAction` switches to Settings unconditionally, so a *Retry* label would open Settings. **`FieldErrorKind::WrongJsonType` has no producer anywhere** and belongs to the same family. **Found 2026-12-06** writing MK-065. Pre-existing. | **S3** — the D-8 and D-45 shape: no user is harmed, the record is wrong. | **After M6**, with D-45, and the same decision in both cases: build it or delete it, and if deleted then delete the keys too, as D-8 did. **Explicitly out of scope for MK-065's tasks**, which are told not to tidy the keys. **Decided 2026-12-20: neither build nor delete — keep it and say what it is. Task 074.** The three constructors that set a recovery label (`port_in_use`, `save_failed`, `trace_disconnected`) describe conditions **this application cannot produce by design** — no server, no file, no trace transport — so they are the integration surface, not dead code, and `FieldErrorKind::WrongJsonType` is the same. **This is not the D-8 shape and the row was wrong to say so.** What *is* a defect today is `Message::ProblemAction` switching to Settings whatever the label says, so a *Retry* button would open Settings; the target moves onto the problem. The keys stay. **Closed 2026-12-20 by task 074** (same commit): the target moved onto the problem, so a *Retry* no longer opens Settings; the keys, the constructors and `WrongJsonType` stay, each recorded as the integration surface it is. **Two corrections from the team:** the keys were *not* reached by any rendered path — the button drew the model's English string, so a Japanese user met "Retry"; and `trace_disconnected` sets no label, `helper_failed` does. Both were my errors, repeated in this row. |
| **D-55** | **A composed string keeps the language it was composed in when the locale changes.** `Message::ChangeLocale` sets `self.locale` and nothing else (`app.rs:799-801`), while `notice` and `last_problem` hold resolved `String`s. Invisible today only because the problem banner is English in both locales; **task 055 makes it visible there**, and it is already true of the notice channel (`self.notice = Some(self.t(Key::FallbackSavedHint)…)`, accepted at task 054's review). **Live since task 055 (2026-12-07)**, which put real Japanese in the banner: before it, the staleness existed but every banner was English in both locales, so nothing could be seen. **Registered 2026-12-06** by MK-065 §5, which chose composition-time resolution deliberately and predicted exactly this: the render-time cure means an app-side descriptor of ~17 situations replacing `last_problem` at eight sites, because `FriendlyProblem` lives in `apimokka-model` and MK-039 §2 put it there to keep it free of UI dependencies. | **S3** — one stale sentence until it is replaced or dismissed, in a session where the locale is set once at the start. | **After M6.** One cure covers both channels: a resolvable descriptor rendered through `app.t(…)`, as `HistoryEntry::banner_key` already does for the undo banner. Only if the owner wants it — the alternative is to accept it and say so in MK-065. |
| **D-56** | **The rule editor offers PATCH, a method the pinned engine refuses.** `regions::HTTP_METHODS` (`regions.rs:617`) carries five methods and the editor's group draws all of them (D-31 deliberately wraps the row so none is clipped), while `map_rule_match` (`mapping.rs:96`) accepts four. **Probed against the real engine** at task 056's review, bypassing our mapping: `apimock_config` answers `InvalidPayload { reason: "unsupported HTTP method `PATCH` — supported: GET, POST, PUT, DELETE" }` — so our mapping matches the engine word for word and the picker is the wider side. **Not new, and not simply a mistake:** MK-052 decided that *"the model retains unavailable choices so existing rule editing data is not destroyed"*, which is why the constant has five entries and why Test Rule keeps PATCH as a legitimate **request** method (a client may send it; no rule can match it; the mock falls through). Two meanings sit under one constant and only the editor's is wrong. Found by the dev team at task 056. | **S3** — the control is enabled and fails, which MK-039 §4 forbids for a primary action; but nothing is lost, the draft is kept, and **task 056 made the refusal legible**: *"Method must be GET, POST, PUT or DELETE, or empty for any method."* in place of `method: InvalidMethod`. | **After M6**, and **deliberately not in task 057**. Deleting the choice is the wrong fix — a workspace file may already configure PATCH, and MK-052 keeps such a rule's own method displayable rather than silently rewritten. The right shape is the one Test Rule already uses: the choice stays, drawn as unavailable, with the reason said — appearance work and a new key, which M8's pass can carry. **2026-12-15:** snora 0.73 repaints its own disabled controls to a stated vocabulary — *filled means on, empty means off, a slash means unavailable*, labels at ≥4.5:1, a "not allowed" pointer — so if C7 lands ≥0.73 first, this fix borrows that vocabulary instead of inventing a second one. **And the mechanism is now settled, by snora's answer the same day (their RFC-150 R-7): the reason is the application's to say, in **text beside the control** — never a tooltip or a hint on the option, because arrow keys skip an unavailable option, so a reason attached to it cannot be reached by keyboard, and a hover-only reason excludes keyboard users. **This needs no upgrade**: the pattern works with the iced controls we draw, so the fix is one line beside the method group naming the four the engine accepts, plus whatever 0.73's vocabulary gives us if C7 lands first. Their 0.74 RFC-151 goes further — a control that *stays enabled and says what is missing when it is used* is preferred to a disabled one — which is what **task 056 already made this field do**, so the remaining gap is guidance *before* the click, not the refusal itself. Severity unchanged, schedule unchanged (after M6, and M6 will say whether anyone reaches for PATCH); only the design is cheaper and no longer ours to invent. Also a **session observation point**: if a participant reaches for PATCH, M6 will say so, and the fix can be shaped by what they do. |
| **D-57** | **A source-text census read its own source with a Unix assumption, and took Windows CI down with it for two weeks.** `app/headless_unapplied.rs:274` does `include_str!("../app.rs")` then `find("\n}\n").unwrap()`; a Windows checkout holds CRLF, so the find is `None` and the census panics — `559 passed; 1 failed` on `windows-latest` for both stable and 1.91, while Linux and macOS pass. The product is not implicated: this is test code reading test-adjacent source. Introduced by task 054 (`68f77c6`, 2026-12-05) and red on every run since `f033cd1`. `rejection_text_tests.rs:242` carries the same assumption and survives it by luck. **Severity: it hid the only evidence we have that the workspace builds and its logic holds on Windows** — MK-056 defines a platform as supported when L1 passes on it, so for two weeks apimokka had no Windows support by its own definition. **Fix: task 058** — a root `.gitattributes` (`* text=auto eol=lf`), normalization at the two newline-matching censuses, and an `.expect()` that names the cause. **Closed 2026-12-19 by task 058** (`41b3813`): a root `.gitattributes` (`* text=auto eol=lf`), normalisation at both newline-matching censuses, and an `.expect()` that names the cause. **CI run `50406114787` is green on all six legs — the first green run since `9d0e951` on 2026-12-05**, twenty-six red runs in between. Verified independently before the push: a clone with `core.autocrlf=true` yields LF at the fix and **CRLF (4963 lines) at `29640f0`**, which reproduces the Windows panic at `headless_unapplied.rs:274:68` on Linux; the fixed tree converted to CRLF passes 560/560; `git ls-files --eol` shows every tracked file already `i/lf` and no binaries at all, so the attributes file renormalises nothing today. Review: `.git-exclude/reviewed/2026-12-19-task058-review.md`. |
| **D-58** | **The application cannot be given a window size at launch, so every way of getting one either breaks the project's own GUI rule or works around it.** `crates/app/src/main.rs` is twenty-one lines and calls `iced::application(...).run()` with no `.window_size(...)`, no argument and no setting. The GUI rules file says to give a desktop app a fixed size **"at launch — through the app's own window-size setting"**; having none, L2 captures use a nested compositor sized in its own config (MK-056 decision 3, which is sound) and the owner's run sheet §4b resizes the running window afterwards (which the same rules file warns against on a shared desktop). **Found 2026-12-19** while reading the rules before the snora capture pass. Not urgent and not a defect a user meets; the fix is one line in `main.rs` plus a decision about what the default should be, which is why it is registered rather than quietly patched. |
| **D-59** | **The wizard collects a trace queue size and drops it on Create.** `screens/wizard.rs:260` types into `WizardState::queue_size`; `create_workspace_from_wizard` never reads it, and no workspace seed carries it. **The same silent discard D-47 just closed for the port**, found by the dev team while stopping on task 061's queue-size condition and confirmed by me in source. | **S3** — nothing typed elsewhere is lost and the value has no meaning downstream; the defect is that the interface asks for it at all. | **Task 062, now**, with D-42's second half: a new workspace cannot carry a value the model has no place for, so the field and its message go. **Closed 2026-12-19 by task 062** (`10eb9ee`): the field, its message, its state and `WizardField::QueueSize` are gone, with a fifth dead key (`WizardQueueSize`) the dev team found. |
| **D-60** | **After task 062 the wizard's Trace section is one checkbox nobody can set.** `screens/wizard.rs` draws `checkbox(true)` with no `on_toggle` (`WizardField::TraceEnable`, task 031's recorded "disabled checkbox"), and `create_workspace_from_wizard` reads nothing from it, so the section asks a question whose answer is both fixed and ignored. **Raised by the dev team as a hand-up in task 062 rather than fixed out of scope**, and confirmed by me. | **S3** — the value is not lost, it is never collected; the defect is the asking. Distinct from D-42's queue size in one way that matters: `RootSettings.trace_enabled` **is** consumed, seeding `PrototypeState.trace.enabled`, so wiring it was genuinely available. | **Task 063, now.** Decided against wiring: everything the wizard collects is in Settings a moment later, where that checkbox is already live, and first boot — two observations in the whole programme — should ask the fewest questions it can. The section goes. **Closed 2026-12-19 by task 063** (`12e3c5d`): the section, `WizardField::TraceToggle` and `TraceEnable`, and three more keys are gone; `section_open` is two. **But see D-62** — the premise that Settings' checkbox is observably live was false, and that half of the reasoning is withdrawn. |
| **D-61** | **The wizard asks where the workspace goes and then shows a different place.** `WizardSetFolder` writes `wizard.folder`; nothing reads it; the fixtures hard-code `meta.path = ~/{name}/apimock.toml` — and that path is **displayed** in the workspace menu's current row (`workspace_menu.rs:59`). Type `/srv/mocks` and the application shows `~/my-mock/apimock.toml` afterwards. **Correction, 2026-12-19:** this row first said the Dashboard shows it too (`dashboard.rs:76`) and that was **my error** — `dashboard_filtered_workspaces` reads the fixed `mock::recent_workspaces()` fixtures, so a created workspace never appears there at all. The dev team caught it in task 064. One screen, not two. **Raised as a hand-up in task 063**, confirmed here. | **S2** — the interface answers with a value the user did not give, as in D-47, and unlike D-47 there is **no screen anywhere that lets them correct it**. Not S1: the mockup opens no files, so nothing on disk is touched or lost. | **Task 064, now.** Decided to **wire it**, not drop it — unlike the trace checkbox this answer has no other home in the interface, and R2 needs it. No validation: we open no files, so the application must not claim a folder exists. **Closed 2026-12-19 by task 064** (`28469e7`): `wizard_config_path` joins the typed folder as text with exactly one separator — no `~` expansion, no `..` folding, no existence check — applied once after the seed so the three starters cannot disagree, with an empty field keeping the default. Accepted after two further mutations of mine, both red. Review: `.git-exclude/reviewed/2026-12-19-task064-review.md`. |
| **D-62** | **Settings' trace checkbox changes nothing but itself.** `prototype.trace.enabled` is written (`app.rs:1838`) and read back by the checkbox (`settings.rs:379`); nothing else reads it, and `screens/trace.rs` never consults it — the events come from `mock::sample_trace_events()` either way. **Found by the dev team's audit in task 064**, and it **contradicts my own task 063**, which removed the wizard's duplicate partly on the claim that the Settings control was live and observable. It is not; the removal stands on the flow argument alone. | **S3** — nothing is lost, and nothing operational depends on it; a participant who turns trace off and then watches events arrive meets a contradiction. | **Open**, C8's appearance tail: the fix is to have the Trace screen honour the flag (an empty state, not a hidden tab), which makes the control true rather than removing it. **Specified 2026-12-20 as task 076, and my own sketch in this row was wrong.** "An empty state, not a hidden tab" was written without reading the screen: **turning recording off stops new events, it does not erase what was already observed**, so hiding or emptying a list of real past matches would be a second falsehood on top of the first. The events stay listed under a strip saying recording is off; a *new* empty state covers the no-events case, because `Key::TraceEmptyMessage` ("Trigger your app or curl…") is advice to make a request that will not be recorded. The rule editor's "Recent trace activity" footer has the same defect and the same cure. `matched_by_latest_trace` is left alone — a past match stays true. **Closed 2026-12-20 by task 076** (`f2f569c`): the three cases built as specified, three new keys in both locales, and a **wording test** of their own invention that fails if any of the strings promises an outcome or omits where the switch is — item 6 turned from an instruction into a property. The review found the same defect still live one row above the new strip: **D-69**. |
| **D-63** | **~~A fallback file's status reads as saved and reaches nothing that outlives the session.~~ Withdrawn as a defect 2026-12-20 by the architect, who wrote it. What is true: the port cannot express a fallback edit of any kind.** The row implied the status was orphaned while its content was not. **It is not: `FileNodeView` carries `name`, `path`, `kind`, `route_hint` and no body**, `EditIntent` has variants for rule sets, rules, respond, root settings and header conditions and **none for a fallback file**, and the app models content and status symmetrically throughout — draft, saved, dirty (`is_fallback_dirty`), commit, undo (`status_before`), discard (`discard_all_changes` restores both) and the global save's own fallback leg. So the whole fallback editor is app-side, by the same boundary that gives this application no file I/O, and "saved" means what it means everywhere else here: committed to the session's saved state. | **S4, regraded from my S2.** The S2 read "the application tells the user something was saved that was not" — true of every Save in this application, which we accepted deliberately, and not a property of this control. **Both options the row offered were wrong**: carrying only the status into `WorkspaceSnapshot` would make a status more persistent than the content it describes, and removing the control would delete a designed part of the editor for a reason that applies to all of it. | **Task 078**, the D-54 treatment: write the boundary down where a reader meets it and name what R2 must carry — `EditIntent` variants and a body on the file view, together or not at all. **No behaviour changes.** **Closed 2026-12-20 by task 078** (`8b4da0b`), comments and prose only — +37/−3, no code line changed, verified by filtering the diff. The dev team **re-read the call sites rather than rely on their own audit** and confirmed the symmetry: the one textual difference, the no-saved-entry default (non-blank draft for content, differs from `200 OK` for status), is one rule in each type's own terms. The boundary is now written where a reader passes: the four maps, MK-053 §7, MK-063. |
| **D-64** | **The window sets no application id.** `main.rs` calls `iced::application(..).run()` with no window settings, so `window::settings::linux::PlatformSpecific::application_id` is `String::default()` — empty — and `iced_winit` passes that straight to winit's `with_name` on both Wayland and X11 (`conversion.rs:150-160`). iced's own doc says to match the basename of the `.desktop` file. A Wayland compositor therefore cannot match our window to any desktop entry. **Found 2026-12-19 while reviewing the owner's Flatpak manifest.** | **S3** — nothing is lost and no claim is false; the application appears in the bar and the switcher without its name or icon, on every Wayland desktop, which is most of them. | **Task 067, in C4** — with the id declared once and the desktop file's basename asserted against it at compile time, so a rename of either breaks the build. **Closed 2026-12-19 by task 067** (`248080e`): `app_id.rs` declares it once, `main.rs` sets it through `window::Settings` on Linux, and `include_str!` ties the two packaging files' names and contents to it in the compiler. Verified live in a nested niri — and the rig picks windows by pid, never by app_id, so it could not have been faked. Review: `.git-exclude/reviewed/2026-12-19-task067-review.md`. |
| **D-65** | **Test Rule says it cannot verify five operator cases the pinned engine has always supported.** MK-052 records URL `EndsWith`, header `EndsWith`/`Regex`/`Exists`/`Absent` and body `Regex` as unsupported; at **6.0.0, our own pin**, `RuleOp::EndsWith`, `RuleOp::Regex`, `HeaderOperator::{Exists, Absent}` and a real `regex::Regex` body match all exist, and `rule_op.rs` and `header_operator.rs` are **byte-identical to 6.4.0** — verified in the registry by me, after task 065 found it. MK-052's list was true at **5.10.0** and went stale at **5.11.0**; MK-060's re-pin could not see it, because `match_test/engine.rs` refuses before the engine is called. | **S2** — the application makes a false statement about its own capability, in both locales, on a screen the M6 sittings exercise. Not S1: nothing is lost and no wrong answer is given — it declines to answer. | **Task 069, in C4**, after the bump and the PATCH sentences. **Not a tag blocker**: it widens what we verify rather than correcting a falsehood, and MK-052's own clause — support expands when the primitive is in an adopted artifact and its matrix is reviewed — is now met. **Closed 2026-12-19 by task 069** (`f7801a9`): all six cases map to the engine's own variants, headers now go through the engine's `Headers::is_match` so `Exists`/`Absent` are its `contains_key`, and **`UnsupportedReason` is down to one variant** — a regression to refusing an operator can no longer be written. MK-052 amended with its history kept; one dead key removed. Twelve mutations, all red. Review: `.git-exclude/reviewed/2026-12-19-tasks066-068-069-review.md`. |
| **D-66** | **Format JSON's key order is decided by another crate's manifest.** `apimock-routing` 6.4.0 declares `serde_json` with `preserve_order` (6.0.0 does not), and Cargo unifies features across the build, so the Fallback editor's **Format JSON** stops sorting keys at the bump: `{"b":1,"a":{..}}` comes back sorted today and as typed after. **No test pins it and no migration guide mentions it**; found by task 065 §5. | **S3** — visible, and the new behaviour is the better one; the defect is that it is not ours to decide and nothing would notice it flipping back. | **Task 066**: declare `preserve_order` on our own dependency and pin it with a test. Re-ordering a user's keys is a silent edit of their data, and the engine's own 6.2 principle is *what you put in is what comes out*. **Closed 2026-12-19 by task 066** (`7a49c2d`): `preserve_order` is declared on our own `serde_json` (`Cargo.toml:31`) and pinned by a named test. Their mutation table proves the point — the test can only go red on the **old** lock, because on 6.4.0 the engine's own feature hides a missing declaration of ours. Review: `.git-exclude/reviewed/2026-12-19-tasks066-068-069-review.md`. |
| **D-67** | **Test Rule matches the typed URL path verbatim; the server decodes and normalises first.** From 6.2.0 `apimock-server` applies `percent_decode_url_path` then `normalize_url_path` before matching (the engine states the order is security-critical). A rule `url_path equal "/my file"` against a typed `/my%20file` is **NoMatch** in Test Rule and a match on the server. Found by task 065. | **S3** — nothing we say is untrue, and the gap is a false *negative* in a test tool, not a wrong answer in the product; but Test Rule's whole purpose is to say what the server would do. | **Open, after the 0.11.0 tag.** If taken, both steps come from the engine's own functions in the engine's order — never a copy of the semantics. **Specified 2026-12-20 as task 079, and the row was missing half of it.** The engine normalises the **rule's own path at load** too (`rule.rs:82`, `value_with_prefix = normalize_url_path(value, prefix)`), so we compare a prepared request against an unprepared rule — a rule written `health` or `/health/` also behaves differently here than on the server. And **`UrlPath::is_match` is not uniform**: `Contains` matches the **raw** configured value, every other operator the normalised one. The cure is therefore not two function calls but **building the engine's own `pub` `UrlPath` and calling its `is_match`**, so the per-operator split comes from the engine and stays right when the engine changes it. `url_path_with_prefix` is behind a private `mod util`, but `normalize_url_path` is public, so nothing needs copying. **Closed 2026-12-20 by task 079** (`ba67e07`): the engine's `percent_decode_url_path` then `normalize_url_path` for the request, `normalize_url_path` for the configured value, and the engine's own `UrlPath::is_match` so the `Contains`-reads-raw split is never ours. An old assertion pinning the **false** answer (`ends-with "end"` vs `the-end` → Matched) was corrected, not bent, and the right answer pinned deliberately. **One mutation of mine survived their seven tests** — decoding the configured value too, which would wrongly match a rule written `/my%20file` — so I added that test myself (`d8017eb`). Their report of the missing prefix is **D-71**. |
| **D-68** | **A keyboard shortcut written in `theme::muted` on a primary-blue button fill: measured 1.36:1.** The Undo banner's button has carried `text(accelerator::display(Accelerator::Undo)).color(theme::muted(..))` on a filled button since before task 073 (`shell/view.rs:334-336`), and task 073's Redo button copied the shape I told it to copy (`:384`). Sampled from the task 073 capture: fill `#1D4ED8`, shortcut `#6A717E` — **1.36:1**, against AA's 4.5:1 for text and 3:1 for non-text UI. The label itself is `#F4F6F8` at 6.19:1 and is fine. **Found by the dev team in task 073**, captured, reported rather than quietly fixed, and left for me to grade; measured at review. | **S2** — a user who cannot reach redo with a pointer (D-45) is told the keyboard answer in a colour that cannot be read. The two defects were the same user's dead end. **Why no test saw it:** `muted_text_meets_aa_on_every_muted_surface_in_all_presets` walks `muted_surfaces`, **five container styles**; a button fill is not a container, so the one place muted text sits on a saturated fill is the one place the AA assertion is blind. | **Before M6 — task 075.** The fix is our own rule from task 036: *on a surface with one guaranteed colour, reuse that colour; never dim it or invent a second pairing.* The shortcut takes the label's white on both buttons, and `muted_surfaces` grows to cover text on a filled control so the assertion can see it. Neither banner is in the six default frames, so no baseline moves. **Closed 2026-12-20 by task 075** (`4ce1486`): `theme::on_primary` on both shortcuts — **6.70:1**, sampled from the pixels of all four banner captures — a sibling fixture measuring text on a filled control in four presets × three states, a per-site check, and a source scan forbidding `theme::muted` inside any filled button. **The defect was worse than I graded it**: the old pairing measures 1.24 / 1.11 / **1.02**:1 in dark, hc_light and hc_dark — the high-contrast presets were the worst place to be. `dialog_style` carries muted text outside the five measured surfaces and passes at 4.93:1 — measured, recorded, not scheduled. |
| **D-69** | **`trace_paused` changes nothing but its own label — D-62 again, in the screen D-62 was just fixed in.** Written at `app.rs:1539`, initialised at `:614`, and read by exactly one site: the Pause button's own caption (`screens/trace.rs:76`). No list, filter or stream consults it. **Found by the architect at task 076's review**, in the team's own capture: the Pause button sits one row above the new strip, so with recording off the screen offers to pause a stream it has just said is not running. | **S3**, but it is **M6-facing**: a participant will press it, see *Pause* become *Resume*, and conclude it worked. The same contradiction D-62 was raised for. | **Before M6 — task 077**, with D-70. Pause's live meaning arrives with integration, so the cure is not to delete it: with recording off it cannot be offered, and what it means when recording is on must be written down where a reader meets it. |
| **D-70** | **The recording-off strip is pill-shaped on a page of square-cornered cards.** It reuses `chip_style`, whose radius is made for a short chip, and spans the list's full width; the event cards beneath it have a far smaller radius. **Raised by the dev team themselves** at task 076's review as the one visual choice they made without a precedent, and confirmed by the architect in the frames. | **S4** — cosmetic, and it reads perfectly well; it is simply not of a piece with the page. | **Before M6 — task 077**, folded in with D-69 so the Trace screen is captured once rather than twice. |
| **D-71** | **No rule-set prefix anywhere in the model, so a workspace that sets one is mis-modelled twice.** apimock-routing merges `prefix.url_path_prefix` into every rule's path at load (`normalize_url_path(value, prefix)`), and neither `RuleSetView` nor `RootSettings` has a field for it. **Reported by the dev team at task 079**, where they passed `None` and added no field, as instructed. | **S3** — nothing is untrue for a workspace without a prefix, which is every fixture we have; for one with a prefix, **Test Rule and the rule editor are both wrong**, and the editor silently drops a setting on a round trip. | **R2-facing, with D-63's port gaps.** Not a mockup patch: the field has to arrive in the snapshot, the editor and `EditIntent` together, or a prefix shown in one place and absent from another is worse than none. |
| **D-72** | **The dashboard shows a pin the user cannot press.** `mock::recent.rs` marks `shop-api-mock` `pinned: true`, `dashboard.rs:128` draws **📌** for it, `Message::DashPinToggle(String)` has an **empty handler and no sender anywhere**, and `Key::DashPinToggle` ("Pin workspace" / 「ピン留め」) is translated in both locales and drawn by nobody. MK-025 specifies a per-row toggle **and** a Pinned section; neither exists. **Found in the task-064 audit, folded into "the dead-path task" in the C8 row — and then missed by tasks 073 and 074. My oversight**, caught 2026-12-20 while clearing the queue. | **S3**, and the worst member of the D-62 / D-69 family: the others offer an inert control, this one **displays a state as though the user had chosen it** and gives them no way to change it. M6 participants meet the dashboard first. | **Task 080: build the toggle, not the section.** A pin is one app-side set, the shape of the trace flag; grouping three rows under two headings buys a participant nothing, so **MK-025 is amended** instead. Session-scoped, citing D-63's boundary. **No default frame moves** — `00-launch` is the mode picker, not the dashboard. |
| **D-47** | **The New-workspace wizard replaces a port it cannot parse with 8080 and reports success.** `app.rs:3800`: `self.wizard.port.trim().parse::<u16>().unwrap_or(8080)`. Probed: `80x` and `70000` both create the workspace on **8080**, with `last_problem` **None** and the notice *"Workspace … created."* **Found by the dev team in task 048 §4**; confirmed at review in source and by probe. | **S2** — the application confirms success for a value the user did not give. Not S1: the substituted port is immediately visible and editable on Settings, nothing typed over a session is lost, and the flow runs once per workspace. | **After M6**, with D-42 — the same family as *a disabled control with no explanation*. Either refuse to create and say why, as the Settings port field does, or state the substitution in the notice. The wizard's queue size is never parsed at all and belongs in the same pass. **Closed 2026-12-19 by task 061** (`ace5293`): there is no fallback port anywhere in the wizard's path; an unreadable port refuses, opens the Server section and stands the port's own recorded sentence under the field, cleared by the next keystroke. The refusal precedes the discard prompt, and `create_workspace_from_wizard` re-checks so the confirm route cannot substitute either. Accepted after six mutations, all red, including a hard-coded *correct* key (the census catches the coupling, not the string). Review: `.git-exclude/reviewed/2026-12-19-task061-review.md`. |
| **D-35** | **The top bar has the least slack in the application, and a workspace name can push its buttons off the edge.** Measured by task 041's bounded audit at 880×700: ~120–130 logical px spare in both locales, and the third button (Reload/Restart, shown when a restart is pending) costs ~75–85 of it, leaving ~40. Workspace names are user text drawn without truncation, so a long one consumes that margin and pushes *Save all* / *Stop server* off the right edge. **Latent — found by reading and measuring, not by execution**, which the register has carried before (D-9, D-10 and D-11 arrived the same way). | **S3** — unobserved, no participant will meet it with the mock's own short names, and nothing is lost when it happens. | After M6, with D-24 and D-28. The measurement is recorded here so it is not re-derived; whoever fixes it should capture a long name first rather than trusting the arithmetic. |
| **D-24** | **The save-diff drawer's `Discard` discards less than the drawer lists** (and was unconfirmed until slice 9). `widgets::ghost_btn(…, Message::DiscardChanges)` runs `discard_all_changes()` immediately — while **`ConfirmAction::DiscardChanges` exists, is handled in both the `ConfirmRequest` and `ConfirmProceed` arms, owns two i18n keys, and is dispatched by nothing**: a confirmation was designed for this exact action and is dead. Separately, `save_diff_total`/`save_diff_content` count and list dirty **rule sets** and dirty **fallback files**, but `discard_all_changes` iterates `fallback_drafts` only, so a dirty rule set listed in the drawer survives the button beneath it. Slice 8's own capture shows the one dirty item as `main.toml`, a rule set. Found 2026-11-03 reviewing slice 8, while checking the activation message it gave a keyboard route to. Pre-existing. | **S2** — the user completes, with a wrong mental model; the edits lost are not recoverable (`discard_all_changes` records no history entry). | **Confirmation half closed** by slice 9 (`83b5ffc`) — both the drawer's button and `DrawerField::Discard`'s own `activation_message` now dispatch `ConfirmRequest(ConfirmAction::DiscardChanges)`, so the confirmation that already existed is finally used. **The scope half stays open and is the owner's**: the dialog now says *"Discard unsaved changes? Edits will be lost."* for an action that still reverts fallback drafts only, which makes the mismatch more visible rather than less. Originally scheduled as: **confirmation half in MK-023 slice 9** — route it through `ConfirmRequest(ConfirmAction::DiscardChanges)`; the strings are already written. **The scope half is a product decision for the owner**: either discard what the drawer lists, or relabel the control to what it does. **The scope half is decided, 2026-12-19, by me rather than escalated** — the owner's standing instruction is that we resolve what we can between us, and the decision became cheap once I read the port: `MemoryWorkspace` **already keeps** `saved_root` and `saved_rule_sets` (`memory.rs:26-27`), maintained by `mark_saved`, so a faithful revert needs no new bookkeeping. **Task 070**: the button discards what the list above it says. One caveat carried into the task — `SavedRule` holds content and not the rule's `NodeId`, so without that the revert would renumber rules, which would be worse than the defect. **Closed 2026-12-19 by task 070** (`a183a43`): `revert_unsaved` on the port restores root settings and rule sets from the baselines it already kept — a rule added since the save disappears, a deleted one returns **with its original id and its conditions' ids**, an edited one keeps its id — and `discard_all_changes` calls it before the fallback revert, with the history cleared so no `Undo` can resurrect a ghost. The drawer's list goes to zero, which is the case this row was opened on. Nine mutations, all red. Review: `.git-exclude/reviewed/2026-12-19-tasks070-071-review.md`. |
| **D-38** | **Three literal content defects in `crates/i18n/src/en.rs`, one of them a class that was already fixed elsewhere.** (a) `Key::HintBodyPath` and `Key::HintUrlOp` each hold a **14-space run** mid-sentence (`"…items.0.sku).              Not JSONPath…"`), invisible only where the gap falls on a line wrap; (b) `Key::SettingsPaletteShortcut` holds a **double space** before its chord; (c) the same key shows **`⌘K` on every platform** — the macOS-chord class found and fixed once at `shell/view.rs:196` (`text(" ⌘Z")` beside Undo) and **never swept**, so a Linux user is again shown a key their keyboard lacks. Found by task 044's facilitator in the frames (N1, N9) and confirmed by the architect in source. | **S3** — cosmetic, nothing is lost, and no flow is blocked. | After M6, with D-24 and D-35. One small content task; every locale moves together. **And a habit worth keeping from how (c) arose: when a fix lands at the site a handoff named, grep the class.** |
| **D-42** | **Two Settings fields look like fields and can never be typed into.** `screens/settings.rs:342` (log file) and `:379` (trace queue size) build `text_input` with no `.on_input`. iced gives them `Status::Disabled` and `theme::text_input_style` mutes border and value, so they are visibly disabled — with **no reason given** — and both are region-cursor stops, so a keyboard user is carried to a field that can never accept a keystroke. **Reported as an observation by the dev team in task 046 §3**, confirmed in source at review. | **S3** — nothing is lost; the defect is the silence. The same shape as MK-038's greyed *Revert*: a disabled control with no explanation reads as *"this works, just not now."* | **After M6.** Either say why they are read-only in the mockup, or render them as values rather than as fields. **Half closed 2026-12-19 by task 061**: the log file now takes typing through the machinery the model already had (draft, `update_root_setting(LogFile)`, an undo arm that was missing, draft resync, and the unapplied report), and a refused path stays typed while the save names it. **The queue-size half is decided, not deferred:** verified that `WorkspaceRootKey` has no trace key, the engine's `RootSettingKey` has none either, and `trace.queue_size` is read once, to render it — so **it stops being a field** and becomes a labelled value, out of the region cursor. Task 062. |
| **D-45** | **MK-045 draws a redo banner that was never built, and its key is translated in both locales and used by nothing.** The RFC's *Feedback banner* section shows `Redo available  [Redo ⌘⇧Z] [✕]` for the case where a redo exists and an undo does not; `ActiveBanner` has no redo variant and `Key::UndoRedoAvailable` has no use outside `i18n`. **Found by the dev team in task 047** while walking all three banners; confirmed at review by grep across `crates/`. | **S2, raised 2026-12-20 — the S3 was mine and it was wrong.** I graded it "no user is harmed" without checking what the tree offers a pointer. The Undo banner is the **only clickable undo** (`shell/view.rs:327`); **redo has no button anywhere**, only the accelerator and the palette row; and the **palette has no visible opener** — every sender of `ToggleCommandPalette` is the accelerator, the modal's own close, or a test. So a pointer-only user who clicks Undo until the stack empties has no way back, and **task 071 made that easier to reach**, because undo now steps by a run of typing. The record being wrong was the lesser half. The same class as D-39: an RFC marked Implemented describing something the tree does not have. The orphaned key is the D-8 shape. | **After M6.** Either build it or amend MK-045 to record that it was deliberately not built, and in that case delete the key as D-8 did. One decision, either way, and the RFC must end up matching the tree. **Decided 2026-12-20: build it. Task 073**, with `Key::UndoRedoAvailable` finally used and one rule the RFC does not state — an undo banner wins, so the redo banner shows only when there is nothing to undo. **Closed 2026-12-20 by task 073** (`3e8c05e`): the banner exists, an undo banner wins even when dismissed, `Key::UndoRedoAvailable` is used, and the strip was captured in both locales. The shortcut on its button is unreadable — **D-68**, not this row. |
| **D-48** | **Typing fills the undo stack one keystroke at a time, and the oldest entries drop silently.** An entry is pushed whenever the stored value changes, so each digit of `17` is an entry — uniform across the delay, URL path, weight and priority fields (measured in task 048's `field-audit-probe.txt`). `UNDO_STACK_DEPTH` is 50 and MK-045 drops the oldest without a word, so typing a 60-character response body can push a *"Deleted rule set"* entry off the end and out of reach. **Raised by the dev team in task 048 §3**, correctly declined inside that task. | **S3** — undo works; its granularity is wrong, and the reachable history is shorter than it looks. No observed loss. | **After M6, and it needs a design decision before an implementation**: when does a run of typing end (focus change, a non-text action, an idle interval)? It applies to every text field at once, so it is MK-045's question, not a per-field fix. **The design decision is made, 2026-12-19: coalesce by field identity, never by time.** A new entry merges into the previous one when both name the same field of the same node and nothing was pushed between them, keeping the original before-value and the latest after-value; any other entry ends the run. **No idle timer** — it would make undo depend on typing speed and could not be tested without sleeping — and **no focus hook**, which would couple MK-045 to the widget tree. **Task 071**, and the depth stays at 50: depth was never the problem. **Closed 2026-12-19 by task 071** (`307b170`): one run of typing in one field of one node is one entry, merged only when the new edit begins where the last ended, and closed by any other push, undo, redo, save, revert or fault. A run that ends where it began is dropped rather than left as an undo of nothing. Depth is still 50; sixty characters no longer evict a deletion. Review: `.git-exclude/reviewed/2026-12-19-tasks070-071-review.md`. |

### Closed

| # | Defect | Closed by |
|---|---|---|
| D-52 | **The rejection banner never says which field it rejected, or why — and in Expert mode the only thing that does is a Rust identifier.** Every field rejection in the application shows one detail line: *"The canonical workspace was not changed. Correct the field and try again."* The reason exists only in `technical_detail`, as `FieldErrorKind`'s `Display` — `write!(f, "{self:?}")` (`workspace_port.rs:92`) — so it reads `root_value: ValueOutOfRange`; `app.rs:731` sets `show_problem_details = mode == Expert` and `shell/view.rs:237-247` draws it, so Expert sees the identifier inline and Guided sees nothing. **Pre-existing; uncovered by task 054**, whose banner sentence would have promoted that string to the primary sentence. **Amended 2026-12-06, and the first wording of this row was wrong twice:** the identifier's *slot* is not the breach — `friendly_error.rs:19-21` and MK-040 designed `technical_detail` to carry a raw message, inline in Expert — and the fix is **not** mostly the owner's: MK-036's validation-message register already specifies four of the needed sentences almost verbatim, and its own acceptance criteria (*the three-sentence pattern*; MK-039's *no raw error strings reach the UI*) are unmet here. **Widened 2026-12-07, and the row was wrong in the direction that matters.** The identifier is not only the Expert technical line: `unapplied_reason` (`app/unapplied_text.rs:92`) returns `Unapplied.reason` — the rejection rendered with `to_string()` — before the stored-value clause, and both the **save banner's primary sentence** and the **drawer row** take it. So after a save with a rejected port every user reads *"Saved. The Port field was not applied — root_value: ValueOutOfRange."*, in **Guided** as well as Expert and in both locales; an existing case pins it by substituting `technical_detail`. MK-064 §5's interim (*the banner withholds the clause*) was decided at task 054's review and **never built**, and the architect twice reported the tree as though it had been. The root path can also carry the standard library's *"invalid digit found in string"*, so the identifier is sometimes not even ours. | **Closed 2026-12-08** by **task 056** (`e5e2797`): one selector, `(subject, FieldErrorKind)`, with no wildcard arm over either enum, 24 new keys in both locales, and the three readings — rejection detail, save banner, drawer row — composed by one function so they can never word a refusal differently. The identifier is gone from every user-visible string over 46 driven refusals, **as a property whose token list is derived from the model's own enums**, so a new variant joins it without anyone remembering to. After a rejected port every user now reads *"Saved. The Port field was not applied. Port must be a number between 1 and 65535."*, in Guided as in Expert. `technical_detail` is `root_value: ValueOutOfRange` byte for byte before and after — raw by contract (MK-040), and now the only place an identifier appears. **One guard gap carried to task 057**, not a defect on screen: of the 22 sentences only `ReasonPortRange` is pinned to its pair, so a symmetric swap of any other two is invisible to the suite (the architect's own mutation M1′, 557 green). **That guard closed 2026-12-13** by task 057 (`3eb9ee4`): the selector is a 49-row recorded table, total over every subject and kind, and M1′ now reds on both halves of the swap. |
| D-53 | **The problem banner had no localisation at all, and neither did the wizard's creation notice.** Eight production constructors carried 17 titles and 11 details as English literals, in an application whose view layer carries no English prose. Found 2026-12-06 writing MK-065; pre-existing since MK-039. | **Closed 2026-12-07** by **task 055** (`1353bfd`): 35 keys in both locales, resolved at composition, with the title crossing the presenter boundary as a `Key` so a literal is a type error. English byte-identical; `technical_detail` untouched. The 17th title was the dev team's find, not mine. |
| D-50 | **While a field does not parse, Save writes the last prefix that did.** Probed: type `70000` into the listener port — the field keeps `70000`, a rejection is raised, and the store holds **7000**. Save then writes 7000 and composes *"Saved — changes take effect on the next request."*, which the user does not see because the problem banner outranks the notice. Dismiss the banner first and **nothing** says the file and the field differ. The same holds for the delay (`12x` saves 12), a numeric body value (`1.5.` saves 1.5), and the weight and priority fields task 048 added. **Found by the dev team in task 049 §6.2.** | **[Task 054](./rfcs/handoffs/MK-064-save-reports-unapplied/054-the-field-that-says-what-is-stored.md)**, `68f77c6`, accepted 2026-12-05. MK-064 built: one predicate yields the field identities, the leave prompt asks whether that list is empty, and the save report, the banner, the drawer and the field's standing line all read it. The line is the part that answers the owner's question — **it names the stored value**, cannot be dismissed, and survived two dismissals, a screen change and a reselection in its own walk. |
| D-44 | **A success notice the application composes and never draws.** After an edit and a save, `Message::Save` sets `Key::FallbackSavedHint` while the undo stack is non-empty, and the undo banner outranks the notice — so *"Saved — changes take effect on the next request."* **is never seen** (probed at review: `notice=true, undo_stack=1, notice_drawn=false`). Since D-41 closed, pressing ✕ on the undo banner *reveals* it, which is the same defect from the other side and the reason the ✕ can read as *"that did nothing."* **Noticed and reported by the dev team in task 047**, not changed. | **Closed 2026-12-05**, both halves, now that MK-063 and MK-064 are both built. The save case went with task 053; the remaining half — whether a fresh notice outranks a standing undo entry — is now implemented as MK-064 §4b specified: a save outcome takes the **rank of the rejection it replaces** and is **not set at all** when it would be neither seen nor honest to park. The implementation states the invariant better than the RFC did: *if it would not be seen, it is not set.* Task 053's cap defect is fixed with it — the save reports whether it pushed an entry instead of inferring it from the stack length. |
| D-51 | **Two mappings commit several fields at once, but every field is tracked as its own operation, so the editor misstates in both directions.** `map_response` maps mode, text, file path, status and delay together, so one field that does not map blocks the other four. Probed in four steps — delay `12x`, status `404`, correct the delay, one undo: **(a)** with the status correctly stored and **nothing pending**, the banner still says *"Response edit rejected"*, because `clear_operation_problem` matches on the operation key and the group commit cleared the **delay**'s key while the standing problem was keyed to the **status**; **(b)** after one undo the entry is labelled for the delay but carries the whole group, and the history sync re-renders one field, so the status field shows `404` over a stored `201 Created` and Save would write `201 Created`. **Found by the dev team in task 050 §6**; confirmed at review by an independent four-step probe. Pre-existing — the typing path re-rendered only the edited field before task 050 too. **Widened at issue, 2026-12-05:** the architect ran the same four steps against the **rule-match** group — method `PATCH`, URL path `/y`, method `GET`, one undo — and both halves reproduce: the group commits with **nothing pending** and *"Rule edit rejected"* still standing, and the undo leaves the path field showing `/y` over a stored `/api/orders`. `map_rule_match` maps URL path, its operator and method together, so **this is a class and not the respond card**: two grouped mappings, both keyed per field. **Widened at issue and measured on the rule-match group too.** | **[Task 052](./rfcs/handoffs/MK-028-routes-workbench/052-granularity-matches-the-mapping.md)**, `38558c2`, accepted 2026-12-05. Both operation keys and both history syncs lost their field: one key per rule per group, and a re-render that cannot be narrowed cannot leave a sibling stale. The rule is reusable — **an operation is as wide as the mapping that commits it**, and a successful group commit is proof that no field of that group is rejected. §5's audit of all six variants is a **test**, not prose: widening the header key by one index turns it red. Two existing specifications stated D-51(b) and were corrected. `RespondDraftField` is deleted, which put a hole in accepted **MK-064** — amended at review with the distinction the task established: the operation key is as wide as its mapping, the report identity as narrow as the field, and the second must never become the first. |
| D-49 | **A caret edit in the middle of a number silently removes a digit, in the delay and the listener port.** Both re-render the field from the stored value after every keystroke that parses, and that rendering **strips leading zeros** — so a zero the user still needs vanishes from under the caret. Measured: delay `100` → Home, Delete, `5` → field **`"50"`**, stored **`50`**, where `500` was meant; `1000` → `50`; `105` → `55`; port `8080` → Home, Delete, `4` → **`480`**, where `4080` was meant. `3000` survives only because `0` is rejected as a port and so is never committed. D-46's mechanism in `sync_respond_draft` (`app.rs:2842`) and `sync_root_setting_draft` (`:2801`). **Found by the dev team in task 049 §6**, walking the question the task set rather than the file list it gave; confirmed at review by an independent probe. **S1** — plainer than D-46: a character the user did not delete disappeared, and the field and the store then agreed on the wrong number. | **Task 050** (`02f0b27` the split, `f0008f6` the fix), accepted 2026-12-05. The eight typing-path sync calls are gone and `app.rs` is **untouched**, so the three syncs survive reachable only from `sync_history_drafts` — the separation the task asked for, and the cleanest evidence that the history path was left alone. The root-draft comparison became `root_draft_is_pending(key)`, comparing `map_root_setting` of the typed text against the stored value, so `08080` is not pending and unmappable text is: **one definition, keyed for MK-064 §3 to extend.** Verified at review by reverting both files (the same three failures), by restoring the old predicate against the new fix (the leave-prompt case fails, binding the hazard measured when the task was issued), and by making the history syncs no-ops (the undo case fails). The authorized split is a **pure move**, checked by a multiset diff of every line: 17 added, 5 removed, all of them module comments and the `#[path]` declaration. **With this closed, M6 has no open S1.** |
| D-46 | **A whole operator category cannot take a decimal, and stores a truncated number.** The five numeric body operators (`EqualNumber`, `GreaterThan`, `LessThan`, `GreaterOrEqual`, `LessOrEqual` — `BodyOpCategory::Number`) commit on every keystroke that parses, and `sync_body_draft_condition` (`app/drafts.rs:810`) then **rewrites the field from the canonical projection**, so the next character lands in different text. Measured, typing one character at a time: `0.5` → field shows `0.5.0`, **stored `Number(0.0)`**; `1.05` → `Number(1.0)`. **Found by the dev team in task 048** proving acceptance 5, probed and reported rather than fixed; confirmed at review by an independent runtime probe. **S1** — the same standard as D-43: the application recorded a number the user did not type and showed it as theirs. | **Task 049** (`b8cffdf`), sixteen lines in `update_body_draft` and nothing else: the draft is re-rendered from the stored value **only when the operator changes**, never for typed text. No new parameter, no state, no projection change; `mapping.rs`, the view and every history sync untouched. **The audit found the defect was wider than the handoff said** — typed JSON lost a trailing zero the same way (`1.501` stored `1.51`), because `canonical_json` drops one just as `Number::to_string()` adds one; fixed, and flagged as a deliberate departure from acceptance 3 rather than done quietly. Verified at review by reverting the file and reproducing the same five failures, by forcing the guard off (exactly one case fails), and by building the handoff's §3 shortcut, which fails **15 of 25** — `2.00` stores 20 *and* `1.05` stores 15. **Acceptance 5 was not met: see D-49 and D-50.** |
| D-43 | **A third cause of typed-input loss, and this one records a number the user did not type: the per-rule weight and priority fields.** Both bind straight to the parsed value (`prototype.weight = s.parse::<u32>().ok()`) and render from it, with **no text draft of their own** — unlike every other field in the editor. **Weight:** any non-digit empties the field, *including the digits already there* (`3`, then `x` → nothing). **Priority:** it accepts negative numbers and they cannot be typed — the `-` leaves the field empty, so the next keystroke starts over and **typing `-5` stores `5`**. **Found by the dev team in task 047** while proving acceptance 2, probed one keystroke at a time and reported rather than fixed; confirmed at review by runtime probe (`'3' -> Some(3); then '3x' -> None`; `typed '-5' … -> stored Some(5)`). **S1** — the second half was worse than loss: the application **records a different value than the user typed and shows it as if it were theirs**. A rule whose priority is `5` instead of `-5` routes differently, and this mockup is the specification. **It also breaks MK-043 in writing** — that RFC's per-rule field section says *"Range: any integer (negative allowed for deprioritised rules)"*, so the specification was right and nothing ever tested it, which is the owner's own rule about where test design comes from. Undo recovers the old value; nothing says so. **It is the only thing left between M6 and "typed input is never lost".** | **Task 048** (`464c101`), under MK-043's own handoffs. Both fields were given the text draft every other field has — `weight_text` / `priority_text` on `RuleEditorDraft` — committed only when it parses, with *"Rule weight rejected"* / *"Rule priority rejected"* raised otherwise and cleared when it parses again, by the same mechanism as the listener port and the respond delay. Undo and redo clear the field's draft and its message; unparsed text counts as a pending draft, so leaving the workspace asks. Six cases failed on the tree first and pass after — verified at review by reverting all four source files and reproducing the same six failures, and by two further mutations each binding one guard to one case. **Acceptance 5 was not met and the dev team said so first**: see D-46. |
| D-40 | **A second, independent cause of D-37's data loss: the rule editor's validation strip.** `screens/routes/rule_editor.rs:435` pushes the strip only when the rule has issues, so the first successful edit clears them, the strip leaves, every sibling moves up one place and the editor is rebuilt — **the second character is dropped**, with the banner already on screen, so D-37's permanent slot cannot help. Reached in the mock through `error-scenarios.toml` rule 1. **Found, probed and reported — not fixed — by the dev team in task 046** (the file is outside that task's scope; the candidate one-line change was applied, measured and reverted, and both probe runs are in its evidence). Confirmed in source at review. | **task 047**, `3c28ba7` — the strip's place is permanent, as the banner's is: `column![strip, action_header, …]` with `Space::new()` when the rule is clean. A thirteenth typing case, on a rule that shows a warning, failed alone before the fix with the other twelve passing, and it also fails if the strip never leaves. Verified in review by restoring the exact pre-fix shape: the case fails, named, and only that case. **The sweep behind it found 15 placeholder sites, not the 8 read by eye**, and `check_void_space` in the gate now fails on a new one — caught a chain split across three lines in review, which the grep the architect asked for would have missed. Positions are byte-identical on 19 surfaces afterwards. **D-43 is a third, unrelated cause of typed-input loss and is open.** |
| D-41 | **The feedback banner's ✕ does nothing, and the banner never leaves.** `active_banner` returns `Undo` whenever `undo_stack` is non-empty; the ✕ sends `Message::DismissNotice`, which clears `self.notice` only, and the stack is popped by Undo alone. So the dismiss control drawn on the undo banner is inert, and from the first edit of a session the strip stays on screen — "Header changed · Undo" — until the user undoes everything. **Found by the architect reviewing task 046 and confirmed at runtime** (temporary probe, reverted: `banner visible before dismiss=true, after dismiss=true, stack=1`). **A gap, not a decision:** MK-045 draws the `[✕]` on the undo banner, and `app.rs:663` records the intent — *"dismissing the banner clears the transient notice text only. The undo_stack is NOT cleared — ⌘Z still works."* The implementation does the second half only. | **task 047**, `3c28ba7` — a dismissed flag on `App`, cleared wherever an entry reaches the undo stack, so the next edit *or a redo* raises the banner again and the history is never touched. The ✕ decides by `active_banner`, so it dismisses what is on screen and nothing under it; `message.rs` and `regions.rs` are unchanged and the keyboard route is proved by a test that tabs to the control and presses Enter. **⌘Z after a dismiss deliberately does not revive it** (architect's ruling, 2026-12-04): the banner announces a *new* undoable action, and an undo removes one rather than creating one. Only the undo banner keeps something back; an error and a notice are transient statements, so their ✕ ends them. |
| D-39 | **MK-038 defers full undo stacks to *"a v2 item in ROADMAP"* that does not exist.** The non-goal records the decision only inside itself: ROADMAP has no v2 section and no undo-stack entry, so nothing would ever act on it. Found 2026-12-04 while checking task 044's F6 against the owner's philosophy — the owner's own release rule, *"Verify all docs match changed requirements / design / specs"*, is what this fails. | **Closed 2026-12-04 by the owner's decision on MK-038's amendment.** The answer was **yes** — a fallback save gets a history entry — so the scope of the deferral was finally knowable: ROADMAP's *Deferred beyond this roadmap* now carries **multi-level undo inside the fallback buffer**, which is what the non-goal meant, and MK-038's non-goal points at it instead of at a section that never existed. The accepted half is [MK-063](./rfcs/done/MK-063-fallback-save-in-history.md), accepted the same day. Waiting for the answer was right: written earlier, the entry would have recorded the wrong scope. |
| D-37 | **Typed input is silently discarded when an edit raises the feedback banner.** `shell/view.rs:40-43` builds `column![tab_bar, screen]` with no banner and `column![tab_bar, banner, screen]` with one, so the banner takes child index 1 and `screen` moves from index 1 to index 2. iced keys widget state by position in the tree, so the whole screen subtree is rebuilt — `text_input` focus and cursor included. The first keystroke creates the history entry that raises the banner, focus is lost, and **every character after the first is dropped with nothing said**: typing `x-env` into the header-name field left `x`. **Observed by task 044's L2c subject** (scenario 3, frames 08→09), which is the first time anything in this programme drove it, and **confirmed on native Wayland at a true 1280×800 / scale 1.2**, where it is worse — the editor also scrolls back to the top, leaving the field being typed at the bottom edge. The mechanism predicts the same loss in **any** field whose first edit raises a banner that was not already up; only the header-name field was observed. | **task 046**, `7f50807` — the banner's slot is permanent: `column![tab_bar, banner, screen]` always, with an empty `Space` holding it when there is nothing to say, and **no re-focusing** — the field never loses focus in the first place. The filler must stay `Shrink`: `iced_core::Size::is_void` voids a child whose width **or** height is `Fixed(0)` and `Column::push` then drops it, so the first attempt at `height(0)` left all twelve cases still failing. Twelve field classes fail before and pass after; selection, caret and scroll offset survive in both directions. Verified in review by mutation (the zero-height filler reproduces all twelve) and in the decoded pixels of a native-Wayland pair at a true 1280×800. The Wayland scroll-to-top was the same defect and went with it. **D-40 is a second, independent cause of the same loss and is open.** |
| D-28 | **Eleven history variants announce the wrong action when undone.** `HistoryEntry::banner_key` maps ten variants that are not a move to `UndoRuleMoved` — "Moved rule" — (`RulePrototype`, `TracePrototype`, `HeaderAdd`, `HeaderUpdate`, `HeaderRemove`, `HeadersClear`, `BodyAdd`, `BodyUpdate`, `BodyRemove`, `BodiesClear`), and maps `Respond` to `UndoUrlPathEdited` — "URL path changed" — so undoing a response status, delay or body edit announces a path change. **Found by the dev team's own mapping audit** in task 036 (which task 036 asked for and which correctly reported rather than fixed: naming eleven labels is judgement work, not the mechanical shape that task authorised). Counted from source in review: the audit said eight in one document and nine in another, both lists held ten, and the eleventh hid under the other key. | **task 046**, `7f50807` — sixteen variants (not twelve: `AddedSubtree`/`RemovedSubtree` each carry a rule *or* a rule set, read from `archive.placement()`), fourteen new keys, both locales. `banner_key` and both locale tables have no wildcard arm, so a new variant stops compilation until it is given a sentence. `app/banner_labels.rs` drives 22 edits through the app's own messages and asserts every variant has a case. Labels approved as proposed in review: the shape rule already in the file (verb-first for structural edits, noun-first for in-place ones), each noun the one its card uses, in both locales; the weight/priority split is exact, not a guess. |
| D-36 | **Text-field focus is carried by colour alone, and the colour clears the state floor in one preset of four.** Text inputs are the one widget iced 0.14 gives native focus to, so they carry no region cursor and their indication is the field's own border. `theme::text_input_style`'s `Focused` arm sets **only the placeholder colour**, leaving iced's default focused border, while the `Active` arm overrides the resting border to `border_token` — the two were never compared with each other. Focused-versus-resting: **light 3.74**, **dark 2.63**, **hc_light 1.40**, **hc_dark 1.19**, with **no width change in any preset**. So the cue is a hue shift and nothing else, and it clears WCAG 1.4.11's 3:1 only in Light. **Found 2026-11-08 by task 037 §9.1** — combination 2, whose stated purpose is *"focus indication against high-contrast borders"*; the dev team measured the two HC presets and the architect's own probe extended it to all four. **The third instance of one pattern**: a role measured against the page (task 023's D-15 guard asserts the focus ring ≥3:1 against the page, and still holds) rather than against the thing the eye compares it with — as D-21 and D-30 were. | **Task 042**, `3594f93`, accepted 2026-11-09 — `text_input_style`'s `Focused` arm sets `border.width = 2.0` against the resting 1.0 in every preset; the colour stays iced's `primary.strong`, so no new colour was measured and `primary.base` is left to the region cursor. **Width carries the state**, as D-30's fix did. Guarded by a rule — colour ≥3:1 **or** a border ≥1 px wider — verified by the architect to fail on the pre-fix styles with exactly the three predicted entries. **Risk 8 answered by measurement:** diffing the same keyboard walk across the two builds gives **2388 differing pixels of 1 474 560, bounding box the focused field alone**, and that count *is* the border ring, so no glyph moved and no padding was taken. Six **wgpu** runs including **Dark**, the preset that also failed and that no capture had examined for focus; 50 manifest rows re-verified. The dead `soft` branch in `scripts/ux/app-nav.sh` went with it. Review: `.git-exclude/reviewed/2026-11-09-task042-d36-review.md`. |
| D-33 | **The editor's condition rows collapse at 880×700 — and a header value the rule matches on is not drawn at all.** `headers_card` (`rule_editor.rs:589`) builds `row![name Fixed(110), op Fixed(110), value Fill, ✕]` inside a card ~273 logical px wide; the fixed children and spacings take essentially all of it and **the value field resolves to zero width**. The walk frame shows `content-type` · `Contains` · ✕ with nothing between, while the mock's value is **`"application/json"`** (`workspace_fixtures.rs:89`) — so the editor hides a condition the rule actually matches on, which reads as data loss even though nothing is lost. `body_card` (`:672`) has two `Fill` children and both collapse to ~28–31 px (`ac`, `ite`, `cr`, `0.(`). **Found 2026-11-08 by task 040's row walk** — the dev team reported it and asked for the design call rather than choosing silently, as the task required; confirmed by the architect at source and in the frame. | **Task 041**, `6958496`, accepted 2026-11-08 — option (a) built as decided: each condition is two explicit rows in a column, `[name][op]` over `[value Fill][✕]` and `[path Fill][…][op]` over `[value Fill][✕]`. The value keeps `Fill` (≈230 px at 880, still growing at 1280), the shape is identical at every width, and **the control census passes unmodified** — the signal MK-023 slice 9 built it to give, that cursor order and the control surface did not move. Verified in the frames: `application/json` legible at 880 wide in English Expert and Japanese Expert, both body values with it. **Reachability at the mandated 700 px height was checked in the application, not the rig**: `App::scroll_snap_target`'s `Region::Editor` arm snaps the WHEN/RESPOND scrollable to the cursor, so the fold is a density observation, not a reachability one. Evidence: nine runs, all **wgpu** (the first since the host reboot), 55 manifest rows re-verified by the architect. Review: `.git-exclude/reviewed/2026-11-08-task041-d33-review.md`. |
| D-34 | **Japanese 「インラインテキスト」 wraps inside its own RESPOND tab at 880×700** ("…キス / ト"): the label plus `mode_tab`'s `S4` horizontal padding needs ~160 logical px against ~155 available — about six short. Measured and reported by task 040, confirmed in `combo1-04-editor.png`. | **Task 041**, `6958496` — `mode_tab`'s horizontal padding `S4 → S3` (16 → 12 logical): 8 px off a tab that measured ~6 px over. Two call sites, both the RESPOND mode group; Japanese now sits on one line at 880×700, English is unchanged, and the D-32 wrap is undisturbed at both widths. **No string was shortened** — microcopy stayed MK-036's. |
| D-31 | **The rule editor's Method group clips PATCH and DELETE at 880×700 — and says nothing about it.** `method_card` (`crates/app/src/screens/routes/rule_editor.rs:540`) builds `row(btns)` over `regions::editor_method_group`'s six entries with no wrap and no horizontal scroll; at this window the card is 308 logical px and renders **Any / GET / POST / PUT** only. At 1280 all six appear. **A pointer user cannot select PATCH or DELETE**, and no ellipsis or scrollbar says the list is truncated, so the four visible choices read as the whole set. **A keyboard user can still set them, blind**: each button is `cursor_wrap_group`-wrapped, so cursor indices 4 and 5 exist and `Enter` dispatches `RuleSetMethod("PATCH")` onto a control that is not drawn. **Found 2026-11-08 by task 037 round 2**, in the combinations decision 7 added for exactly this (*"Expert shows every control at once, and this is where that density fails"*), confirmed by the architect in both runs' frames and traced to source. | **Task 040**, `c046485`, accepted 2026-11-08 — the group is now `row(...).wrap().vertical_spacing(S1)`, so every choice stays drawn, reachable and in cursor order at any width with no breakpoint; `iced_widget 0.14.2`'s `Wrapping` was read at source before being relied on. Verified in the frames: **Any/GET/POST/PUT then PATCH/DELETE** in English, **指定なし/GET/POST then PUT/PATCH/DELETE** in Japanese, at 880×700. **The measured clipping width of the old layout is the number to keep: ~1120 logical px** — 880 showed four choices, 1000 lost DELETE, 1100 drew DELETE with its edge cut, 1130 and 1160 were complete. This was never a small-window curiosity; an ordinary 1024- or 1100-px window silently lost a method. Guarded structurally (`method_group_builds_all_six_choices`) and evidentially (two manifested runs, 21 of 21 rows re-verified by the architect). Review: `.git-exclude/reviewed/2026-11-08-task040-d31-d32-review.md`. |
| D-32 | **The RESPOND mode group collapses at 880×700, worst in Japanese.** `respond_card` (`rule_editor.rs:766`) builds `row![inline, serve_file]` of two `mode_tab` buttons — the same unwrapped-row mechanism as D-31. In Japanese the second collapses to a **~29 logical-px column** with 「ファイル提供」 stacked vertically at the panel edge, beside 「インラインテキスト」 which itself wraps; English Expert wraps it to two lines. Confirmed by the architect in `combo1-04-editor.png`. | **Task 040**, `c046485`, accepted 2026-11-08 — same mechanism, same fix: the mode group wraps, so 「ファイル提供」 sits on its own line at its natural width. The Status/Delay row was wrapped in the same visit (Delay had been squeezed to ~36 px with its `ms` clipped — overflow, so in scope). Guarded by `respond_mode_group_builds_both_modes` for both active states. |
| D-30 | **In high contrast, *selection* is the state that is barely drawn — and the selected row is the one whose border is missing.** `card_selected_style`'s high-contrast branch carries selection by a 10–18% primary wash with its border at `..Default::default()`, while unselected `card_style` carries a **1.5px token border at ~21:1**. Measured: selected-versus-unselected fill **1.60:1 (HC Light)** and **1.35:1 (HC Dark)**, border width **1.5 → 0.0**. `card_parent_selected_style` is the same shape (**1.47:1** / **1.28:1**, border 1.5 → 0.0). Light and Dark carry the same information properly — the border doubles in width *and* takes primary at 6.19–6.70:1, MK-028's non-colour rule satisfied. **Confirmed in the rendered pixels** of task 038's own frames: in `hcdark-4`, the selected row is a flat (30,37,48) against unselected (3,3,3), and the next row down opens with a (193,193,193)→(255,255,255) edge the selected row does not have; no left accent strip exists on the row in either preset. **Found 2026-11-08 by the task 038 review's own measurement** — the dev team reported the qualitative half (*"in HC Dark the selection tint is subtle against black"*) and the review measured it. | **Task 039**, `7f26ba1`, accepted 2026-11-08 — both selected styles take a shared `hc_selected_border`: **3 px in the token colour** where unselected `card_style` carries 1.5 px, so the cue is **width** (MK-028's non-colour rule) and the colour channel stays the cursor's. Measured independently on both grounds in all four presets: the token border reads **13.13 / 14.29 (HC Light)** and **15.24 / 16.11 (HC Dark)** against the selected fills and 20.59–21.00 against the unselected ones, with muted text *gaining* margin (7.11–8.85). The guard is a rule rather than a number — fill ≥3:1 **or** a border ≥1 px wider whose colour clears 3:1 — and the review verified it fails on the pre-fix styles with eight high-contrast rows, Light and Dark passing. **Verified in the pixels:** in `hcdark-3`/`hcdark-4` the selected row shows 3 px white edges against unselected rows' 1 px, with the 2 px primary cursor ring outside — three states, one frame. Review: `.git-exclude/reviewed/2026-11-08-task039-d30-selection-review.md`, whose §4 records an evidence-directory correction (twelve undocumented files, nine duplicates, four naming a theme their pixels contradict) carried into task 037 as a manifest check, and whose §6 diagnoses the capture rig's GPU break as a host kernel upgrade, not a rig defect. |
| D-29 | **The keyboard cursor paints nothing in either high-contrast preset.** `theme::cursor_style` — the cursor's appearance for every region that is not a text field — borrows **only the border** from `card_selected_style`, whose high-contrast branch deliberately carries *selection* by a 10–18% alpha tint and a shadow and leaves its border at `..Default::default()`. `cursor_style` discards the tint and the shadow and keeps the one part that carries nothing. Measured per preset: Light and Dark **2.0px, opaque**; **HC Light and HC Dark 0.0px, alpha 0.00, no background, no shadow** — nothing is painted at all. **Application-wide**: the top bar, tab bar, sidebar, rule editor, rule-set config, dashboard, welcome, settings, Test Rule, the path assistant, the drawer and the notice banners are all `cursor_style` callers. The only indicators that survive are text fields' native focus rings and the error banner's three controls, which escape because `banner_cursor_style` (D-21, task 036 round 2) sets its own explicit border. **Found 2026-11-07 by task 037's combination 2** — MK-056 decision 7's mandatory *"high-contrast theme with keyboard-only input, focus against high-contrast borders"*, the combination that exists for exactly this and had never been run. Confirmed three ways: read at source, measured in a probe, and pixel-identical frames after repeated `Tab` in the delivered evidence. **Why ten slice reviews missed it**, architect included: MK-023's design requires *"every region's indicator is rendered when the cursor is in it"*, the test asserts that **in the model**, and every acceptance capture in cycle C2 was taken in Light or Dark. The same shape as D-21 — our tests assert our roles on our surfaces, and none of them looked here. | **Task 038**, `3ac0e20`, accepted 2026-11-08 — `cursor_style` owns its border (2px, `primary.base`, radius `LG`) instead of borrowing `card_selected_style`'s, and one test walks both cursor treatments in all four presets asserting non-zero width, full opacity and ≥3:1 against each style's real grounds. Measured twice independently — **10.25/10.25/10.25 (HC Light)** and **11.75/11.75/11.08 (HC Dark)** against page, `surface` and `surface_raised` — and the review verified the guard fails on the pre-fix code with exactly the ten high-contrast rows at 1.00:1. Non-HC is unchanged to the value: the new literal is the same `width: 2.0` and `primary.base` the old branch returned, so cycle C2's Light and Dark captures still describe the shipped build. **The ring is verified in the pixels, not only in the test**: decoding the evidence frames and diffing consecutive ones isolates it as the only thing that moves — 708 pixels of (156,196,255) in `hc_dark`, (0,48,176) in `hc_light`, each the preset's own `primary.base` to the byte, on the top bar, the sidebar and inside the rule editor. Review: `.git-exclude/reviewed/2026-11-08-task038-d29-cursor-ring-review.md`. |
| D-1 | `theme::dialog_style` overpainted snora's dialog card — fill, radius and an 18%-black shadow with **zero border width**, so snora's 0.34.0 `palette.border` repair never rendered for us. Measured: byte-identical card edges at snora 0.28.0 and 0.42.0 across that repair. | **M10**, `4deadc2` — `width: 1.0` and `tokens_for(t).palette.border`, so the token's contrast work is inherited rather than overpainted. |
| D-2 | The new-workspace wizard's card had **no discernible edge** in `high_contrast_dark` (capture case B2-1, the one required case that failed). Same root cause as D-1: a full screen with no dim behind it, so the fill could not separate it and the 18% shadow composited to nothing on black. | **M10**, `4deadc2` — same fix as D-1. Verified on the exact failure case. |
| D-3 | The wizard's three collapsible section headers rendered as **primary-filled buttons** with near-unreadable hint text and a fill that did not wrap its content — `wizard.rs` built `section_head` with no `.style(...)` and no `.width(...)`. **Found by the project owner during M8's capture, with no case covering it.** | **M10**, `4deadc2` — `.style(theme::naked)` and `.width(Length::Fill)`. `theme::muted()` left untouched: the hint colour was never wrong, only what sat underneath it. |
| D-4 | The command palette could not be opened outside a workspace: `Ctrl+K` set `open = true` while `command_palette::view` renders only inside `AppView::Workspace`, so the state flipped and nothing drew it. | **M9**, `74e7f75` — option 2: the toggle is inert outside its one rendering context, turning a silent no-op into an honest one. |
| D-7 | Two overlays could stack: executing the palette's *Switch workspace* row opened the workspace menu without closing the palette. `AddRuleFromPalette` was the only row that self-closed. | **task 018**, `5391789` — the same flag set in the four palette-reachable arms that open another overlay (`ToggleWorkspaceMenu`, `TestRuleOpen`, `OpenValidationDrawer`, `OpenSaveDiffDrawer`). No general modal-ordering mechanism built; that stays recorded for the production project. |
| D-8 | The palette listed two rows dispatching `SwitchTab(Settings)` — "Open settings" and "Go to Settings" — with identical behaviour in both locales. | **task 018**, `5391789` — `PaletteCmdSettings` removed and its i18n key deleted as genuinely orphaned, keeping "Go to Settings" so the three tab-navigation commands read as one set. |
| D-5 | Arrow-key navigation did not scroll the selection into view; MK-033 line 120's "correctly with the visible scroll" was met for index correctness only. **Declared by the implementer rather than found later.** | **M10**, `4deadc2` — `snap_to` from `update_and_dispatch`, mapping filtered index to relative offset since iced 0.14 exposes no scroll-into-view for a specific child. Verified against the real scrollbar, not only the index math. |
| D-9 | The command palette's server row was statically labelled `Key::PaletteCmdStartServer` while dispatching `Message::StartStopServer`, a toggle — so with the server running the row read "Start server" and executing it stopped the server. | **task 019**, `083666b` — `Command.label` is now `fn(&App) -> Key`, mirroring the `fn() -> Message` already beside it, and the server row matches on `app.server_state` exactly as `shell/top_bar.rs:130` does. The conditional stays inside the row rather than in every reader of the table, and filtering reads the live label, so the palette cannot show a row whose text contradicts what executing it does. |
| D-11 | The undo banner advertised a macOS key on every platform: `shell/view.rs:196` hard-coded `text(" ⌘Z")` beside the Undo button, so a Linux or Windows participant was shown a key their keyboard does not have, immediately after their first reversible action. The one call site task 002 missed when it made `accelerator.rs` the single source of accelerator notation. | **task 020**, `d2e0209` — `accelerator::display(Accelerator::Undo)`, the same function and binding the command palette already reads; three call sites now, one source. **No test added, and that is the finding worth keeping**: `accelerator/tests.rs:161` already asserted `notation(Undo, Other) == "Ctrl+Z"` and **passed while the banner was wrong**, because the banner never consulted the table. Asserting a table is correct says nothing about which call sites read it, and no reducer test can reach a view literal — declared plainly rather than papered over with a test that would not have failed. |
| D-10 | No palette route to locale switching; recorded as S3 on the premise that locale was "reachable from Settings". | **Superseded by D-12**, 2026-09-17 — the premise was wrong for keyboard users: Settings' locale control is a `pick_list`, which iced 0.14 cannot focus, so locale was reachable by pointer only. Not a fix; a reclassification. |
| D-13 | Muted text was below WCAG AA on every surface painting an iced-derived slot rather than a snora token — `panel_style` and `chip_style` (3.12–4.22:1 in Light and Dark) and, after the task's own audit, `card_style`, `card_selected_style` and `card_parent_selected_style`. snora's `text_muted` guarantee is scoped to *their* three surfaces; we painted iced's `background.weak`/`strong`, so the guarantee did not come with us. | **task 021** (`2b828bf`, `c27a586`, `a04616c`, `2465443`) — one rule for every muted surface in Light and Dark: snora `surface` fill plus a token border, the selected parent on `surface_raised` with the card's shadow so selection reads as raised, high contrast byte-identical. **Asserted in `crates/app/src/theme/tests.rs`** across all four presets, so the pairing cannot regress silently. Captured by **task 022** — nine frames, both presets, XWayland, `wgpu`; the tenth is structurally unreachable; **the first capture in this programme needing no owner clicks**. **Architect's judgement: the repair reads correctly and nothing reads worse** — panels still read as panels at a 1.08:1 fill step because the border carries the edge. Reviewed `.git-exclude/reviewed/2026-10-31-task022-capture-complete-review.md`. |
| D-17 | The locale picker was labelled with `Key::NavSettings` — "Settings" in English, "設定" in Japanese — so the control changing interface language carried the navigation label, **and in Japanese it duplicated the page title directly above it**. | **task 025**, `0ebed9f` — new `Key::SettingsLocale` ("Language" / "言語") at the one call site; `Key::NavSettings` untouched at its navigation sites. No test added, correctly: `en.rs` and `ja.rs` carry **zero** catch-all arms, so a missing value is a compile error and a test would restate a constant. Captured in both locales. CI run `41193214523` green on six legs. |
| D-6 | `iced::event::listen_with` was handed a capture status the subscription discarded, so the application saw key events a focused widget had already consumed. Inert while `Escape` was the only overlap, and due to wake the moment any `text_input` gained `.on_submit` or a global shortcut landed on a captured key. | **task 026** (M12 slice 1), `dbf947c` — the closure now reads the status and drops captured events, with `Escape` deliberately excepted **before** the check so M9's single-press fix survives. The hazard is closed at the root rather than avoided: `.on_submit` is forbidden by the accepted design, and a test walks **every** source file under `crates/app/src` to enforce it — the dev team replaced the architect's suggested list-equality assertion with a tree walk, which is strictly better since the hazard is a file nobody has written yet. Verified nothing was silenced: `accelerator.rs:136` destructures `Key::Character`, so no accelerator is ever a `Named` key. |
| D-15 | The stock `text_input` style failed WCAG in four of its five colour roles, in every preset — placeholder 1.00–1.09, disabled value 1.02–1.35, disabled placeholder 1.14–1.46, border 1.54–1.58 against a 3:1 floor; only the focus ring passed. We styled no `text_input`, so iced's default applied and derived every colour from the emitted palette. Two Settings fields are disabled inputs that were rendering real values invisibly. | **task 023**, `1e5bd89` — `theme::text_input_style` starts from `iced::widget::text_input::default` and overrides only the failing roles, so everything M8's Pass B validated keeps its derivation; wired at all 28 call sites across 9 screens. Placeholder takes `text_muted` (4.93 / 5.44 / 11.37 / 11.54); **disabled value, placeholder and border all take `text_secondary`** (6.53 / 7.10 / 12.91 / 16.50) after the dev team found, unprompted, that D-13's `border_token` clears 3:1 on `base` but only 2.51 / 2.95 on Disabled's `weak` fill — **the same defect class one token over, and the third appearance of it after D-1 and D-13**. Five tests assert every role in four presets, including a pin on the untouched focus ring and an equality check against iced's default. Captured in four presets with no owner clicks. CI run `41181638485` green on six legs. Reviewed `.git-exclude/reviewed/2026-10-31-task023-d15-review.md`. |
| D-14 | Two disagreeing sources for the severity glyph: `apimokka_model::Severity::glyph()` returned `!`/`△`/`i` and was documented as the non-colour cue in use, while the validation drawer rendered `widgets::severity_glyph()`'s `✕`/`⚠`/`ℹ`. A specification defect in the crate the production project builds from. | **task 021**, `2b828bf` — one source in `crates/model`, returning the previously rendered values; the duplicate deleted, both call sites repointed, values asserted. Behaviour-neutral by construction. *Row moved to Closed 2026-10-31: its disposition had said closed since 2026-10-06 while the row sat in Open — the architect edited the cell and not the table.* |
| D-12 | A keyboard-only user was stopped at the second screen, and every one of MK-056's six primary scenarios was uncompletable on the keyboard path — at its first step. Narrowed 2026-11-03 to scenario 5 alone once slices 1–7 had carried the other five. | **MK-023 slices 1–8**, closed by slice 8 (`7df87ad`) 2026-11-03. The region/cursor model — `Tab` between regions, arrows within, `Enter` activating — built across nine surfaces, and **all six scenarios captured keyboard-only with zero pointer events**. Scenario 5 is the last: a fallback file selected from the sidebar, edited, saved, and reverted through the confirm dialog, where a bare `Enter` cancels and only a deliberate `ArrowDown` then `Enter` proceeds. **Closed on its own terms, not by redefinition** — the controls still unreached are off the scenario paths and are D-23, a distinct defect at its own severity. One correction against the evidence: the capture ran at roughly **half** the required window width (the app occupied 50.3 % of the nested output against 100 % in slices 3–7) though `RESULTS.md` recorded 1280×720, so the frames' geometry claim is void while their reachability is not; the slice-8 "footer overflows at 1280×720" finding was an artifact of it and is **withdrawn**, disproved by slice 7's own frame. Re-capture is required with slice 9. |
| D-16 | MK-027's left rail was specified in a `done/` RFC and rendered nowhere — `left_rail::view` invoked by nothing, no RFC recording the substitution. R1 finding B3's class. | **MK-023 slice 7** (`0af9e09`) 2026-11-03. Deleted, per the disposition MK-023's accepted design decided: adding an unrendered surface to the keyboard model would have meant designing navigation for something users never see. Verified in review: gone from `crates/` entirely, not merely unreferenced. MK-027 keeps its dated correction in `done/`. |
| D-18 | Pointer focus and region focus could diverge: `focused_region` was set only by `enter_region`, which no pointer path called, so a click gave a field iced's native focus while the region model believed focus was elsewhere — and two focus indications could show at once. | **MK-023 slice 7** (`0af9e09`) 2026-11-03. A click landing in a region's item now enters that region: `mouse_area(...).on_release(…)` dispatching `RegionClicked`, which goes through `enter_region` rather than setting the two fields directly, so a click and a `Tab` onto the same region cannot disagree about what entering it means. `on_release`, not `on_press`, because a focused `text_input` captures `ButtonPressed`. |
| D-19 | A value-cycling `pick_list` gave the keyboard no affordance and `Enter` was inert on it: the control still rendered its ▾ chevron, promising a popup iced 0.14 cannot open, and `activation_message` returned `None`. The gap was in the architect's design, not the implementation. | **MK-023 slice 7** (`0af9e09`) 2026-11-03. `Enter` cycles forward, the same message the dropdown's own selection dispatches, and the handle becomes `⇅` while the cursor is on the control so it stops promising a popup. Both halves, as required — either alone was partial. Slice 8 added a fifth instance (the rule set's strategy) on the same mechanism rather than a second one. |
| D-20 | Six scrollables had no scroll-into-view, so the keyboard cursor could leave the viewport silently — the trace event list sharpest, being a list that grows while the server runs. It passed two reviews because slices 5 and 6 each substituted other rows for the design's *scroll visibility* edge case, **and the architect accepted the substitution reviewing slice 5**, his own handoff having invited it. | **MK-023 slice 7** (`0af9e09`) 2026-11-03, all six in one change. Slice 8 then folded the three pre-existing dispatches into the same `scroll_snap_target` rather than leaving two patterns side by side — with a regression test for each of the three, since a silently dropped dispatch is precisely how this defect reached live the first time. |
| D-23 | Controls the MK-023 audit inventory lists that no key reached — Test Rule's method buttons and fields, the top bar's switcher and global actions, the trace-activity footer links, the path assistant's five controls, the workspace menu's rows, the feedback banner's actions, and the Routes centre panel's own empty-state call to action. Three of them were named in MK-023's acceptance clause itself. | **MK-023 slice 9** (`83b5ffc`) 2026-11-03. Every one is a region, or recorded with the reason it is not (the palette's `✕`, covered by `Escape` like every other dialog's). Verified by an independent walk of `screens/` and `shell/` in review, including the `widgets::*_btn` helpers a raw `button(`/`on_press(` sweep misses. `screens/scripts.rs`, dead since before the cycle, was deleted. **And the census became a test** (`app/control_census.rs`): it counts each file's own control call sites and fails when the recorded table drifts — deliberately a literal-occurrence count, whose job is not to count controls correctly but to make a file's control surface changing impossible to do silently. |
| D-21 | **The feedback banner's colours failed WCAG AA in every preset.** `theme::banner_style` painted `ep.warning.weak.color` with `ep.background.base.text` — one iced-derived slot and one token chosen for a different surface — measuring **2.54 / 1.31 / 1.94 / 1.25** against a 4.5 floor, on the surface that announces what the application just did. **Found by the project owner by eye**, from watching the slice captures, and confirmed by measurement. Round 1 then showed the defect was wider than the register said: `banner_style` has **five** users, and a container's `text_color` does not reach a `button`, so the banner's own two controls, the rule editor's validation header, and the region cursor ring were all still unguaranteed — the header **worse than before**, because a shared style's fill changed under text nobody re-measured. | **Task 036, two rounds** (`33505c7`, `1248793`) 2026-11-04. Every colour this surface specifies now comes from snora's `warning`/`warning_text` — the one pairing guaranteed for this fill — measuring **5.43 / 10.63 / 8.42 / 14.85** against the 4.5 text floor and the 3:1 non-text floor: the message text, **both button labels in every button status** (a new `banner_text_button`, deliberately not reusing `button::text`'s own `scale_alpha` dimming, which was measured at **4.10:1** in Light *before* being rejected), the validation header and its icon (explicit colours dropped so they inherit — proven live, not assumed), and a per-surface `banner_cursor_style` for the ring. **A census test derived from the style's own call sites** fails if a sixth user appears, which is the guard the first round lacked: its test asserted the roles we had touched while the surface still failed. Verified in review by independent measurement of all four colours in all four statuses and all four presets, by planting a sixth site to confirm the census fires, and by capturing the one frame round 2 reported as uncapturable — its diagnosis was wrong (`refresh_validation` runs on edit, not at admission, and the seeded issue is in `error-scenarios.toml`), and the frame proves the fix. **Third and fourth instance of D-13's root cause, closed the same way: measure the pairing on our surface, never inherit a token's claim.** One note, not a defect: a thin-stroke glyph renders below its specified colour (3.64 where 5.43 is specified) because antialiasing never fills a pixel — it still clears the 3:1 icon floor. |
| D-25 | Two surfaces named the wrong action: a strategy edit's undo banner said "Moved rule", and the Create-workspace confirmation was titled "Switch workspaces?". The second was invisible until MK-023 slice 10 made the dialog draw on the Wizard at all. | **Task 036 round 1** (`33505c7`) 2026-11-04. Three new i18n keys in both locales: `UndoSettingChanged` ("Setting changed") and `ConfirmCreateWorkspace`/`…Body` ("Create workspace? / Unsaved edits will be lost."). The undo label was deliberately made **generic rather than strategy-specific** — `HistoryEntry::RootSetting` covers listener IP, port, TLS and log level too, so the handoff's own strategy-specific framing would have been wrong for four of five callers; the dev team read the variant rather than the instruction. Tests assert the key, not the string. The audit the task also required found eleven further mislabelled variants — **D-28**. |
| D-27 | The save-diff drawer's `Discard`/`Save all` row was clipped at 1280×720: `SheetSize::Ratio(0.32)` is shorter than its content, and D-5's relative-offset scroll-snap put position 1 of 3 at offset 0.5, which is not a visibility guarantee. | **Task 036 round 1** (`33505c7`) 2026-11-04. The action row moved **out of the drawer's one scrollable** into a sibling position below a divider — the same shape `Close` already had in `drawer_header` above it — and both fields were excluded from `scroll_snap_target`, so visibility no longer depends on scroll position at all. The sheet ratio is unchanged: the layout remedy was preferred to a taller sheet precisely because a taller sheet would only have postponed the same failure. Frame at the measured 1280×720 (`drawer-discard-whole.png`). |
| D-22 | An overlay could own the whole keyboard model on a screen that never drew it: `shell/view.rs`'s z-order, `order_for`'s override chain and `EscapePressed`'s dismissal chain each wrote the precedence out by hand and had drifted, and the one source that replaced them still answered *which overlay state is set* rather than *which overlay is drawn*. | **MK-023 slices 9 and 10** (`83b5ffc`, `9d405e1`) 2026-11-03. Slice 9 made `App::topmost_overlay()` the one source for the view, `order_for`, `EnterPressed` and `EscapePressed`, with exactly one overlay construct attached per frame — which also settled, at source, that `snora-0.42.0` pushes `dialog` then `sheet` into one `Stack`, so a sheet paints **over** a dialog (this register and `view.rs`'s own comment had both said the reverse; corrected). Slice 10 gated the four workspace-only overlays on `self.view != AppView::Workspace` — the same single test `App::view`'s own match makes, so the two cannot disagree — and drew the confirm dialog, the one overlay legitimately raised elsewhere, over Welcome, Dashboard and the Wizard. Verified by probe and by frame: the four-keystroke Dashboard trap gone (`a1-04`), the dialog drawn over the Dashboard (`b1-02`) and the Wizard (`c1-02`), and cancel restoring the cursor byte-for-byte (`b1-03` ≡ `b1-01`). **Accepted behaviour, recorded so it is not re-filed:** a workspace menu left open survives a trip through the Wizard and reappears on return — *derive, do not clear on transition* was chosen over enumerating six `self.view = …` sites. |
| D-26 | Two sources for each HTTP-method table — `test_rule.rs` and `regions.rs` for the five-method list, `rule_editor.rs` and two more `regions.rs` sites for the six-entry one — so a method added to a view would have had no keyboard activation, silently. | **MK-023 slice 10** (`9d405e1`) 2026-11-03. One `regions::HTTP_METHODS`; `editor_method_group` derives the editor's `"Any"`- and `""`-prefixed variants from it rather than spelling the names again; `len`/`active_index`/`activation_message` and both views read the same constant, with a test per table asserting they agree. |

## Production-integration inputs from M11

Recorded because this repository exists to hand over a trustworthy specification,
not because any of it is scheduled here. Detail:
`.git-exclude/reviewed/2026-09-05-mk060-apimock-6-adoption-review.md`.

- **`TlsCertFile`/`TlsKeyFile` reload classification is owed a correction.** Our
  mapping says `Restart`; apimock-config 6.0.0 says `reload()`. Accepted here as
  stricter-not-wrong, but cert/key rotation is routine in production and their
  RFC 020 removed the restart precisely because it is. An unnecessary restart
  there is a real operational cost, unlike `ListenerPort = 0` which nobody does.
- **New engine capability with no `WorkspacePort` equivalent**, none of it a
  divergence — wholesale gaps: a fifteenth `EditCommand`
  (`UpdateRuleSetStrategy`, per-rule-set strategy override); **sixteen new match
  operators** (`UrlPathOp` 6→11, `HeaderOp` 9→13, `BodyOp` 18→25 — the four
  `Not*` families plus `Regex`/`NotRegex`, `MapHasKey`/`MapDoesNotHaveKey`,
  `StructuralContains`); `RespondPayload.json` as a third response mode; and
  `FileTreeRespectGitignore`. Our operator enums are **strict subsets** of the
  engine's, so the UI cannot express anything the engine will reject — the gap is
  unrealised capability, not risk.
- **`RulePayload.priority: Option<i32>` now matches our own prototype field
  exactly**, narrowing a long-standing `ReferenceGap` to an exact type match. A
  production adapter could wire it through `AddRule`/`UpdateRule` today.
  `weight` remains absent from the engine.
- **`apimock-routing` grew eleven production transitive crates** at 6.0.0 — a
  glob and gitignore-aware directory-walking stack plus a relaxed-JSON parser,
  traced to real new capability. `cargo audit` clean. Our production use of that
  crate is **four items**, none of which needs them; a shipped GUI carries the
  rest regardless. Recorded as a supply-chain measurement, not a complaint.

**A dependency-reduction input, recorded 2026-10-21.** Three unmaintained
advisories — `RUSTSEC-2026-0370/0371/0372` on `zvariant`, `zbus_names` and
`zvariant_derive` — reach us on Linux through iced's **default**
`linux-theme-detection` feature (`iced_winit` → `mundy` → `zbus` 5). apimokka has
no use for it: it offers four explicit presets and reads no system appearance.
Turning the feature off would clear all three and drop the subtree, but
**MK-054's non-goals rule out disabling iced defaults**, so it is out of scope
here. The production project should decide deliberately — it is a free reduction
if it has no system-theme requirement, and a breaking one if it does.

**One further handover input, not from M11.** The production project should
adopt **current** snora rather than inheriting our 0.42.0 pin, and re-verify
appearance when it does. Our pin exists to hold M6's evidence still, which is a
reason with no force once M6 is over. As of 2026-09-12 that means 0.48.0 or
later, which additionally brings compiler-enforced `#![forbid(unsafe_code)]`
across all five snora crates and a published threat model (both 0.47.0) — worth
citing in a production assurance record, and neither worth an upgrade here,
where no release is produced.

## Deferred beyond this roadmap

These remain outside the mockup stabilization programme:

- real `apimock_config::Workspace` file I/O and persistence in production
  targets;
- helper subprocess start/stop/reload/restart control;
- live trace UDS/TCP connection and reconnection;
- **multi-level undo inside the fallback file editor** (full undo stacks).
  MK-038's non-goal deferred this to *"a v2 item in ROADMAP"* that was never
  created; **this bullet is that item**, written 2026-12-04, which closes
  **D-39**. The `text_editor` widget's own in-session editing remains what the
  mockup offers inside the buffer. **Not the same thing as
  [MK-063](./rfcs/done/MK-063-fallback-save-in-history.md)**, which gives
  the *save* one step back through the history that already exists — the owner
  accepted that on 2026-12-04 precisely because it removes an exception rather
  than adding a stack;
- external-edit detection and conflict handling. **Requirement added
  2026-12-04 with MK-063:** whatever production builds must guard the
  **undo-of-save** write on the same terms as the save write. Undo-of-save
  writes known content over a path the application believes it owns — the same
  class of write as Save, reached with less deliberation, since it is one click
  in a banner. The mockup cannot exhibit the case (MK-038's *Disk I/O*
  non-goal), which is exactly why it is recorded here instead;
- remembered workspace/theme/locale/audience preferences;
- editable Rhai scripts and runtime validation. **Security constraint recorded
  2026-08-21:** apimock-rs's threat model notes that `service.middlewares` lists
  Rhai scripts the server compiles and runs, so **a configuration file is
  executable content**. The mockup does not open real files, so this does not
  arise here — but "open a workspace" becomes "open a directory someone sent
  you" in production, which is opening executable content by another name. The
  production integration must settle this deliberately, and apimock-rs has asked
  to be told what it decides;
- drag-and-drop rule ordering and transition animation;
- multi-user synchronization;
- mdBook documentation build and link validation. `docs/src` has no `book.toml`
  or `SUMMARY.md` and is therefore not a buildable book. This is accepted for
  the mockup and is a requirement of the production GUI project;
- ~~continuous integration, including a cross-platform build matrix~~ —
  **no longer deferred; delivered 2026-08-03 by M6's L1 unit** (GitHub Actions,
  three platforms × two toolchains). Struck rather than deleted because the
  entry was cited in M4's and MK-054's reasoning. The production project still
  needs its own, on stronger grounds: path resolution, subprocess lifecycle,
  and a trace transport whose UDS option is unavailable on Windows;
- packaging reproducibility and source-archive-matches-tree validation. These
  are moot under the no-release policy; if an archival snapshot is ever
  requested, note that no validation check exists for it.

They must be reconsidered only after R2, with threat modeling for new file,
process, socket, and script-execution data flows.
