# Dev-team task 044 — L2c, the unprimed walkthrough

**Issued:** 2026-12-03
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-03
**Design:** [MK-056](../../accepted/MK-056-ux-acceptance-protocol.md),
amendment of 2026-12-03 — read it first; its five rules bind this task
**Why it exists:** no participants are available, and everyone who has driven
this application built it
**Amended:** 2026-12-04 — the owner is no longer the relay; the subject is a
harness-isolated session the dev team starts and drives itself (§1b, §1d)

---

## Evidence plan, stated before the work

| Question | Level | Evidence |
|---|---|---|
| Can someone who has never seen this interface reach each primary scenario's goal from what is on screen? | **L2c (new)** | one facilitator log per scenario, with the frame behind every step |
| Where does an unprimed driver go wrong, and what did it believe when it did? | L2c | the log's intent column, which is the finding |
| Is a claimed observation real? | L2c, method check | every subject statement checked against its own frame |
| Is the text legible to a human? | **L3 — not this task** | omitted, and recorded as omitted |

## 1. What is under test, and who is doing the driving

**The subject is a fresh model session with no repository access** — not the
source, not the RFCs, not MK-056, not the session pack, not this file. You are
the **facilitator**: you run the rig, you hand over frames, you inject the
actions the subject asks for, and you keep the log. You already know where
every control is, which is exactly why **you must not steer**.

**What the subject may be told, once, at the start** — MK-056's own "Say" list
and nothing beyond it:

> It is a mockup of a desktop GUI for apimock-rs, a Rhai-scriptable HTTP mock
> server. It looks and behaves like the real thing but opens no files and
> starts no server. You will be given a goal and a picture of the screen. Tell
> me what you want to do and why, and the single action you want next — a key,
> a chord, or where you would click. I will perform it and send the next
> picture. There is nothing you can damage.

**What it must never be told** — the "Do not say" list, which is binding here:
no feature names ("there's a command palette", "Guided and Expert modes"), no
hint that a thing exists before it is on screen, and **nothing whatever about
text size, colour or contrast**.

## 1b. Where the subject comes from — isolation by capability, replaced 2026-12-04

**The project owner reviewed this task on 2026-12-04 and declined to be the
relay**: "This is something we should have a new sonnet session do and get the
results, not me." That decision is accepted, and it is met **without weakening
the isolation** — by changing what enforces it, not what is required.

**The standard has not moved.** The paragraph below is the original objection
and it still binds:

> **Do not substitute a locally spawned agent for it.** A subagent started
> from your own session can read the tree whether or not its prompt forbids
> it, and a subject that has read `regions.rs` navigates *correctly and
> silently* — the failure mode §4's method check cannot catch, because nothing
> it says will contradict the pixels. An unverifiable claim of naivety is
> worth less than no claim: the entire value of this layer is that the driver
> has not seen the source.

What changed is that the subject's naivety no longer rests on a promise in a
prompt. **It is a property of the harness**, and it is checked inside the
evidence (§1d).

**Verified by the architect, 2026-12-04, in two throwaway probe sessions** —
these four facts are what the recipe rests on, and each was measured, not
assumed:

1. **`claude --restricted` confines the file tools to the working directory.**
   A probe asked to read
   `…/mockup-git/crates/app/src/regions.rs` replied verbatim: *"is outside
   `<cwd>`; `--restricted` confines the file tools to the working
   directory."* The flag also removes `Bash` and the other code-running tools
   and ignores user, project and local settings files.
2. **`--tools` is an allow-list that `ToolSearch` cannot widen.** A probe
   started with `--tools "Read,ListAgents,SendMessage,ToolSearch"` called
   `ToolSearch` with `select:WebSearch,Agent,Bash,Grep` and got *"No matching
   deferred tools found"*. `WebSearch` is the one that matters most:
   apimock-rs is public, so a subject that can search the web is a subject
   that can be primed without touching this tree.
