# Owner run sheet — M6 sessions, one page

**Written:** 2026-12-13 **By:** programme architect
**This is the only document you follow.** The other three
([recruitment](./002-m6-participant-recruitment.md),
[outreach kit](./002-outreach-kit.md),
[session pack](./003-m6-session-pack.md)) are 871 lines and most of them are
mine, not yours: the design, the severity scale, the analysis, the exit
evidence. Everything you actually have to do is below. If you follow only this
page, nothing is lost.

**Your part is four things**, and none of them can move to me or the dev team:
choose two people, send the message, ask four questions, sit the sessions.
Both participants come **from outside the project entirely** — there is nobody
else inside it. And an architect in the room is a rescue waiting to happen, so I
do not attend; nothing I write can replace your being there.

---

## 1. Send (texts are already written)

Two people from outside the project:

- **A — Guided newcomer:** has never used apimock-rs.
- **B — Expert:** has hand-written apimock-rs TOML.

> **Corrected 2026-12-19, by the owner.** This said *"neither of whom has
> contributed to this repository"*, which read as though you had a roster to
> filter. You do not: `git shortlog --all` lists **one contributor, you**, so
> MK-056's rule (its line 440) excludes exactly one person and no one else, and
> it is not a test you have to apply to anybody. **What does need screening is
> whether they have seen this work** — the RFCs, a screenshot, a conversation
> with you about the GUI — and that is §2's first question, which is where the
> real exclusion lives.

**There is no hurry and no substitute.** If the two people are not reachable
yet, **M6 waits** — this programme is ordered, not scheduled, so waiting costs
order and nothing else. What it must never cost is the definition: a second
newcomer in Persona B's seat, or the dev team's scripted walkthrough standing in
for a session, produces a document that looks like M6 and measures nothing new.
M6 exists to answer the one question no work inside this project can answer, so
only you can decide to narrow it, deliberately and on the record — I will not
narrow it to keep the critical path moving.

The messages are drafted in EN and JA, first contact through booking
confirmation, in [`002-outreach-kit.md`](./002-outreach-kit.md) §1–§3. Send
either language as it stands, or edit freely; only §4's constraints matter.
Where Persona B plausibly is, with the search strings, is §6 of the same file.
**Nothing in it needs me before you send it.**

## 2. Screen — four questions, one minute

1. "Have you used apimock-rs before? If yes, have you written its TOML by hand?"
   — **the only question that assigns persona.**
2. "Have you come across any code, design notes or issue discussion for a
   desktop GUI for it?" — **do not name this repository.** Any yes excludes
   them.
3. "Are you comfortable reading an HTTP request and a JSON body?" — A's floor.
4. "Do you normally work on Linux, and can you sit at a Linux desktop?" —
   sessions are Linux-only.

Do not screen for design experience or willingness to give feedback.

## 3. Say / do not say

**Say:** it is a mockup — looks real, opens no files, starts no server, nothing
they do can damage anything; do tasks and think aloud; **you are testing the
interface, not them**; ~90 minutes; they may stop at any time and may strike
anything from the notes.

**Do not say:** anything about what the interface can do or what any part of it
is called (the first screen is under test); **anything about text size, colour
or contrast** (§6's probe is worthless if prompted); and do not promise the
findings will be acted on.

**The one thing easiest to destroy:** first-boot naivety. Do not demo it, do
not send a screenshot, do not let them glance at it while you set up. Set up
before they arrive: **launch it yourself, size it, then leave it untouched on
its first screen** — their first boot is the first screen *they* see, not the
first launch. **You have exactly two first-boot observations in the whole
programme, one per person.**

## 4. Two sittings, not three — decided 2026-12-13

MK-056's four mandatory combinations all have a recorded **L2** pass (task 037,
`7439269`), so the session pack's §0.3 is taken and session 3 does not need its
own booking. What L2 cannot supply is human judgement, so one segment of it
rides along:

| Sitting | Persona | Setup | Extra segment at the end |
|---|---|---|---|
| **S1** | A | Large window (native), Light, **English** | **200% text scale** — §5 below |
| **S2** | B | **880×700**; **English at first boot, then Japanese** — see §5 | **keyboard-only in both high-contrast presets**, goals 2–6, asking only *"can you tell where you are?"* |

**Why S2 does not start in Japanese** (dev-team review, 2026-12-15, verified):
the application always starts in English, keeps no setting and takes no
argument, and **there is no language control until a workspace exists** — the
command palette is inert outside the workspace view (D-4) and Settings lives
inside it. So a Japanese-speaking expert's real first boot *is* in English.
That is not a compromise to work around; it is the product, and S2 observes it.

Each sitting is ~90 minutes with its segment, plus 15 minutes of setup you do
alone. **If S2 runs long, stop and book the keyboard segment separately with
the same person** — it is not at first boot, so splitting it costs nothing.

Record the **commit SHA** at the start of each sitting. Tell me the date before
the first one and I will confirm the build and walk the pack with you.

## 4b. Before they arrive: launch it and size the window

Fifteen minutes alone, before they arrive. **Launch it, size it, then touch
nothing** — leave it standing on its first screen. What must stay unseen is the
participant's first sight of that screen, not yours; you already know the
application, and the window cannot be sized before the window exists.

**Build it the day before** — `cargo build -p apimokka` — and then launch the
binary, not `cargo run`. Measured on 2026-12-15, a rebuild of the touched crate
took **2.8 seconds**, so the fifteen minutes are not really at risk here; the
reason to build early is the case that is not this one — a cleaned target
directory or a changed dependency, where it is minutes. There is no release
binary, so `target/debug/apimokka` is what you launch. Launch from the same tree
you record the SHA of.

