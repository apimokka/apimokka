# Task 108 — a limitation that stopped being true

**RFC:** MK-056. **Written:** 2026-12-29, architect. **Cycle:** C8, after 107.
Review: `.git-exclude/reviewed/2026-12-29-task107-review.md` §2 and §3.

**Docs only. No GUI run, no application change, no test, no gate** (docs-only, per the CPU and
heat rule). `git diff --check`, `rig-selftest.sh` and `manifest-selftest.sh` are still owed.

Task 107's split was clean — I checked it word by word and the only change is the sentence
that moved. But I asked you to tell me if anything in those 200 lines was wrong, and you said
nothing was. **Item 4 of the waits section (lines 324-335, `**Key-up.**`) is wrong twice, and
both halves were made wrong by tasks 103 and 104 — your own work.** This task fixes it. It is
a content change, so the ruling below is mine and not yours to re-open; the wording is yours.

## 1. Item 4, `**Key-up.**` — the main item

Two sentences no longer describe the rig:

**(a)** *"The rig has **no signal for a key being up**: no tool in this directory reads key
state, and the application exposes none."* `key-stress.py void` and `key-stress.py wire` read
presses *and* releases with their evdev codes out of the application's own
`WAYLAND_DEBUG=client` log, and `void` exists to answer *is this key still down* — it reports
elapsed-since-press as a floor when it is. The application exposes it when it is asked to,
with `UX_APP_WAYLAND_DEBUG=1`.

**(b)** *"What it can see is a consequence — a repeating Tab or arrow keeps changing the
frame, so the wait dies with 'never held still'."* Since task 103 every nested compositor is
configured `repeat-rate 0` and `ux_start_nested_compositor` refuses a config without it, so
winit arms no timer and **that consequence cannot occur on any current path**.

What the corrected item must say, and nothing more than this:

1. **The general path still has no key-up signal, and that is the claim worth keeping.**
   Everything that writes a frame of record (`ux_app_step` and what sits on it) keeps no wire
   log and reads no key state. Say so in those terms rather than "no tool in this directory".
2. **The diagnostic does read it, narrowly.** `key-stress.sh` only, from the application's own
   wire log, after the fact, and only under `UX_APP_WAYLAND_DEBUG=1`. Point at the key-repeat
   section rather than re-explaining it. **Do not write that the rig detects a held key** —
   `key-stress.sh` makes no frame of record, and the detector's whole second layer is dormant
   because the rig forbids the condition it watches for.
3. **A lost release of an ordinary key now has no visible consequence — and needs none.** With
   no timer armed, a key winit believes is still down does nothing at all, and Tab, Return and
   the arrows act on the press. Say plainly that the hazard was removed rather than detected;
   that is the honest version and it is stronger than what the page claims today.
4. **The modifier exception, which neither version of the item states.** A lost release of a
   modifier is not harmless: the compositor computes modifier state itself and keeps sending
   `mods_depressed` with the bit set, so every later key is the shifted one. The rig's only
   signal for that is item 1's blind spot, *a change to the wrong state*. Cite the evidence —
   task 102's host log carried keycode 125 (`KEY_LEFTMETA`) pressed twice and released zero
   times, which is why that run counted "252 presses, 250 releases" without having lost
   anything.
5. **Keep the last sentence.** *"This changes what can be claimed about every key-driven
   capture: the key took effect, never the key was released."* It is still exactly right, and
   points 3 and 4 are why.

Keep the item where it is. It is a blind spot of the wait, which is what that section is for,
and it stays item 4 in the same list.

**What this must not say.** Not that a release can no longer be lost — it can; that is D-82,
still open, and this task investigates nothing about it. Not that `repeat-rate 0` fixes D-82.
Not a word about whether Tab should filter `repeat` in the product (ruled, task 103). Task 087
is a *loss*, and what changed is only what follows from one.

## 2. One word (task 107 review §2)

Line 407 reads *"like the pointer section states what the shield's own log shows"*. You read
that as now resolving to your new `## The pointer, …` heading; I read it as the **manifest's**
`Pointer at capture` section — the thing line 453 describes — which is what makes it a
comparison of two manifest lines at two standards. Your heading makes the phrase ambiguous
rather than resolved. Say *the manifest's pointer section*. If you think my reading is wrong,
say so and leave it — but then the sentence needs the other disambiguation instead.

## 3. The re-wrap you offered

Lines 393 and 397 (93 and 92 columns, from your task 104 edit). Re-wrap that paragraph's tail
to the file's ~85. Nothing else: lines 44, 78, 262 and 315 are older and out of scope, and 315
is a wrapped parenthetical that a re-wrap would make harder to read.

## 4. Check it did not break anything

Both self-tests, 0 WRONG, same rule as task 107: **if a case fails, do not loosen it — tell
me.** Item 4's text is the kind of thing a self-test could be pinning by sentence.

## 5. Not in this task

- Any other content change in those 200 lines. If you find a second one, **say so and leave
  it** — the same instruction as last time, and this time I expect the answer to be about
  something rather than nothing.
- D-82 itself, the `d103a` bimodal gaps, D-98's fix (MK-028, with D-90).

## Decision

None needed. **After this the queue is empty again.** C3/M6 waits on the owner's recruitment;
the register's unscheduled defects wait on the owner wanting a cycle. Do not look for more
work; if you want some, say so and I will schedule from the register.