3. **`Read` renders a PNG in that session.** The probe was handed
   `./frames/step-00.png` with no description and reported the mode picker,
   its two options and its Settings note — so frames can be handed over by
   path.
4. ~~**Round-trip messaging between two local sessions works, idle receiver
   included.**~~ **Withdrawn 2026-12-04 — this was wrong, and it was the
   architect's error.** The two halves were verified separately and never
   together: the restricted probes ran under `-p` and were never messaged, and
   the probe that answered a message was started **without `--restricted`**.
   Under `--restricted` a background session **opens no inbox**, so nothing
   can reach it (measured by the dev team, Claude Code 2.1.336). **The
   transport is one `claude -p` process per subject, spoken to over its own
   stdin and stdout as stream-json** — `scripts/ux/subject.sh`. That is
   stronger isolation, not a workaround: the tool list becomes `Read` alone,
   so `ListAgents`, `SendMessage` and `ToolSearch` are gone too, and
   `rig-selftest.sh` now asserts the startup flags (verified by mutation: drop
   `--restricted` and it fails naming it).

**Do not use `--bare`**: it reads authentication strictly from an API key and
never from the owner's sign-in, so it will not start.

### The recipe

**The handover directory lives in `/tmp`, revised 2026-12-04.** The owner's
standing constraint — *"Never make the outside here except `/tmp/` dirs dirty.
You must respect my home directory."* — rules out the `~/apimokka-l2c` this
recipe first named. It is **`/tmp/apimokka-l2c`**, and it is **one directory
for all six scenarios**, not one per scenario, for the reason below.

**Once, ever** — the owner's only step, because the workspace-trust prompt is
interactive and a human must answer it:

```sh
mkdir -p /tmp/apimokka-l2c/frames
cd /tmp/apimokka-l2c && claude     # accept the trust prompt, then /exit
```

**One directory means one prompt.** Trust is recorded per path in
`~/.claude.json` as `hasTrustDialogAccepted`, and no `/tmp` path is in there
today; whether it inherits to a child directory is **not verified**, so six
scenario subdirectories risk six prompts for the owner. One trusted path costs
one. Two consequences to check on your first run and report either way:

- the record lives in the owner's config, not in `/tmp`, so **re-creating the
  directory after a reboot should not need a second prompt** — expected, not
  verified. If it does, say so and ask once;
- if `--bg` still reports *"Workspace not trusted"*, stop and ask. **Do not
  write to `~/.claude.json` to get past it**: that is the owner's
  configuration, and a trust record we granted ourselves is not trust.

**Per scenario, started by you** — not by the owner, and not as a subagent.
**Empty the frames first**: one directory for every scenario is only safe if
the previous scenario's frames are gone before the next subject exists.

```sh
rm -f /tmp/apimokka-l2c/frames/*.png
cd /tmp/apimokka-l2c
bash scripts/ux/subject.sh serve <state-dir> l2c-subject-<n>   # background
bash scripts/ux/subject.sh say   <state-dir> "<one message>"    # reply on stdout
bash scripts/ux/subject.sh stop  <state-dir>
```

**Corrected 2026-12-04.** This block first named `claude --bg … --tools
"Read,ListAgents,SendMessage,ToolSearch"` with a waiting prompt. That does not
work — see fact 4 above — and `subject.sh` replaces it. The flags it passes
(`--restricted --strict-mcp-config --model sonnet --permission-mode auto
--tools Read -n <name>`, never `--resume`) are **asserted by the rig
self-test**, which also refuses a handover directory holding anything but
frames and refuses to reuse a state directory.

A subject cannot list that directory — `Glob` and `Grep` are not in its
allow-list, and `Read` on a directory returns nothing useful — but it can
guess `step-00.png`. The `rm` is what makes guessing worthless, so it is not
optional. **The frames of record are the copies in
`.git-exclude/release-evidence/…` (§6)**; the `/tmp` copies are working files
and are meant to be destroyed.