Leaving it standing is safe: the application's only subscription listens for
input events (`app.rs:4791`) and nothing is on a timer, so an app launched
twenty minutes early is in the same state as one launched one minute early.

```sh
cargo build -p apimokka                     # the day before, from the project root
./target/debug/apimokka &                   # on the day
niri msg windows | awk '/^Window ID/{id=$0} /Title: "apimokka"/{print id}'
niri msg action move-window-to-floating --id ID
niri msg action set-window-width  --id ID 880     # S2 only; S1 uses the native window
niri msg action set-window-height --id ID 700
sleep 1                                     # the resize is not instant — see below
niri msg windows | awk '/^Window ID 105/,/^$/'    # put YOUR Id here; confirm 880 x 700
```

**Run against a live window on 2026-12-15 and it works, with two things worth
knowing**, both found by running it:

- **The window has no App ID** — it reports `App ID: ""` and `Title:
  "apimokka"`, so find it by title, as the `awk` line above does, not by app id.
  It opens **tiled** (1041.67 × 1144.17 here), which is why it must be floated
  before either size command does anything.
- **`niri msg windows` read immediately after the resize reports the old
  size.** Twice, in two separate trials: the immediate read said `880 x 1144`,
  then `1000 x 900` on the second trial, and in both cases a read a second later
  said `880 x 700`, with no further command in between. **If it disagrees,
  wait a second and read again before doing anything else** — do not repeat the
  resize, which only sets a size that is already set and hides what happened.
  This is the same lag as the capture rig's screenshot.

If it still does not read 880 x 700 after a second read, stop and tell me rather
than running the sitting at a size the evidence will not match. **Record the
window size you actually got in the log, not the one you intended.** The numbers
niri reports are logical pixels (this output is 2560×1440 at scale 1.2), which
is the same 880×700 the L2 evidence uses.

## 5. The six goals — read verbatim, in this order: 2, 1, 3, 4, 5, 6

Each is a goal, never an instruction. Read it once, repeat it verbatim if
asked, **never rephrase** — a rephrasing is a hint.

| Order | Entry state | Say exactly this |
|---:|---|---|
| 1st | First boot | "Set up a new workspace, and add a rule so that a `POST` to `/api/login` with a JSON body containing `user` gets a response." |
| — | *(S2 only, right after the 1st)* | "Make the application speak Japanese." |
| — | *(you, between the 1st and the 2nd)* | **open `shop-api-mock`** — see below |
| 2nd | Returning | "This workspace already has some rules. Find the one that answers requests for `/api/orders`." |
| 3rd | Populated | "Change that rule so it only matches when the header `x-env` is `staging`, then check that it does." |
| 4th | Populated | "A request came in and didn't match what you expected. Work out why." |
| 5th | Dirty | "Edit the fallback file, save it, then undo that — put it back the way it was." |
| 6th | Returning | S1: "Make the application dark, switch it to Japanese, and then change how much detail it shows you." · **S2: "Make the application dark, and then change how much detail it shows you."** |

The 6th deliberately never says *Guided*, *Expert*, *theme* or *locale*. If
they cannot find the mode switch from *"how much detail it shows you"*, **that
is the finding** — do not help. S2 drops its Japanese clause because B has
already switched; the language switch is still observed twice, once per persona,
from different starting points.

**Between the 1st and the 2nd goal, you open `shop-api-mock`** (workspace menu),
and **the participant should not be watching the screen while you do it**. The
workspace they just built holds one `GET /health` rule and no `/api/orders`, so
the 2nd goal is impossible in it; and using the workspace menu in front of them
would demonstrate a control that is itself under test. If the rule they just
added is unsaved, confirm the discard — their workspace is not needed again, and
goals 3–6 all run on `shop-api-mock`. **Note in the log whether a discard was
confirmed.**

**200% segment setup (S1 only), and the trap.** Doubling the scale at the
current mode gives a logical height below the smallest supported window, which
would record a defect that is an artefact of your display:

```sh
niri msg output DP-5 mode 3840x2160@59.997
niri msg output DP-5 scale 2.4      # 200% of this session's 1.2 baseline
# ... run the segment ...
niri msg output DP-5 mode 2560x1440@59.951
niri msg output DP-5 scale 1.2
```

Nothing is written to the config, so a restart restores it either way.

## 6. The readability question — observation first, question second

**Throughout, unprompted:** note any leaning in, squinting, enlarging the
window, or asking what something says — **against the surface it happened on**.
One unprompted instance outweighs any answer below.

**At the very end only**, on the Routes workbench or Settings, ask exactly:

> **"Is there anything here you find hard to read?"**

Do not name size, colour or scale, and do not point. If they name something,
**screenshot it** — I will identify the size tier and the role from source, and
that distinction decides whether it is a size problem or a contrast one.

## 7. In the room: three rules

1. **You are not a classifier.** Log what happened, verbatim, including every
   deviation. Severity is assigned in analysis, by me, never in the room.
2. **A rescue is any hint, pointer or reassurance that moves them forward.**
   Log it the moment it happens; an unlogged rescue makes the whole scenario
   unusable. When in doubt, it was a rescue.
3. **Fix nothing, and let them see no fix.** M6 measures; it does not redesign.

## 8. What to hand me

The two logs. I have pre-filled them with the scenarios in running order and a
blank per observation, so you write short answers and nothing else:

- `.git-exclude/m6-session-logs/session-1-persona-a.md`
- `.git-exclude/m6-session-logs/session-2-persona-b.md`

They are outside git on purpose — no participant's name belongs in the record;
persona A / persona B is enough.

Then I classify every deviation, reconcile the readability probe against
MK-059's fifty retained text sites, produce the M6 exit evidence against
MK-056's criteria, and raise any S1 as blocking before R2. **That part is
mine.**
