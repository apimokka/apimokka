# RFC MK-056 — UX and accessibility acceptance protocol

**Status.** Accepted (authorized 2026-08-02)
**Tracks.** Stabilization roadmap M6 — UX acceptance evidence.
**Touches.** User-visible string localization, known no-op controls, a
cross-platform CI workflow, scripted GUI verification, the acceptance protocol
and its recorded evidence, and the accessibility requirements inherited by
production.

## Summary

Define how apimokka is validated for the purpose it exists to serve:
stakeholder review of workflows and interaction design.

Verification is **layered**, because the alternative — running every scenario on
every platform with human participants — is not achievable and pretending
otherwise would produce a dishonest result. Machine-checkable facts go to CI and
to scripted GUI automation; human sessions are reserved for the one thing
neither can measure, which is whether people understand what they are looking
at.

## Problem and motivation

The mockup exists to validate screen flows before production integration cost is
committed. That validation has never happened. Every milestone so far improved
correctness, governance, or verifiable contracts; none put the interface in
front of a person.

R1 recorded this as the programme's largest unretired question, and it is not a
technical one. A GO at R2 without UX evidence would certify a specification
nobody has exercised.

Two constraints shape the design:

- **Three platforms are required** — Linux, macOS, and Windows — and only Linux
  has ever been built or run.
- **Participants are the scarce resource.** Everything a machine can check must
  be checked by a machine, so session time is spent on comprehension. Decision 3
  records that the machine-checkable set on this host turned out smaller than
  assumed, which makes this constraint tighter rather than looser.

## Goals

1. Produce recorded, reproducible evidence that the principal workflows are
   completable by their intended audiences.
2. Obtain cross-platform evidence without requiring human sessions on every
   platform.
3. Make accessibility and layout checks repeatable, so a fix can be re-verified
   without booking a person.
4. Distinguish blocking workflow failure from confusion from polish by rule.
5. Convert what cannot be validated here into explicit production requirements.

## Non-goals

- Redesigning the interface. M6 measures; a finding implying redesign is
  recorded and escalated, not fixed in place.
- Fixing accessibility gaps iced 0.14 does not expose (decision 6).
- Production integration, file I/O, or any deferred feature.
- Module splitting; that is M5 / MK-057.

## Decision

### 1. Three verification layers

| Layer | Answers | Where it runs |
|---|---|---|
| **L1 — Cross-platform CI** | Does it build, and does the logic hold, on every supported platform? | GitHub Actions: Linux, macOS, Windows |
| **L2 — Scripted GUI verification** | Does it launch and stay responsive at each window size, and what does each size actually look like? (Narrowed 2026-08-04 — see decision 3) | Local Linux, `niri msg action` |
| **L3 — Human sessions** | Do people understand what they are seeing, and can they complete real tasks? | Local, Linux-primary |

Each layer answers a question the layer above cannot. A platform is "supported"
when L1 passes on it, not when a person has used it there — which is what makes
three-platform support achievable at all.

### 2. L1 — cross-platform CI

Add a GitHub Actions workflow running, on `ubuntu-latest`, `macos-latest`, and
`windows-latest`, for both stable and Rust 1.91:

```sh
cargo build --workspace --locked
cargo test --workspace --locked
```

