# Dev-team task 044 — L2c, the unprimed walkthrough

**Issued:** 2026-12-03
**Issued by:** programme architect
**Authorized by:** project owner, 2026-12-03
**Design:** [MK-056](../../accepted/MK-056-ux-acceptance-protocol.md),
amendment of 2026-12-03 — read it first; its five rules bind this task
**Why it exists:** no participants are available, and everyone who has driven
this application built it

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

## 1b. Where the subject comes from, and the one thing that cannot be faked

**The project owner supplies the subject**: a fresh session, opened for this
purpose, with **no access to this repository**. The owner relays between it and
you — frame and goal out, stated intent and one action back.

**Do not substitute a locally spawned agent for it.** A subagent started from
your own session can read the tree whether or not its prompt forbids it, and a
subject that has read `regions.rs` navigates *correctly and silently* — the
failure mode §4's method check cannot catch, because nothing it says will
contradict the pixels. An unverifiable claim of naivety is worth less than no
claim: the entire value of this layer is that the driver has not seen the
source.

**Relaying every step is a real cost to the owner**, so reduce the round trips
without weakening the isolation:

- ask for **the next action *and* what the subject expects to see**. When the
  prediction matches the resulting frame, run the next step the subject already
  implied, and log it as predicted-then-confirmed;
- when the prediction does **not** match, stop and relay — that mismatch is
  the most interesting thing this layer produces, and it is a finding;
- batch the per-step frames into one message per exchange rather than one per
  action.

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

Captures are **worst case plus baseline** as the rules require: a frame per
step is the baseline for this layer, because the step *is* the evidence.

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

## 9. Known risks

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