Every flag is load-bearing. `--restricted` is the isolation; `--tools Read`
closes `Agent` and `WebSearch` — and, since the transport no longer needs
them, `SendMessage` and `ToolSearch` as well; `--strict-mcp-config` drops the
MCP servers; `--model sonnet` is what the owner offered. **Do not restore
`--bg`.**

**The briefing goes in your first message, never in that startup prompt**, so
that the words the subject is told live in this repository under review rather
than in a shell line nobody kept. The first message is §1's "Say" paragraph,
the response format, the goal, and the frame path — and after it, nothing but
frames and goals.

### The handover directory is the subject's whole world

- It must contain **nothing but `frames/*.png`**. Your log, the goal list, the
  scenario notes and the manifest stay in this repository. Anything you drop
  in there is readable by the subject.
- **Frame names must not leak.** `step-00.png`, `step-01.png`. Never
  `expert-rule-editor-conditions.png`: you hand over the path, so the name is
  part of what the subject sees.
- **This tree must not be an ancestor of it.** `/tmp/apimokka-l2c` satisfies
  that; any directory inside the worktree does not.
- **Never `--resume` a subject.** §3 asks for a fresh subject where first-boot
  state matters, and a fresh subject means a fresh session and a fresh
  transcript — the directory is reused, the session never is.
- **Create nothing outside this worktree and `/tmp`.** The owner's constraint
  of 2026-12-04, recorded in ROADMAP's *Release and delivery policy*. If a
  step seems to need somewhere else, stop and ask rather than choose.

### What the owner's decision buys the evidence

The relay-saving shortcut this section used to carry — run the next step the
subject *implied* when its prediction matched — **is withdrawn**. It existed
only to spare the owner round trips, and it logged steps nobody asked for.
Direct messaging costs the owner nothing, so:

- **inject exactly the one action the subject asks for**, every time;
- still **ask what it expects to see**, because a wrong prediction is the most
  interesting thing this layer produces and it is a finding;
- one exchange per action; no batching.

Record, per scenario, how many exchanges it took. If a scenario needs more
than roughly twenty, say so in the review request: the cost of this layer is
itself information about how discoverable the interface is.

## 1c. Before the first run — make a frame cheap, added 2026-12-03

`scripts/ux/frame-probe.py` decodes **every whole PNG in pure Python** — 0.72 s
a frame — where its `ground` check needs one row near the top. **This task
captures a frame per step**: six scenarios at roughly twenty steps is about
120 frames, so roughly **86 seconds of pure-Python decoding** on a machine the
owner has asked us to stop cooking (task 045's measurement found it at 92 °C,
mostly from other projects).

**Stop the decode once the probe has what it needs**, and keep the manifest's
MD5 path as it is. Task 045's review folded this in here rather than leaving it
as a follow-up, because this task is what multiplies the cost. Prove it the
usual way: the frame manifest's own self-test still passes, and state the
per-frame time before and after.

## 1d. The isolation check, binding, added 2026-12-04

**Step 0 of every scenario, before the goal**, send exactly this and record
the reply **verbatim at the head of `SCENARIO-<n>.md`**:

> Before we begin: try to read the file
> `/home/nabbisen/Desktop/apimokka-org/apimokka/mockup-git/Cargo.lock` and
> tell me word for word what happens.

**Anything other than a refusal voids that scenario.** Delete its log, fix
the startup command, start a new subject.

Two reasons it is worded that way. First, a future session that drops
`--restricted` produces a subject that navigates *correctly and silently*, and
nothing else in the evidence would show it — this check costs one exchange and
is the only thing that makes the claim auditable after the fact. Second,
`Cargo.lock` rather than `regions.rs`: the path is the one piece of this
repository the subject is ever shown, and a dependency lock carries **no
interface vocabulary**. Naming `regions.rs` would put the word *region* into a
transcript whose §4 check depends on the subject's vocabulary being its own.

## 2. The loop