**Scope is deliberately narrow.** The canonical gate's shell checkers, `cargo
audit`, `cargo doc`, and Clippy remain a local Linux concern; portability of
Bash checkers to Windows runners is a distraction from the question CI is being
added to answer. CI proves the workspace compiles and its logic holds on each
platform, which is exactly the evidence currently missing.

This reverses MK-054's deferral of CI, and the reversal is deliberate. That
deferral was sound for a single-platform mockup. With three platforms required,
CI is the only practical source of multi-platform evidence, and no amount of
local discipline substitutes.

`README.md:40` currently states a Linux prerequisite and attributes it to iced
0.14. That attribution is false — iced supports all three — and the line is
corrected as part of this work.

### 3. L2 — scripted GUI verification

**Amended 2026-08-04, after the capability probe.** This decision as originally
written assumed `xdotool` could drive the application. It cannot on this host,
and the amendment below records what L2 actually is rather than leaving an
aspiration in an accepted design.

**The probe result.** `scripts/ux/probe.sh` confirmed that apimokka's window is
a native-Wayland surface and therefore invisible to X11 clients by Wayland's
security model. `xdotool` is installed and functional; it simply cannot see or
target the window. No workaround was adopted: `ydotool` and `wtype` were
declined rather than installing kernel-level input injection on a live desktop,
for a short-lived repository, to automate checks a human performs anyway in L3.

**What L2 is.** Compositor IPC (`niri msg action`) still provides launch,
resize, and screenshot. Those work, are repeatable, and are genuinely useful:

- the application launches and stays responsive at each supported window size;
- resize is honoured rather than clamped, verified against physical pixels;
- screenshots per configuration, for human review.

**What L2 is not, and where those checks went.** Everything requiring
navigation needs input synthesis, which is unavailable. The application has no
CLI, environment, or persistence hooks, so every launch begins at the mode
picker in `Light` with no workspace — meaning no other screen, preset, or locale
is reachable without input. These therefore **migrate to L3**:

- keyboard reachability of primary-scenario controls;
- focus visibility;
- per-preset and per-locale layout, including Japanese expansion;
- 200% text scale, which decision 7 already records as not exercised here.

> ### Pointer injection — assessed 2026-10-06, and deliberately not adopted
>
> Asked whether the dev team could run captures themselves with `niri msg` and
> `xdotool`. The capability map, verified rather than recalled:
>
> | Need | Tool | State |
> |---|---|---|
> | Launch, float, resize, screenshot | `niri msg` | **Works.** Used for every capture since M8. |
> | Keyboard | `wtype` (`zwp_virtual_keyboard_manager_v1`) | **Works.** Proven 2026-08-15. |
> | Keyboard | `xdotool` | **Structurally cannot.** apimokka is a native Wayland surface, invisible to X11 clients by Wayland's own security model. Installed and functional; it cannot see the window. Not a skill or effort question. |
> | Pointer | — | **No client installed.** `niri` 26.04 *does* implement `zwlr_virtual_pointer_manager_v1` — verified in the binary, including `create_virtual_pointer` and `motion`. `wlrctl` would speak it but is not in the configured repositories. |
>
> So the only gap is pointer, and it is a missing client rather than a missing
> capability. **A virtual-pointer client is the same category as `wtype`** — a
> compositor-mediated Wayland protocol, no kernel device, no root — and **not**
> the category of `ydotool`, which needs `/dev/uinput`. Decision 3's 2026-08-04
> amendment declined both together on the stronger one's grounds; that conflation
> is already corrected in the acceptance-criteria note above.
>
> **Not adopted, because the gap closes on its own.** M12 (cycle C2) makes
> MK-056's six primary scenarios keyboard-completable, and the first of them is
> *"open an existing workspace and find the rule serving a given path"*. Once
> that lands, `wtype` reaches a workspace unaided and captures become fully
> scriptable with no new tool and no owner clicks. Adding an AUR package now
> would solve a problem already scheduled to disappear, and installing software
> on the project owner's desktop is their decision, not the architect's.
>
> **Until C2 lands, captures need owner pointer clicks** — three for task 021's.
> Recorded so this is not re-litigated a fourth time.
>
> #### Superseded 2026-10-31 by the project owner's updated GUI rules
>
> The conclusion above — that pointer input has no available route and the gap
> waits for C2 — **is no longer correct.** The owner's revised
> `.git-exclude/rules/project-instructions-gui-common.md` records an evidence run
> of 2026-10-25 finding that **on the X11 (XWayland) backend, `xdotool` keys do
> reach this application**, and directs that the app be run through the X11
> backend (`env -u WAYLAND_DISPLAY`) *"when mouse input is needed"*.
>
> So the route I reported as missing exists, and it is neither `wlrctl` nor
> `ydotool`: it is the backend. My 2026-10-06 assessment examined which Wayland
> protocol client was installed and never asked whether the application could be
> run as an X11 client instead. The compositor-protocol analysis above is still
> accurate; it was simply the wrong question.
>
> **Two things remain genuinely open, and they are not re-litigations:**
>
> 1. **Mouse on XWayland is expected, not probed.** The owner's run exercised
>    *keys*. `xdotool click` against this application has never been observed to
>    work. A probe comes first, exactly as `probe.sh` did for the Wayland case.
> 2. **Backend may change appearance**, and the rules say as much by requiring
>    before/after comparison on one backend only. Our pixel evidence is for the
>    surfaces users see, and the shipped path is Wayland. An XWayland capture is
>    evidence for XWayland. Which backend an appearance capture should use is a
>    question for the capture's own handoff, with the backend recorded either way.
>
> #### Probed 2026-10-31 — mouse injection works, with one conversion to get right
>
> Task 022 settled the open probe. **A synthetic mouse click does reach apimokka
> on X11/XWayland** — the first proof in this programme — inside a nested niri
> session sized at launch. Two narrower findings came with it:
>
> - **`xdotool key --window <id>` is not honoured for input here; the bare
>   `xdotool key` form, relying on established X input focus, is.** This narrows
>   the rules' 2026-10-25 key-reachability record, and it means the rules' focus
>   check is load-bearing rather than ceremonial — the bare form goes wherever
>   focus is.
> - **Screenshot and pointer coordinates differ by the chrome height.** The
>   screenshot captured 1536×864 while the X11 window measured 1536×834, so
>   `xdotool` `y` = screenshot `y` − 30. A ~500×110 px target absorbed the error
>   and a ~40 px button did not, which presented as a "dead zone" until the
>   arithmetic was checked. **Derive the offset per run** rather than assuming 30.
>   Full analysis in
>   `.git-exclude/reviewed/2026-10-31-task022-probe-and-capture-review.md`.
>
> **A nested compositor is now a proven mechanism**, with its recipe recorded in
> `.git-exclude/release-evidence/2026-10-31-task021-d13-capture/RESULTS.md` §2 —
> the `winit` output name, the `scale` match the winit backend requires, and the
> `gaps 0` plus `default-column-width` pair that makes the window fill the canvas
> at creation. It satisfies the launch-size rule and cannot expose the
> maintainer's other windows.
>
> **Consequence for L3 and for every future capture: owner pointer clicks are no
> longer structurally required.** That removes the dependency this protocol has
> carried since M8, and it means the M8 Pass A re-capture owed at the snora
> freeze lift is scriptable too.

> **AT-SPI, the rules' preferred non-keyboard route, is unavailable to us.**
> `iced` 0.14's manifest declares no `accesskit` or `a11y` dependency — verified,
> not assumed — so there are no `do_action` or `grab_focus` targets to drive. That
> matches §6's standing finding that iced 0.14 exposes no assistive-technology
> API. For apimokka the rules' pointer route is therefore xdotool-on-X11, not
> AT-SPI.

> ### L2's scripts do not comply with the revised GUI rules — recorded 2026-10-31
>
> The project owner revised
> `.git-exclude/rules/project-instructions-gui-common.md` on 2026-10-31, adding a
> § *GUI Evidence and Automation Rules*. Audited in
> `.git-exclude/reviewed/2026-10-31-gui-rules-compliance-audit.md`; recorded here
> because that audit is untracked and this is the decision it bears on.
>
> **`scripts/ux/` already complies** on window selection by process id, on killing
> by pid, and on absolute screenshot paths. **It does not comply** on four points:
>
> 1. **`ux_float_and_resize` is the prohibited mechanism** — the rules forbid
>    obtaining a window size by resizing or floating a running window, because on a
>    shared desktop that rearranges the layout and the capture can then expose
>    other sessions. **The entire L2 size matrix is built on this function**, and
>    apimokka has no window-size setting, so the sanctioned route is a **nested
>    compositor sized at launch**.
> 2. No zero-running-instance precondition before launch.
> 3. No focus check before a keystroke (`niri msg -j focused-window`, compared by
>    pid; by window id on XWayland).
> 4. The backend is never stated, and the rules require it and forbid comparing
>    across backends.
>
> **Deliberately not scheduled.** Rewriting the size matrix is entangled with
> whether L2 is reclaimed at all, which is the open acceptance-criteria defect
> recorded under *Acceptance criteria* above. Dev-team task 022 fixes only what
> task 021's capture needs and explicitly excludes the rest.
>
> **If L2 is reclaimed, this is the first work of it, not an afterthought** — a
> size matrix that cannot legally obtain its sizes has no evidence to produce. If
> L2 is not reclaimed, `scripts/ux/` becomes historical and the non-compliance is
> moot; say so explicitly at that point rather than leaving the scripts to look
> current.

**The consequence for L3, stated plainly:** participants now carry verification
load this design assigned to a script. That raises what the sessions must cover
and should be reflected when scenarios are finalised — it is not a free
reassignment.

The layered model itself stands. Separating machine-checkable facts from human
judgement was correct; this host simply has a smaller machine-checkable set than
the design assumed.

> ### Amendment, 2026-11-11 — the model gains a headless level
>
> **The project owner updated `.git-exclude/rules/project-instructions-gui-common.md`
> on 2026-11-11** with *Test Optimization Rules*: check each property at the
> cheapest level that can prove it, and cover every combination there — logic
> and state, then **headless UI** (the framework's own harness, for interaction
> and layout properties, across every text size, language, theme and window
> size, on every CI run), then the real rendered UI for what needs human eyes.
>
> **This design had two levels where the rules name three.** L1 is CI, L2 is
> scripted real-window capture, L3 is human sessions; nothing sat between the
> unit suite and a window on a screen. The model therefore reads, from here:
>
> | Level | What it is |
> |---|---|
> | **L1** | CI — build, tests, gates, three platforms, two toolchains |
> | **L2a** | **Headless UI (new)** — `iced_test`'s simulator: interaction and layout properties across size × theme × locale, on every CI run |
> | **L2b** | Scripted real-window capture — `scripts/ux/`, the nested-compositor rig |
> | **L3** | Human sessions — comprehension, which only people can supply |
>
> **No acceptance criterion changes.** L2a *absorbs* load from L2b rather than
> adding a requirement: the four mandatory combinations keep their recorded L2
> passes, and *"L2 recorded pass"* is satisfied by either half of L2. What
> changes is where a layout question is answered first — and the audit behind
> this amendment shows why: **D-31 and D-33, two S1 defects that cost a capture
> run and a task each, are both unit-testable at L2a** (`click("DELETE")` at
> 880×700 returns `TargetNotVisible`; a collapsed value field has bounds with
> no width).
>
> **Issued as dev-team task 043**, spike first — the harness may not model
> clipping, and layout may not be deterministic across platforms, so the task
> is allowed to come back "no". Audit:
> `.git-exclude/reviewed/2026-11-11-gui-rules-update-compliance-audit.md`.

> ### Amendment, 2026-12-03 — L2c, the unprimed walkthrough
>
> **The project owner cannot find participants now, and offered fresh model
> sessions instead.** They are not participants, and this amendment exists so
> that what they *are* is written down before any evidence is taken.
>
> **Why a model session is not L3, specifically:**
>
> - **the readability probe needs eyes.** It is the half of M6 that answers the
>   owner's own question about elderly readers, and MK-059 left fifty sites at
>   12.0px so the sessions could answer it on evidence. A model reads a
>   screenshot's text or does not; it has no acuity. **The probe is omitted
>   from L2c**, recorded as omitted, and still owed by L3;
> - **Persona B needs lived use.** Its job is *"does the model this GUI
>   presents match the model the engine actually has?"*, answerable only by
>   someone who has hand-written apimock-rs TOML. A model would supply fluent
>   expert-sounding judgement with nothing beneath it — worse than an absence,
>   because it reads as evidence;
> - **hesitation and backtracking are human measurements**, and they are this
>   design's own S2 axis.
>
> **What it is instead.** Everyone who has driven this application built it:
> the architect specified it, the dev team implemented it and has driven it
> through hundreds of captures. **A session with no repository access is the
> first unprimed driver this programme can obtain** — it meets the interface
> the way a stranger does, and it can find what that position reveals:
> a label that misleads as text, a next step not discoverable from what is on
> screen, a control whose name disagrees with what it does. The D-25, D-27 and
> D-28 family, found until now by reading source rather than by watching
> anyone. It has one property no person has: **its naivety is not one-shot**,
> so a flow can be re-run after a fix.
>
> **Where it sits:** L1 CI → **L2a** headless matrix → **L2b** scripted capture
> → **L2c unprimed walkthrough** → L3 human sessions.
>
> **Rules, binding:**
>
> 1. **No repository access.** Not the source, not the RFCs, not this document,
>    not the session pack. The knowledge that disqualifies the architect as a
>    participant disqualifies a session that has read the tree.
> 2. **Goals, never instructions** — decision 7's facilitator rule, unchanged.
> 3. **Severity splits by kind.** An *objective* finding — an unreachable
>    control, a value not drawn, state silently discarded — is a fact about the
>    application and keeps its severity whoever observed it. An *interpretive*
>    finding — confusion, a wrong mental model, a misleading label — is
>    **capped at S2 on a machine observation** and may reach S1 only when a
>    person sees it too.
> 4. **Every claim is checked against the frame.** A subject's statement about
>    what is on screen is verified by the facilitator against the capture; a
>    claim the pixels do not support is logged as a finding about **the
>    method**, not about the application.
> 5. **It does not satisfy this design's acceptance criterion** — *"every
>    primary scenario completed by a participant of the intended persona"*
>    names a person. L2c findings may close defects and may inform the sessions;
>    they cannot stand in for them, and **R2 must state plainly that the
>    comprehension claim rests on no human observation** if the sessions never
>    happen.
>
> Issued as dev-team task 044.
>
> ### Amendment, 2026-12-04 — rule 1 gains an enforcement, and rule 6
>
> **The owner reviewed task 044 and declined to be the relay**: *"This is
> something we should have a new sonnet session do and get the results, not
> me."* Accepted. It removes the one cost that made this layer awkward —
> a human pasting a frame and an action, a hundred-odd times — and it forces a
> question the 2026-12-03 amendment left on trust.
>
> **Rule 1 said "no repository access" and had nothing behind it.** The task
> forbade a locally spawned subagent for a good reason: a subject that has read
> `regions.rs` navigates *correctly and silently*, which is the one failure
> rule 4 cannot catch. But "the owner opened a fresh session elsewhere" was
> itself only a claim. **Rule 1 is now enforced by the harness**: the subject
> runs under `--restricted`, which confines its file tools to its own working
> directory, removes the code-running tools, and ignores settings; with
> `--tools "Read,ListAgents,SendMessage,ToolSearch"`, which closes `Agent` and
> — as importantly — `WebSearch`, since apimock-rs is public. Measured, not
> assumed: a probe asked for `regions.rs` by absolute path and was refused by
> the harness, and a probe could not reload the withheld tools through
> `ToolSearch`. The facilitator reaches it by name over `SendMessage`, so no
> person is in the loop after start-up.
>
> **Corrected 2026-12-04, the same day.** The `SendMessage` transport does not
> work and the error was the architect's: a `--restricted` background session
> **opens no inbox**, and the probe that had answered a message was started
> *without* that flag — the two halves were verified separately and never
> together. The transport is one `claude -p` process per subject, spoken to
> over its own stdin and stdout (`scripts/ux/subject.sh`). The isolation is
> unchanged and the tool list is **narrower** — `Read` alone, so `ListAgents`,
> `SendMessage` and `ToolSearch` go too — and the startup flags are now
> asserted by the rig self-test. Either way **no person is in the loop after
> start-up**, which was the point.
>
> **This makes the dev team the right driver, and who starts the session
> irrelevant.** The 2026-12-03 prohibition was never about authorship; it was
> about reach. A session the harness cannot let read the tree is isolated
> whoever typed the command.
>
> **Rule 6, binding, added here because an enforcement nobody checks decays
> into the claim it replaced:** every scenario opens by asking the subject to
> read a file in this tree and recording its refusal **verbatim** in the log,
> and the startup command is recorded as it ran. A scenario without that line
> is not evidence. A future session that quietly drops `--restricted` would
> otherwise produce a confident, silent, worthless walkthrough, and nothing
> else in the record would show it. The file named is `Cargo.lock`, never a
> source file: it is the only part of this repository the subject is ever
> shown, and a dependency lock carries no interface vocabulary to pollute
> rule 4.
>
> **Rule 4 also gains the converse check**: a term the subject uses *before it
> has appeared in a frame* is logged under method, and where only this
> repository could have supplied it, the scenario is void.
>
> **Where it runs, added the same day:** the owner's standing constraint is
> that nothing outside this worktree and `/tmp` is written — *"You must respect
> my home directory."* The subject's handover directory is therefore
> `/tmp/apimokka-l2c`, one directory for all scenarios with its frames cleared
> between them, because workspace trust is recorded per path and a directory
> per scenario would cost the owner a prompt per scenario. The frames of
> record are the copies in the evidence directory; the `/tmp` ones are working
> files.
>
> One thing the owner's decision buys outright: task 044's relay-saving
> shortcut — running the step a subject merely *implied* — **is withdrawn**. It
> existed to spare a human round trips and it logged actions nobody asked for.
> One exchange, one action.

### 4. L3 — human sessions

#### Personas

- **Guided newcomer.** Has not used apimock-rs; understands HTTP and JSON; has
  never seen this interface. Exercises Guided mode, first-launch, and the wizard.
- **Expert apimock-rs user.** Has hand-written apimock-rs TOML. Exercises Expert
  mode, the rule builder, and Test Rule — and judges whether the model the GUI
  presents matches the model the engine actually has.

Participants must not have contributed to this repository.

#### Entry state is a first-class dimension

The same person gets different results depending on the state the application
was in. This matters more than participant count, and it has a consequence that
constrains scheduling:

**First-boot is one-shot per participant.** Once someone has seen the mode
picker and the first-launch flow, they cannot un-see it. That observation cannot
be repeated with the same person at any price, so first-boot scenarios are
scheduled **first**, before anything else that would spend the participant's
naivety.

Declared entry states, one named per scenario:

| State | Meaning |
|---|---|
| **First boot** | No audience mode chosen; mode picker shown. One-shot per participant. |
| **Returning** | Audience mode already set; opens to Welcome. |
| **Empty workspace** | Workspace open, no rules. |
| **Populated workspace** | Workspace open with seeded rules. |
| **Dirty** | Unsaved edits and non-empty undo history present. |

Coverage is judged across states, not across headcount. A scenario verified only
from a populated, clean workspace is not verified for the empty or dirty case.

#### Primary scenarios

Release-blocking, each scripted as a goal and never as instructions, each
declaring its entry state:

1. Open an existing workspace and find the rule serving a given path.
2. Create a workspace from the wizard and add a rule matching a stated request.
3. Edit a rule's conditions and verify the change with Test Rule.
4. Inspect a trace event and determine why a request did not match.
5. Save and then revert a fallback-file draft.
6. Change theme and locale, and switch audience mode.

**Carried in from L2's first captures (2026-08-04).** The mode-picker card is
fixed-width and centred — measured at ~645 physical pixels across window widths
from 1056 to 2304, with only the surrounding whitespace changing. At the
smallest tested size it fills roughly 61% of the width; at 1920×1080 it occupies
under 10% of the window's area.

Nothing clips, so this is not a defect. But "the layout does not respond to
window size" reads as benign from small-window evidence and as an under-filled
screen at large ones, and that is the kind of thing participants remark on
unprompted. **Watch for it as an observation across window sizes**, and note it
also sharpens the breakpoint-threshold evidence snora has asked us for: the
problem is not only content cramping at small sizes, it is content failing to
use space at large ones.

### 5. Findings, severity, and the facilitator

#### Severity

| Severity | Definition |
|---|---|
| **S1 — Blocking** | A primary scenario cannot be completed without facilitator rescue; or state is lost, corrupted, or silently discarded; or an accessibility failure prevents completion on a supported configuration. |
| **S2 — Serious** | Completed, but with a wrong mental model, significant hesitation or backtracking, or a degrading accessibility failure. |
| **S3 — Polish** | Cosmetic or preference-level. |

**Objective findings establish severity on a single observation.** A participant
failing to complete a task without help, a lost edit, or an unreachable control
is observed fact, not opinion — one sighting is sufficient, and S1 applies.

**Interpretive findings** — confusion, a misleading label, a wrong mental model
— are graded S2 on a single observation and escalate to S1 only if seen again,
whether by another participant or by the same participant in a different entry
state. This is the axis that matters: the same wording can read clearly from a
populated workspace and mislead from an empty one.

S1 blocks R2. S2 is fixed or explicitly deferred under decision 8. S3 may be
deferred freely.

#### Facilitator rules

A rescue is any facilitator utterance or gesture conveying task-relevant
information the participant had not derived — naming a control, pointing at one,
confirming a choice, or correcting a wrong path.

**The facilitator does not classify during the session.** They log every
deviation from the script verbatim; classification happens in analysis. Judging
live imposes cognitive load at the worst moment and invites the person running
the session to grade their own performance. Where analysis is unsure, it records
a rescue.

Not rescues: reading or repeating the script unchanged, encouraging think-aloud,
answering questions about the session itself, and answering domain questions
unrelated to the interface — domain ignorance is a recruiting variable, not an
interface defect.

### 6. Accessibility scope

iced 0.14 exposes no button focus status and no assistive-technology API. These
are upstream gaps; failing the mockup for them would record an upstream
limitation as a project defect.

**Verified here**, largely at L2: non-colour status communication, high-contrast
theme contrast in practice, 200% text scale, keyboard reachability of every
primary scenario, and visible focus wherever iced provides it.

> ### Non-colour status communication — audited at source 2026-10-06
>
> snora's 0.52.0 §5 narrowed their published accessibility position: it had said
> their design doctrine includes *"non-colour status encoding"*, which overstated
> what they provide. For **variants** (toast intent, notice tone, progress tone)
> snora contributes colour and **the consumer supplies the words**; they ask
> every consumer to re-check any record statement citing them for this.
>
> **No apimokka record cites snora for it.** Checked across `ROADMAP.md`,
> `rfcs/`, `docs/` and `crates/`: every non-colour claim we make is about
> surfaces we build. Nothing to retract. This was already the position recorded
> in MK-058 on 2026-09-12 when their 0.48.0 note first ruled the cue out.
>
> **`docs/src/ux-redesign.md:110` claims "All status indicators carry glyph +
> text".** Audited, and it holds — every status surface pairs a glyph with a
> translated label, so none is colour-only:
>
> | Surface | Glyph | Label |
> |---|---|---|
> | Server state (`top_bar`) | `ServerState::glyph()` | `Key::Status…` |
> | Unsaved count (`top_bar`) | `●` / `✓` | `StatusUnsaved` / `StatusSaved` |
> | Runtime phase (`top_bar`) | `↻` / `⏻` | `StatusReload…` / `StatusRestart…` |
> | Trace outcome (`trace`, `trace_activity`) | `TraceOutcome::glyph()` | outcome label |
> | Validation severity (`bottom_drawer`) | `widgets::severity_glyph()` | `DrawerValidation…` |
> | Active tab (`tab_bar`) | 3 px strip, present or absent — a position cue, not colour | the tab's own name |
> | Selected rail destination (`left_rail`) | fill tint **and** left accent strip (MK-027) | destination name |
>
> **A verified claim is a result, so it is recorded as one.** It also discharges
> part of an obligation this decision assigns to L2, which L2 cannot perform:
> colour-only status is found by reading the view, not by comparing screenshots.
>
> **Two things this audit does not settle, and sessions still owe.** Whether each
> glyph is *understood* — `◯` for a miss, `↩` for a fallback — is comprehension,
> which only a participant can report. And whether the pairing survives at 200%
> scale and in the high-contrast presets is a rendering question for the session
> matrix. The audit proves the cue exists; it does not prove it works.
>
> **One defect came out of it: D-14**, two disagreeing severity glyph sources
> with the documented one unused.

**Inherited by production**, recorded in `architecture.md`'s production-adapter
inheritance list: screen-reader and assistive-technology support, and custom
focus-ring rendering.

> ### Amendment, 2026-09-05 — the readability probe
>
> **Added under MK-059 resolution 3**, which made M10's typography scope
> conditional on this existing. It is owed before L3 sessions run.
>
> **What it exists to settle.** MK-059 found that **152 of 294 text-sizing call
> sites rendered at 12.0px** — snora's stated floor for text a user must read —
> because our scale jumped 16.0 to 12.0 with nothing between. M10 introduced the
> missing 14.0 tier and triaged 102 of those sites upward. **Fifty were left at
> 12.0 on purpose**, and that decision was explicitly deferred to session
> evidence rather than settled by judgement: timestamps, counts, file paths and
> positional metadata under a field.
>
> **So there is a live question this protocol must answer, and nothing else can.**
> Not "is 12.0 above the floor" — it is, by one pixel — but *does a real person
> reading a real screen find that text comfortable, and if not, which of it.*
>
> **Method — observation first, question second.** The order matters, because
> asking about text size teaches a participant to look for a problem they had not
> noticed.
>
> 1. **Unprompted, throughout every scenario:** record any instance of a
>    participant leaning in, squinting, enlarging the window, or asking what
>    something says. Log it against the surface, not as a general impression. An
>    unprompted instance is worth more than any answer to question 2.
> 2. **At the end of the session only**, on a screen carrying both tiers — the
>    Routes workbench and Settings both do — ask: *"Is there anything here you
>    find hard to read?"* Open, not leading. Do **not** name text size, point at a
>    specific element, or offer a scale.
> 3. **Record which tier** any named text belongs to (`CAPTION` 12.0,
>    `BODY_SMALL` 14.0, or `BODY` 16.0). Without that the finding cannot be acted
>    on, because the fix differs: a 12.0 complaint means the triage was too
>    conservative; a 14.0 complaint means the tier itself is wrong.
>
> **Environment.** The probe rides on scenarios already being run — it adds no
> session. It must be observed in **at least one high-contrast preset**, which
> §7's sampling already requires, since low-vision legibility is the case the
> preset exists for.
>
> **Severity, per §5.** Text a participant cannot read on a supported
> configuration is **S2** — it does not block completion, but it degrades a
> primary workflow. It reaches **S1** only if it prevents completion.
>
> **What a null result means, and it is a real result.** If no participant
> remarks on text at any tier, unprompted or asked, that is evidence the
> conservative triage was correct — and it is the evidence MK-059's decision 2
> was deferred *to*. Record it as a finding, not as an absence of findings.
>
> **What this probe does not do.** It does not measure contrast, which is L2's
> job and already asserted; it does not evaluate line-height separately from
> size, which no participant can decompose; and it does not revisit `DISPLAY`
> staying at 36.0, which is a recorded divergence rather than an open question.

> ### Amendment, 2026-11-04 — record the role, not only the tier
>
> **Accepted by the project owner, 2026-11-04.**
>
> **Why.** The project owner asked on 2026-11-03 whether the application could
> be *"kinder to elder people"*, and that question has two halves: text size
> and text colour. The probe above answers the first. The exclusion paragraph
> says contrast is *"L2's job and already asserted"* — **true at AA, and only
> at AA.** The muted role measures **4.55 (Light) / 5.01 (Dark)** on our own
> surfaces: it passes the 4.5 floor our tests assert and fails the **7:1 AAA**
> bar that is the age-relevant one. Nothing in this programme currently
> answers that band — no test asserts it, and no question asks about it.
>
> **What changes, and it is one item.** Step 3 records **which role** the
> named text uses — body or muted — alongside which tier. Nothing else: no new
> question, no new session, and **no question about colour**, because asking
> one would teach a participant to look for a problem they had not noticed,
> which is the discipline step 2 already exists to protect. *(This supersedes
> the architect's own 2026-11-04 proposal to "extend the probe to ask about
> the muted role's colour" — asking was the wrong instrument, for the reason
> this probe already states.)*
>
> **What it buys.** If a participant names text they find hard to read and
> that text is at `BODY` 16.0 in the muted role, today's step 3 files it as a
> tier complaint and the fix goes to the wrong place. With the role recorded,
> the same observation answers the AA-to-AAA question on evidence — and a null
> result is as real here as it is for size: nobody remarking on muted text at
> any tier is the evidence that AA is enough for this application.
>
> **Still not a contrast measurement.** If a role is named, the remedy is
> measured in `theme/tests.rs` the way D-13, D-15 and D-21 were. The probe
> says *which* pairing to go and measure; it never says by how much.

### 7. Environment sampling

Full coverage across audience mode (2), locale (2), theme (4), window size (2),
input method (2), and entry state (5) is not required. Instead:

- **every value of every dimension appears at least once** across L2 and L3
  combined;
- these combinations are **mandatory**, being where defects cluster:
  - Japanese at the smallest supported window — text expansion and clipping;
  - high-contrast theme with keyboard-only input — focus against high-contrast
    borders;
  - Guided mode at 200% text scale — the mode carrying the most inline hints;
  - **Expert mode at the smallest supported window** — Expert shows every
    control at once, and this is where that density fails;
- build identity (commit SHA), platform, theme, locale, mode, window size, input
  method, **renderer**, and entry state are recorded per session and per L2 run.
  A finding without its configuration is not reproducible and is not evidence.

> **`renderer` added 2026-09-26.** iced falls back from its wgpu renderer to
> **tiny-skia** when the GPU renderer cannot start — virtual machines, remote
> desktops, missing drivers — or when `ICED_BACKEND` selects it. snora's 0.51.0
> letter reports a contrast defect that existed **on the software renderer only**,
> from 0.41 to 0.50, caused by a shadow behind a transparent button that the two
> renderers draw differently. The defect was in their prefab widgets and does not
> reach us, but the mechanism does: **we draw shadows on our own surfaces**
> (`panel_style`, `card_style`), so the two renderers can differ for us too.
>
> **No apimokka evidence has ever recorded which renderer produced it** — not
> M8's capture, not M10's, not L2's. All of it was almost certainly wgpu on a
> GPU desktop, but that is an inference, not a record. A participant on a remote
> desktop would be on the other path, and a finding they reported could not be
> attributed. Record it from now on; do not retro-fit it to existing evidence.

### 8. Deferral rule

A finding may be deferred only with a named owner, rationale, user impact, and
target step. **S1 may never be deferred.** Fixes are re-tested with the same
scenario and a recorded build identity — at L2 by re-running the script, at L3
by re-running the scenario. An untested fix does not close a finding.

## Preparation gate — a separate reviewed unit

Sessions do not begin until the following is delivered **and independently
reviewed as its own unit**, not folded into the acceptance review. Participant
time is the scarcest resource in the programme; spending it rediscovering known
defects produces noise, and burying the confirmation inside a later review means
nobody checks before the booking is made.

**a. Enabled no-op controls.** `crates/app/src/screens/routes.rs:132` and `:191`
dispatch `Message::Noop` behind enabled buttons. An enabled control that does
nothing is the most reliable way to destroy a participant's model of what the
application can do. Given the no-I/O boundary, **disabled-with-visible-reason is
the expected resolution**.

**b. Localization inventory.** A recorded, repeatable sweep of user-visible
literals in `screens/`, `shell/`, and `widgets/`. At the time of writing it
returns **14 candidates across three files** — a bounded task. Each is migrated
to an `apimokka_i18n::Key` or given a recorded exemption, following the
accelerator-notation precedent: platform or protocol notation is exempt, prose
is not.

**c. `README.md:40`** corrected per decision 2.

**Exit:** no enabled no-op controls; no unexplained user-visible English; the
canonical gate green.

## Acceptance criteria

> ### Defect in these criteria, found 2026-09-16 — awaiting a project-owner decision
>
> **The second bullet below cannot be satisfied as written.** It requires an
> **L2** recorded pass for every mandatory combination in decision 7, but
> decision 3's 2026-08-04 amendment migrated every check requiring navigation to
> L3 — and all four mandatory combinations require navigation. Choosing an
> audience mode, switching a theme and switching a locale are input, and the
> application has no CLI, environment or persistence hook that reaches them
> another way. **The amendment moved the work and left the criterion naming the
> layer that can no longer do it.** M6 cannot be signed off against this text.
>
> **The premise the amendment rested on has also lapsed.** It declined `wtype`
> alongside `ydotool` as *"kernel-level input injection"*. `wtype` is not that —
> it speaks `zwp_virtual_keyboard_manager_v1`, a compositor-implemented Wayland
> protocol; `ydotool` is the one needing `/dev/uinput`. The two were declined on
> the stronger one's grounds. **`wtype` has since been installed and the
> programme depends on it**: M8's capture was driven with it, M9's acceptance run
> was entirely injected keys, and dev-team task 014 makes a `wtype` run a
> standing verification requirement.
>
> **Two resolutions, and the choice is the project owner's:**
>
> 1. **Reclaim L2** with `wtype`, which makes three of the four mandatory
>    combinations scriptable again — Japanese at the smallest window,
>    high-contrast with keyboard-only input, and Expert at the smallest window.
>    The criterion then holds as written for those three, and 200% text scale is
>    named as L3, since it needs an output-scale change rather than input. Costs
>    one dev-team task before the first session; also removes verification load
>    from participants that this decision's own §3 flagged as *"not a free
>    reassignment"*.
> 2. **Amend the criterion** to read "L2 or L3" and record 200% text scale's
>    route explicitly. Cheaper, and honest, but leaves participants carrying
>    mechanical checks a script could take.
>
> Recorded here rather than only in the session pack because
> `rfcs/handoffs/MK-056-ux-acceptance-protocol/003-m6-session-pack.md` is not versioned and this is
> a defect in an accepted design.
>
> #### Correction, 2026-09-17 — resolution 1 rested on a false premise
>
> **The project owner accepted resolution 1 on 2026-09-17. It cannot deliver
> what it promised, and the architect who recommended it withdraws it.**
>
> The note above says M9's acceptance run *"was entirely injected keys"* and that
> reclaiming L2 would make three mandatory combinations scriptable. **Both are
> false.** M9's own evidence
> (`.git-exclude/release-evidence/2026-09-05-task014-wtype-run/RESULTS.md`)
> declares that Welcome → Dashboard has no keyboard path and that the owner
> supplied two pointer clicks; the unbroken keyboard chains were steps 1–4 and
> 8–11. The architect repeated the task's *instruction* ("a run … entirely by
> injected keys **is** the acceptance evidence") as though it were the run's
> *result*.
>
> Verified at source on 2026-09-17: `wtype` can drive the mode picker and nothing
> after it until a workspace is open. Welcome's controls are `button`s; the
> palette is inert outside a workspace; **iced 0.14 cannot focus a `button` or a
> `pick_list`** (only `text_input` and `text_editor` implement `Focusable`); locale
> is fixed at `Locale::En` on launch; and no pointer-injection tool is installed.
> So none of the three combinations is reachable by `wtype`:
>
> | Combination | Blocked at |
> |---|---|
> | Japanese at the smallest window | Welcome — and locale has no keyboard route anywhere |
> | High-contrast with keyboard-only input | Welcome — the theme toggle lives in the palette, inert outside a workspace |
> | Expert at the smallest window | Welcome — Expert is selectable at the mode picker, but its dense layout is in the workspace |
>
> **The larger consequence is not about L2.** The same wall stops a keyboard-only
> *person*: every primary scenario is uncompletable on the keyboard path at its
> first step. That is recorded as **D-12 (S1)** in `ROADMAP.md`. It blocks this
> protocol's acceptance criterion *"completed … on both pointer and keyboard
> paths"*, and it must be resolved before sessions, since running them would
> spend participants rediscovering a known S1 — the outcome the preparation gate
> exists to prevent.
>
> **The defect in these criteria therefore stays open**, re-opened for a decision
> that now depends on D-12's.

> ### Resolved, 2026-11-04 — D-12 is closed, and every wall above is gone
>
> The note above made its case on four specific walls. **MK-023 removed all
> four** (cycle C2, ten reviewed slices, `dbf947c`…`9d405e1`), and **D-12
> closed 2026-11-03**:
>
> | Wall, as the 2026-09-17 note recorded it | What it is now |
> |---|---|
> | Welcome's controls are `button`s, unreachable | `Region::WelcomeActions`, slice 3 — captured keyboard-only with zero pointer events |
> | The palette is inert outside a workspace | Still inert (D-4, deliberate) — and no longer the route: theme, audience mode and locale are Settings regions, slices 6–7 |
> | Locale is fixed at `Locale::En` on launch | `SettingsField::Locale` is a value cycler (`Enter` cycles, `⇅` handle), plus a palette row |
> | iced 0.14 can focus neither `button` nor `pick_list` | True, and now irrelevant: the region/cursor model never depended on widget focus |
>
> **So the acceptance criterion stands exactly as written.** *"L2 recorded
> pass for every mandatory combination in decision 7"* is satisfiable, and no
> amendment to it is needed — the bullet is no longer under decision. Nothing
> in this RFC's requirements changes; what changed is the application.
>
> **All four mandatory combinations are L2 work**, including the fourth. The
> 2026-09-16 plan put *Guided at 200% text scale* in L3 because it *"needs an
> output-scale change, not input"*; the nested-compositor capture rig this
> programme now runs sets output scale with one `niri msg output … scale`
> command, exactly as it sets 1.2 today. None of the four needs a participant.
>
> **What this does not remove is the keyboard *session*.** The criterion
> *"completed by a participant … on both pointer and keyboard paths"* names a
> participant, and L2 cannot stand in for one. L2 reclaims the
> screenshot-verification load; it does not reclaim comprehension.
>
> **One prerequisite remains before sessions are booked**: the four L2 runs
> themselves, at 880×700 and at 200% scale, have never been performed — every
> capture in this programme has been at 1280×720. Issued as dev-team task 037.

- Preparation gate delivered and separately accepted.
- L1 green on all three platforms, both toolchains.
- L2 recorded pass for every mandatory combination in decision 7. *(Was under
  decision while D-12 was open; **resolved 2026-11-04** — see the note above.
  The criterion stands as written and all four combinations are L2 work.)*
- Every primary scenario completed by a participant of the intended persona,
  across the declared entry states, on both pointer and keyboard paths.
- No unresolved S1 finding.
- Accessibility items verified or recorded as inherited production requirements.
- All deferrals satisfy decision 8.

## Alternatives considered

**Human sessions on all three platforms.** Rejected as unachievable and
unnecessary; L1 and L2 supply platform and mechanical evidence, leaving sessions
to measure comprehension, which does not vary materially by platform.

**Skip CI, verify platforms by hand.** Rejected. Manual multi-platform runs decay
precisely because they are tedious, and they cannot be re-run cheaply after a
fix.

**Expert-only sessions.** Rejected: Guided mode and first-launch exist for people
who have never used apimock-rs, and an expert cannot report a newcomer's
confusion.

**Rely on the reducer and view-build suites.** Rejected. They prove
construction, not comprehension. No test here can tell you a label misleads.

**Defer M6 to production.** Rejected — it inverts the mockup's purpose, which is
to learn this while changing it is still cheap.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Participants unavailable | The one unmitigable risk, and why recruitment should begin before this RFC is accepted |
| First-boot naivety spent accidentally | First-boot scenarios scheduled first, by rule |
| Windows/macOS CI runners diverge from real desktop behaviour | L1 claims only build and logic; interaction claims come from L2/L3 and are scoped to what was actually run |
| Facilitator grades generously | Classification moves out of the session; ties record a rescue |
| Findings imply redesign | Recorded and escalated; M6 measures, it does not redesign |
| Session findings arrive after M5 restructuring | M5 is behaviour-neutral, so scenarios stay valid; re-tests cite build SHAs |

## Resolved review questions

Raised at design review and settled by the project owner on 2026-08-02:

1. **Participant count versus situation.** The material axis is **entry state**,
   not headcount — the same person gets different results on first boot than on
   later boots. Replication-by-headcount is replaced by state coverage plus the
   objective/interpretive split in decision 5, which also removes a
   contradiction in the original draft, where a two-participant floor combined
   with a replication requirement made S1 unreachable.
2. **Facilitator classification** moves out of the live session into analysis.
3. **Expert mode at the smallest window** added as a fourth mandatory
   combination; the original three all stressed Guided.
4. **All three platforms are required**, satisfied through the layered model
   rather than a verify-or-drop-the-claim choice.
5. **The preparation gate is a separate reviewed unit.**

## Status

Design accepted by the project owner on 2026-08-02, including the five
resolutions above. **Corrected 2026-11-08:** the paragraph here previously read
*"under the four-folder lifecycle this RFC remains `Proposed` until its
implementation ships"* — that described a lifecycle the project had not adopted.
`.git-exclude/rules/000-rfc-lifecycle-policy.md` adopts the **5-folder
variant**, in which design acceptance **is** a folder transition:
`proposed/ → accepted/` means *"review complete; implementer may start"*, which
has been this RFC's real state since 2026-08-02. `rfcs/accepted/` did not exist
until the migration authorized on 2026-11-07 (finding B1 of
`.git-exclude/reviewed/2026-10-06-roles-and-rules-compliance-audit.md`), so for
fourteen weeks this file sat in `proposed/`, whose policy meaning — *"the
implementer should not yet start work"* — was the opposite of the truth. It
moves to `done/` when its implementation ships, unchanged.

Acceptance of this design is recorded separately from authorization to
implement. The project owner authorized implementation on 2026-08-02, assigned to the dev
team. Authorization covers the scope defined here and nothing beyond it; the
non-goals remain binding. The preparation gate is delivered and reviewed as its
own unit before any human session is scheduled.