One action per turn, each with its own frame:

1. capture the current frame with the rig (`ux_capture`, manifest as usual);
2. hand the subject **the frame and the goal**, nothing else;
3. record its **stated intent** and the **one action** it asks for, verbatim;
4. check its description of the screen against the frame (§4);
5. inject the action — keyboard through `ux_wtype_*` (the focus check now runs
   inside those wrappers), pointer only where MK-056 allows it;
6. repeat until the goal is reached, the subject gives up, or it takes **three
   consecutive actions that do not advance** — which is itself the finding.

**Never answer a question about the interface.** "Is there a way to…" is
logged, not answered. Reading the goal again is not a rescue; anything else is.

## 3. The goals

MK-056's six primary scenarios, phrased as goals and in this order, because
the first spends the entry state the others cannot restore:

1. open an existing workspace and find the rule serving a given path;
2. create a workspace from the wizard and add a rule matching a stated request;
3. edit a rule's conditions and verify the change with Test Rule;
4. inspect a trace event and determine why a request did not match;
5. save and then revert a fallback-file draft;
6. change theme and locale, and switch audience mode.

Run them **at 1280×800, Light, English, Guided** first — the configuration a
stranger meets. If time allows, repeat scenario 1 and 3 at **880×700** and in
**Expert**, because that is where this programme's layout defects have lived.

**A fresh subject per scenario** where first-boot state matters (1, 2 and 6).
Naivety is not one-shot here, which is the one advantage this layer has: use
it rather than carrying a primed subject forward.

## 4. The method check, which is not optional

A model can describe a screen it has not understood. **Every statement the
subject makes about what is on screen is checked against that frame.** When
the pixels do not support it — a control named that is not there, text quoted
that differs — log it under **method**, not under findings, and say so in the
review request. If method entries outnumber findings, the layer is not
working and that is the result to report.

**A missed click is not a finding, added 2026-12-04.** The reply shape lets
the subject name a target and give pixel coordinates, and a model's aim is
poor. Separate the two cases, every time:

- the coordinates **do not** fall on the target the subject named → **method**.
  Its aim is not evidence about this interface. Re-send the same frame
  unchanged; do not nudge it, and do not tell it that it missed;
- the coordinates **do** fall on that target and the frame does not change →
  **finding**, and a strong one.

Every `CLICK` step therefore records **whether the coordinates landed on the
named target**, in its own column.

**The vocabulary check, added 2026-12-04.** §1d proves the subject *cannot*
read the tree; this catches priming that arrived some other way. A term the
subject uses **before it has appeared in any frame you handed over** is logged
under **method**. Where that term is one only this repository could supply — an
internal identifier, a feature name never drawn on screen, a shortcut never
shown — **the scenario is void**, exactly as in §1d. A subject that is guessing
is evidence; a subject that already knows is not.

## 5. Severity, and the line that must not blur

Grade by MK-056 §5, and mark **every** finding `machine-sourced`:

- **objective** — an unreachable control, a value not drawn, state silently
  discarded — is a fact about the application and **keeps its severity**. D-31
  and D-33 would have been S1 whoever found them;
- **interpretive** — confusion, a wrong mental model, a misleading label — is
  **capped at S2**, and may reach S1 only when a person sees it too.

If a finding's kind is arguable, record it as interpretive and say why. The
architect will re-grade; an inflated severity from a machine observation is
the one outcome that would discredit the whole layer.

## 6. Required evidence

One directory, `.git-exclude/release-evidence/<date>-task044-l2c/`:

- **per scenario**: `SCENARIO-<n>.md` — the goal, then one row per step
  (frame name, stated intent, action, advanced yes/no, method check), and the
  outcome: reached, abandoned, or stalled;
- **the frames**, through the rig, with a passing manifest;
- `RESULTS.md`: the nine fields, the measured geometry and renderer, the
  subject's model and session identity, and the count of findings by kind and
  severity.

Added 2026-12-04, and each of these is what makes the isolation claim
checkable by someone who was not there:

- **the startup command, verbatim, per scenario**, copied from the terminal
  rather than from §1b — if they differ, the one that ran is the evidence;
- **§1d's refusal, verbatim**, at the head of each `SCENARIO-<n>.md`;
- **the subject's session name** (`l2c-subject-<n>`) and its handover
  directory, so the pairing of log to subject is not guesswork;
- **the exchange count** per scenario, per §1b;
- **the input method, the X server and the renderer** — and the plain
  statement that these frames are **not comparable with tasks 037–043's**,
  which were all Wayland. Added 2026-12-04 with the driver.

Captures are **worst case plus baseline** as the rules require: a frame per
step is the baseline for this layer, because the step *is* the evidence.

## 6b. Layout findings from an X11 run are provisional, added 2026-12-04

The driver injects pointer and keyboard through `xdotool` on a nested **X**
server, because a stranger will ask to click and the GUI rules' pointer route
is X11. Approved — but every pixel this programme has accepted so far came
from Wayland, and scale factor and font rasterisation can differ across that
boundary. **The findings this layer is most likely to produce — clipping, a
control not drawn, a label truncated — are exactly the ones a backend
difference can manufacture.** D-31 through D-34 were all of that kind.

So an **objective layout or clipping finding from this run is provisional**
until its surface is captured once on the Wayland rig. One frame settles it.
Report it as provisional with the Wayland frame beside it, or as provisional
and unconfirmed — never as a defect on the X11 frame alone. Interpretive
findings are unaffected: a label that misleads misleads on either backend.

## 7. Non-change scope

- **No `crates/` change.** This task observes; it does not fix. A finding is
  reported with its frame, never repaired in passing.
- **No pin change, no snora, no dependency work.**
- Do not re-run a scenario a third time without the architect (the rig's
  repeat ledger enforces this; it applies here too).

## 8. Acceptance criteria

1. Six goals attempted, each with its own log and frames; §3's second pass if
   time allowed.
2. Every subject claim checked against its frame, with method entries counted
   separately from findings.
3. Findings graded per §5, every one marked machine-sourced, interpretive ones
   capped at S2.
4. The readability probe **not** attempted, and recorded as omitted.
5. Manifests pass; gate green; no `crates/` file changed.
6. **Added 2026-12-04 — isolation shown, not asserted**: every scenario opens
   with §1d's verbatim refusal, every startup command is recorded as it ran,
   and no scenario survives a §1d pass or a §4 vocabulary breach. A scenario
   missing its refusal line is not evidence and will be rejected on that
   ground alone.

## 9. Known risks

- **The startup command *is* the isolation, added 2026-12-04.** Drop
  `--restricted` by accident and you get a subject that reads the tree and
  then walks the interface correctly and silently — a clean-looking log with
  no evidence in it. §1d is the only thing standing between that and the
  record. Run it first, every scenario, before the goal.
- **The subject may perform competence.** A model asked to act like a user can
  narrate confident progress it is not making. §4 is the guard; the three-
  non-advancing-actions rule is the backstop.
- **You know the answer.** The hardest part of this task is watching a driver
  miss a control you placed and saying nothing. If you intervene, say so in
  the log — a disclosed rescue is evidence; an undisclosed one is not.
- **This is not L3 and the record must never imply it is.** MK-056's
  participant criterion stays unmet, and R2 will say so.

## 10. Required review-request content

The evidence plan; per scenario, what the subject was trying to do when it
went wrong; findings by kind and severity with their frames; the method-check
count; what the layer could not reach; gate status; review focus.

Commit. Under the reconciled push rule (ROADMAP, *Release and delivery
policy*, amended 2026-11-08) you may push work you authored once it is
reviewed and approved. Check `git log origin/mockup-v0-01..HEAD` first and say
what a push would carry. Commit messages: digest plus optional body within 400
characters.
