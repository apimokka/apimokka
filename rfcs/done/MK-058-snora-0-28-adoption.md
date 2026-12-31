# RFC MK-058 — snora 0.28 adoption

**Status.** Implemented (Unreleased)
**Tracks.** Stabilization roadmap M8 — snora 0.28 adoption.
**Touches.** The `snora` dependency, `main.rs`'s theme wiring,
`shell/view.rs`'s six render calls, and the appearance M6 will validate.

## Summary

Adopt snora 0.28.0, upgrading from 0.25.2. The jump is **non-breaking** across
every hop — 0.25.2 → 0.25.3 → 0.26.0 → 0.27.0 → 0.27.1 → 0.28.0 — verified by
the snora architect against published sources by set comparison of public names
and signatures.

Three of the migration guide's four adoption phases apply; the fourth has zero
call sites here. The change remains small: one manifest line, one theme wiring
point, and six render calls in a single file.

It is proposed ahead of M6's live runs because it fixes a real accessibility
defect in a preset we ship and advertise, and because validating an appearance
we intend to replace would waste the milestone whose entire purpose is
validating appearance.

**This RFC was originally written against 0.27.0.** 0.28.0 superseded it the
same day, carrying two capabilities that came from our own field feedback. The
adoption plan is unchanged — target `"0.28"` instead of `"0.27"` — but 0.28
unlocks work this RFC deliberately does not do (§7).

## Problem and motivation

### A shipped accessibility defect

In the **`high_contrast_dark`** preset, snora's modal dim has been **completely
invisible**: the dim was a hardcoded 40% black, and 40% black over that preset's
pure-black background composites to pure black. Modals have had no visual
modality signal at all — in the preset whose entire purpose is maximum
legibility.

We ship that preset. `README.md` advertises four themes including it as an
accessibility feature; MK-050 made high-contrast theming a headline outcome; and
**MK-056's mandatory combination #2 is "high-contrast theme with keyboard-only
input"**, so M6 is about to test the exact surface that is broken.

The M6 preparation gate established the principle: known defects are fixed
before sessions, so participant time finds unknown ones. This is now a known
defect, and its fix is six call sites in one file. The snora architect
independently advises prioritising this phase over the others for exactly this
reason.

### Timing is close to free

M6's L3 sessions are blocked on participant recruitment. M6's L2 live run has
not happened either — its infrastructure is built and reviewed but unrun. Doing
this now costs nothing on the critical path, and it means **both** L2's
screenshots and L3's sessions record the appearance that will actually ship.

Doing it after L2 would invalidate L2's screenshot evidence. Doing it after L3
would devalue the sessions.

## Sizing — measured, not estimated

| Phase | Guide's framing | Our actual surface |
|---|---|---|
| 1 — version bump | one line | **one line** in `Cargo.toml` |
| 2 — theme emission | "highest value per line changed" | **one wiring point** — `main.rs:16` `.theme(App::theme)`; `App::theme()` (`app.rs:545`) already derives `Tokens` per `ThemeChoice` |
| 3 — dialog card and modal dim | optional | **six `snora::render` calls, all in `crates/app/src/shell/view.rs`** |
| 4 — chrome geometry | "most call sites to touch" | **zero** — `snora::widget::*` is used nowhere |

Phase 4 is inapplicable because this application builds its own chrome —
`shell/top_bar.rs`, `left_rail.rs`, `tab_bar.rs` — and passes it into
`AppLayout`. The snora architect has recorded this engine-only adoption pattern
as their only downstream data point on it.

**MSRV:** rustc ≥ 1.88 required from 0.25.3 onward, unchanged at 0.28. This
workspace declares 1.91.

## Goals

1. Be current on snora, on a non-breaking upgrade.
2. Fix the invisible `high_contrast_dark` modal dim.
3. Bring stock iced widgets onto the same token palette as snora's primitives.
4. Ensure M6 validates the appearance that will ship.
5. Change no behaviour — this is appearance and dependency only.

## Non-goals

- Redesigning any screen, layout, or interaction.
- Adopting `snora::design::widget::*` (Phase 4) — no call sites.
- Implementing responsive breakpoints on `responsive_render` (§7).
- Rewriting L2's scripted verification around the new identifiers (§7).
- Changing theme choices, token values, or the four presets we ship.
- Behaviour, tests, or the `WorkspacePort` boundary.

## Decision

### 1. Phase 1 — upgrade to 0.28, and verify the no-change guarantee

```toml
snora = { version = "0.28", features = ["widgets", "design"] }
```

snora guarantees rendered output is unchanged with existing call sites
untouched. **Treat that as a claim to test, not a fact to assume.**

> **Current as of snora 0.57.0 (2026-11-08), assessed 2026-11-09.** snora's
> general notice to app teams puts the release at **0.57.0**, fifteen minors
> above our pin, still on iced 0.14. **Nothing in it forces a change on us:**
> 0.57's two breaking removals are toast APIs (`toast::sweep_expired`,
> `ToastLifetime::DEFAULT`) and both live deprecations (the toast-hover trio,
> `keyboard::dismiss_on_escape`) are outside the surface this RFC pinned —
> `design::render`, `AppLayout`/`Dialog`/`Sheet`, `design::theme`, `Tokens`
> and two style helpers. `snora-control` became `snora-interaction`; we name
> neither. **Two items do matter when we move**: 0.54's **two AAA presets**,
> which bear on the readability question MK-059 left to M6's evidence, and
> 0.55–0.57's overlay/keyboard semantics, which this programme built for
> itself in `App::topmost_overlay()` and MK-023 — so the adoption is a design
> review, not a bump. **The pin holds through M6 deliberately**, because a
> snora release changes rendered appearance by snora's own account (the
> withdrawal below) and M6's evidence must describe the build it was taken
> from. Scheduled as **cycle C7 / RFC MK-062**, after C4 and before R2.
> Assessment: `.git-exclude/reviewed/2026-11-09-snora-0-57-0-assessment.md`.
>
> **0.65.0, 2026-11-18 — the second paragraph under the standing practice, and
> the first that touches a claim of ours.** Eight minors in ten days
> (0.57 → 0.65); we are now **twenty-three behind**. Assessed against the
> surface list above:
>
> - **nothing forces a change.** The right-hand-sheet width bug (0.4–0.61,
>   fixed 0.62) is `SheetEdge::End`; our drawer is `SheetEdge::Bottom` with
>   `SheetSize::Ratio(0.32)`, which the correction does not touch. The
>   typography correction binds an application that **redefined** `title`; we
>   redefine nothing — `theme::line_height` *reads* `text::title_line_height`.
>   0.62's chord change and 0.65's new controls are on the widgets path we do
>   not use;
> - **one item is about us, and it is a claim rather than code.** snora
>   reports that its preset contrast claims held for less than they said up to
>   0.62, and hold as stated only **from 0.63**. We run 0.42. Our own
>   guarantee never rested on theirs — MK-022's measure-on-our-surface rule —
>   but the **README repeated the vendor's phrasing**, and MK-050's rationale
>   paragraph still called the tokens "contrast-tested". Both corrected
>   2026-11-18;
> - **snora independently confirms MK-023's premise**, and widens it: *"iced
>   0.14's own form controls cannot be reached by the keyboard … only
>   `text_input` is reachable"*, naming `checkbox`, `toggler`, `radio`,
>   `pick_list`, `combo_box` and `slider`. Our region/cursor model is the
>   answer to exactly that, and `pick_list` is one of the widgets it wraps;
> - **four concrete inputs for C7's survey**, which is why the survey is worth
>   more now than it was on 2026-11-09: **0.62 and 0.63 move pixels** (the
>   contrast repairs are colour changes to the presets we render), **0.63**
>   changes `row_dir`'s return type, **0.64** removes the deprecated F6 types
>   and makes `direction` a required argument on eight widget functions, and
>   **0.65** adds keyboard-reachable form controls — a design question against
>   our own model, not a bump.
>
> **Survey run 2026-12-03 — C7's step 1 is done, and the answer is small.**
> 0.66 and 0.67 shipped after the 0.65 letter said there would be no 0.66, so
> the distance is **25 minors**. The survey was run against the **published
> sources** rather than the guides (0.62, 0.65, 0.66 and 0.67 are extracted in
> the local registry) and against a **detached worktree compiled at 0.67**:
>
> - **every item of our surface is present and unchanged** at 0.67 —
>   `design::render`'s signature, all eight `AppLayout` builders, `Dialog`,
>   `Sheet`/`at`/`with_size`, the enums, `design::theme`, the four `Tokens`
>   presets, `to_iced_color` and the five `style::text` line-heights. snora is
>   still on iced 0.14 and `design`-without-`widgets` still resolves;
> - **`cargo check --workspace --all-targets` is clean** and **470 + 57 + 27 +
>   4 tests pass**, including every contrast contract (D-13, D-21, D-30, D-36)
>   and the 320-cell headless layout matrix;
> - **the 0.62/0.63 contrast repairs do not move a single value we read** —
>   muted 4.55/5.01, cursor 6.70/6.78/10.25/11.75, focus-vs-resting
>   3.74/2.63/1.40/1.19, identical at both versions. Their repairs were to
>   pairings **snora** draws, and we draw none of them;
> - **the AAA presets do not answer the readability question.** They exist
>   under `design` alone (`Tokens::light_aaa`, `dark_aaa`) — but our `muted`
>   role is derived in our own `theme.rs` and reads **4.55 / 5.01 under them
>   too**. The architect's 2026-11-09 note that they "may already hold the
>   answer" is **retired by measurement**; if M6 says the text is hard to read,
>   the fix is ours, in `theme.rs`, at any snora version.
>
> **So C7 is a pin bump, a capture refresh, and one design decision** —
> whether 0.65's keyboard-reachable form controls should replace what MK-023
> built. The pin still holds through M6: our *measurements* do not move, but
> snora's own drawn chrome will, and M6's evidence must describe its build.
> Survey: `.git-exclude/reviewed/2026-12-03-c7-snora-survey.md`.
>
> **0.69.0, 2026-12-07 — twenty-seven minors, and the first notice whose
> breaking changes break other teams and not us.** Letter:
> `.git-exclude/upstream/snora/receive/0.69.0/snora-0.69.0-to-app-teams-release-news-2026-12-07.md`.
> Assessed against the surface list above, on receipt:
>
> - **nothing forces a change.** 0.68 and 0.69 require no code change by
>   snora's own account, and the one release since the 0.65 letter that can
>   stop a consumer compiling — **0.67's `Icon` becoming `#[non_exhaustive]`**,
>   which needs a `_` arm — does not reach us: the only `Icon` in the tree is
>   `iced::widget::pick_list::Icon` (`theme.rs:734`), and it is **constructed,
>   not matched**;
> - **the one reply snora asks for does not apply, so nothing is sent.**
>   RFC-148 (0.70) asks any team that expires toasts snora does not draw,
>   through `Holds::sweep`, to say so — *"nothing would expire them after
>   0.70."* `Holds`, `on_toast_attention` and `toast` appear **zero times** in
>   `crates/`. The letter asks for no other reply;
> - **0.70's compile break is outside our surface as well.** RFC-149 turns
>   `design::button` and the design chips into builder types needing `.into()`.
>   We call neither: our chips are our own (`shell/top_bar.rs:224` with
>   `theme::chip_style`) and our buttons are iced's;
> - **one item does reach us, and it is appearance, not code.** From 0.68 a
>   **raised card and a tooltip draw no shadow in the two high-contrast
>   presets**. We render four dialogs and the bottom drawer through
>   `snora::design::render` with snora's own `Dialog` and `Sheet`
>   (`shell/view.rs:77-116`), so the card snora draws for them is in scope.
>   This **extends the lifting condition of 2026-10-21** from the modal dim to
>   the card itself: the upgrade's first task re-captures M8's Pass A in both
>   high-contrast presets **for the dialog card and the sheet**, not only for
>   the dim. Our own surfaces are untouched — every `Shadow` we draw is built
>   in `theme.rs`, which has recorded since MK-022 that high contrast carries
>   separation by **border** because a shadow alone does not (`theme.rs:38`),
>   and our ⓘ hint is `iced::widget::tooltip` with our own bubble style
>   (`widgets/mod.rs:140`), not snora's;
> - **two inputs for C7, neither a decision today.** 0.69 adds `soft_light`,
>   `soft_dark` and `Appearance { scheme, contrast }`: the AAA presets were
>   retired as an answer to the readability question **by measurement** — our
>   `muted` is derived in `theme.rs` and read 4.55/5.01 under them too — so the
>   soft presets get the same measurement before any hope is attached to them,
>   and whether apimokka should offer six presets rather than four is a product
>   question for after M6. And 0.69's RFC-147 scrolls keyboard-moved focus into
>   view, which **this programme built for itself** (`app.rs:1996`'s `snap_to`,
>   with `region_cursor.rs` asserting that landing on a scrolling region
>   batches it), so adoption checks for a double scroll rather than assuming a
>   gain;
> - **§7's example-copy findings do not reach us** — apimokka never began as a
>   copy of a snora example — but one deserves its reason rather than its
>   conclusion. *"Eleven used iced's `button`, which no key can press"* is true
>   of our buttons too, and it costs us nothing because MK-023's region cursor
>   dispatches each control's own `activation_message` on Enter instead of
>   relying on the widget being keyboard-activatable. That is the same
>   confirmation 0.65 gave for iced's form controls, arriving a second time.
>
> **0.72.0, 2026-12-15 — thirty minors, and the last letter snora will send on
> a schedule.** Letter:
> `.git-exclude/upstream/snora/receive/0.72.0/snora-0.72.0-to-app-teams-release-news.md`.
> Assessed against the surface list above, on receipt — and the surface was
> re-inventoried rather than assumed: `AppLayout`, `Dialog`, `Sheet`/`SheetEdge`/
> `SheetSize`, `LayoutDirection`, and `design::{render, theme, Tokens,
> style::text, style::color::to_iced_color}`. **No snora widget appears in
> `crates/` at all** (0 occurrences of its button, chip, radio, select, slider,
> checkbox, toggle, list or text input).
>
> - **Nothing forces a change, and the one re-check does not apply to us.**
>   0.70's compile break — `design::button` and the design chips returning
>   builder types — is outside our surface, for the third notice running. The
>   0.71 item snora asks teams to re-check is `AppLayout::header_menu`: its
>   rustdoc had told consumers to set an **empty** element to opt into the
>   click-outside backdrop, which then covers the page while no menu is open.
>   **Checked, not assumed:** `header_menu` is called exactly once
>   (`shell/view.rs:103`), inside the `Overlay::WorkspaceMenu` arm only, always
>   with the real menu element. Task 034's one-overlay-construct-per-frame rule
>   (D-22) is why we never had the empty-element shape to begin with. And
>   0.73's removal of `on_toast_attention` reaches nothing: it, `Holds` and
>   `snora::toast` are still 0 occurrences.
> - **0.73's disabled-control redraw changes none of our screenshots**, which
>   is the opposite of what the letter's *"screenshots of disabled controls
>   will change"* invites one to assume. Every form control we draw is iced's,
>   styled by our own `theme.rs`; the checkbox, toggle, radio group, select and
>   slider snora is repainting are ones we do not use. What is worth keeping is
>   the **vocabulary**: *filled means on, empty means off, a slash means
>   unavailable*, labels at ≥4.5:1, and a "not allowed" pointer. **D-56** — the
>   rule editor offering PATCH, which the engine refuses — is scheduled after
>   M6 and its fix was specified as *"the choice stays, drawn as unavailable,
>   with the reason said"*. If C7 lands ≥0.73 first, that fix should borrow
>   this vocabulary rather than invent a second one.
> - **One item has real design value, and it is adoption, not migration:
>   0.72's `snora::list`.** Rows keep their own focus, caret, scroll and open
>   state through every insert, removal, move and swap, **with no id on any
>   control** — joined by 0.70's RFC-149, where an id keeps focus when rows
>   arrive around it. That is exactly the defect class this programme has been
>   paying for: **D-33** (condition rows collapse and a matched header value is
>   not drawn), **D-37/D-40** (iced keys widget state by tree position, so a
>   conditional child above a focused `text_input` eats the next keystroke) and
>   task 047's empty-`Vec` treatment. We solved each by discipline — a
>   permanent slot, an empty `Vec`, `.extend` below never `insert` above — and
>   the discipline holds, which is why this is **not** urgent. **Corrected
>   2026-12-15, after reading 0.72's source instead of its letter:** this
>   paragraph first said adoption would *replace* our row rendering, and that
>   is wrong. `List` keys a row's state to a key the consumer gives and takes
>   **no focus of its own** — *"the keyboard route is a column's … Tab moves
>   through its rows' controls in order"* — and its own example puts a plain
>   `iced::widget::text_input` in a row. So it **wraps** rows and leaves their
>   content ours, sits beside MK-023's region cursor rather than fighting it,
>   and the adoption is narrower and cheaper than the first reading claimed.
>   Still **MK-062 step 2** and still allowed to say *"not yet"*, but on cost,
>   not on conflict.
> - **Two inputs for C7, neither a decision today.** 0.71's
>   `Tokens::with_text_scale` (text and targets to 200 %) is a candidate to
>   replace the **display-mode dance** the M6 run sheet currently carries for
>   the 200 % segment — `niri msg output … scale 2.4` with a mode change first
>   to keep the logical height above 880×700 — and could make that probe
>   scriptable at L2. **After M6, not before:** changing how the segment is
>   produced mid-cycle would change the evidence basis it is being produced
>   for. And 0.72's opt-in `system-appearance` (the person's colour scheme and
>   whether they asked for more contrast, on all three platforms) carries a
>   risk our rig makes concrete: if the application followed the host, **a
>   capture's theme would depend on the machine that took it**, and the frame
>   manifest's ground-pixel check exists precisely to refuse evidence whose
>   pixels contradict its declared theme. Adoptable only if it stays
>   overridable, and the rig keeps forcing the preset.
> - **Read in the source, not the letter (2026-12-15).** 0.70–0.72 are in the
>   local registry cache, so three claims were checked rather than taken:
>   **`with_text_scale` reaches nothing we draw today** — its rustdoc is
>   explicit that a scale *"does not reach … iced's own widgets (which take the
>   host's default size, fixed at start-up)"*, and all nine of our sizes are
>   hand-written constants in `theme.rs`, two of which (`CAPTION` 12.0, `MONO`
>   13.0) have no snora role at all. The gain is real but **conditional on
>   re-sourcing our sizes from the tokens**, an MK-059 change touching every
>   view and every size assertion: that price belongs in MK-062 beside the
>   probe's answer, not in a letter's summary. **`system-appearance` cannot
>   override an explicit choice** — `resolve` fills only what the system left
>   open, our default stands until the system answers, nothing is guessed, and
>   snora installs no subscription — so the capture risk is handled by leaving
>   the feature off in the rig. But the source names a cost the letter did not:
>   on Linux it brings the zbus/mundy D-Bus stack **with three
>   unmaintained-crate advisories (`RUSTSEC-2026-0370`–`-0372`)**. Under
>   MK-054 that is *recorded, not denied* — vulnerabilities deny, unmaintained
>   and unsound warnings are inventoried for R1 and *"not silently promoted"* —
>   so it would not red the gate, and it is a dependency-weight decision for
>   C7 rather than a blocker. Checked before claiming otherwise.
> - **Three questions, one letter, accepted by the owner 2026-12-15 and dated
>   for sending:**
>   `.git-exclude/upstream/snora/send/2026-12-15-apimokka-three-questions-on-0-71-to-0-73.md`.
>   **The convention, as the owner holds it: `send/draft/` until it is sent,
>   `send/` once it has gone.** The architect got there and then undid it. The
>   letter was written to `send/draft/`, which was right; the owner's *"unseen
>   to me"* was about the **file**, hidden under a dot-directory in a tree with
>   a sibling copy, and they found it — *"Seen after all"*. Read as a complaint
>   about the location, it produced a removed subdirectory, a `README.md` that
>   the owner then had deleted because a note among the letters reads as a
>   letter, and a convention invented against the one already in use. All of it
>   is reverted: the subdirectory is back, the unsent letter is in it, and the
>   only line kept is the `**Status.**` line, now *"Accepted and sent by the
>   project owner 2026-12-15"*,
>   which the folder cannot say. **The lesson is not about folders**: when the
>   owner reports not seeing something, establish whether it is missing or
>   merely hidden before redesigning anything around the answer
>   — whether a consumer is meant to scale its own pointer targets by
>   `text_scale().factor()` at 200 %; whether multiplying our own two
>   role-less sizes by that factor is supported (a documented line is enough);
>   and whether the 0.73 disabled vocabulary will carry a **reason**, which is
>   D-56's whole difficulty and is worth asking *before* 0.73 ships. Plus one
>   acknowledgement, not a question: the breakpoint thresholds their 0.65
>   letter asked for are still owed and arrive after M6, so our silence is not
>   a refusal. The two questions their own sources answered are listed in the
>   letter as answered, so they need not spend time on them.
> - **Sent 2026-12-15.** The letter went the same day it was accepted, and the
>   owner filed it in `send/` themselves. A reply is plausible but not owed:
>   snora writes *"when a team asks"*, and we asked — but we also told them
>   none of it is urgent and none of it needs a release. **If an answer
>   arrives it gets a paragraph here on receipt**, like any notice. If none
>   arrives, the three questions are resolved the same way the rest of this
>   block was: by reading their published source at C7, where the targets and
>   text-scale questions bear on MK-059 and the disabled-reason question on
>   D-56.
> - **Answered 2026-12-15, same day, and all three questions landed.** Reply:
>   `.git-exclude/upstream/snora/receive/0.72.0/snora-0.72.0-to-apimokka-answers-2026-12-15.md`.
>   - **Targets: our recipe is the intended one.** Multiply our own padding by
>     `tokens.text_scale().factor()`; `targets.min` is an absolute minimum a
>     scale never touches, snora's own controls grow their targets with their
>     text, and a control we draw does not. **Their rustdoc said *"a control's
>     floor already follows its text"*, which holds only of their controls, and
>     it is corrected in 0.73.0.** So a future text scale costs us *two*
>     multiplications, sizes and padding — the price MK-062 must carry, not one.
>   - **A hand-set size: multiply it, and that is supported.** Confirmed, with
>     their ambiguous sentence also corrected in 0.73.0. **They have no caption
>     and no monospace role — the smallest is 14 px** — recorded in MK-059
>     beside the 12.0 decision, with our use case logged and apimokka named as
>     the first to raise it.
>   - **A disabled control's reason is ours to say, in text beside the
>     control** (their RFC-150 R-7), and deliberately **not** a tooltip or a
>     hint on the option: arrow keys skip an unavailable option, so a reason
>     attached to it is unreachable by keyboard, and a hover-only reason
>     excludes keyboard users altogether. That settles **D-56**'s mechanism,
>     which this programme had left open, and it **needs no upgrade** — the
>     pattern works with the iced controls we draw. Their 0.74 RFC-151 goes
>     further and prefers a control that *stays enabled and says what is
>     missing when it is used*, which is what task 056 already made our method
>     field do.
>   - **The thresholds:** *"no hurry — numbers with your observations attached
>     are worth more than numbers soon."*
>   - **Their copy carries an internal block** their own note says to delete
>     before sending (a commit hash, a triage filename, a release-timing
>     instruction). Harmless, and ours alone since this letter went only to us,
>     but worth one courtesy line **in our next letter rather than a relay of
>     its own** — the thresholds after M6 are the natural carrier.
> - **The operational change matters more than any of the above.** This is the
>   **last letter on the planned schedule**: from here snora writes only when
>   something is broken for us now, when a claim we acted on is withdrawn, or
>   when we ask. So drift control stops being notice-driven. C7's step 1
>   already ran against **published sources and a detached worktree**, not the
>   guides, which is the right method and is now the only one — but the
>   *trigger* must change with it: the next survey is scheduled by us at C7,
>   not prompted by an envelope. **Nothing is relayed to the owner**: no reply
>   is asked for, nothing is broken, and the one re-check came back negative.
>
> **0.74.0, 2026-12-22 — the first notice assessed against 0.73 rather than
> against the 0.42 pin.** Letter:
> `.git-exclude/upstream/snora/receive/0.74.0/snora-0.74.0-to-app-teams-release-news.md`.
> All three headline items are widget changes, so the assessment went past the
> surface list to the published sources: the only question is whether any of
> them reaches the drawing path we use.
>
> - **The compile break does not reach us, and that is proven rather than
>   inferred.** `design::button`'s `_maybe` variants, `design::chip::filter`,
>   `snora::control` and `snora::design::control` now take the writing direction
>   as their last argument. We call none of them, and `snora = "0.74"` **with no
>   other edit passes the full gate — 767 tests, exit 0** (run in the worktree
>   on 2026-12-22 and reverted). **The lockfile figure I published with that run
>   was wrong and is corrected here**: I read `cargo update`'s console summary
>   through `tail -3` and called it the delta, having never diffed the lock. The
>   real delta is **18 insertions, 17 deletions** — **six** snora packages move
>   in lock-step, `snora-widgets` gains an `iced_core` edge, and **five edges of
>   non-snora packages are re-pointed** (`errno`, `rustix`, `tempfile`,
>   `winapi-util` to `windows-sys 0.61.2`; `tempfile` to `getrandom 0.4.2`).
>   The dev team measured it and **stopped the task on it**, as the task told
>   them to. Those five are **not 0.74's doing**: at 0.73, with no manifest
>   change, `cargo update -p snora` under cargo 1.100.1 re-points exactly the
>   same five (their diagnostic A). They are our lock drifting behind our cargo,
>   and they land in a commit of their own.
> - **The 44 px is the item worth writing down, because it missed us by a week.**
>   A disabled button, chip or control with words is **44 px wider in every
>   state** at 100 % text. Our top bar's floor was set **the same day** at
>   1040 px with **10.7 px** of headroom (D-35, task 084); snora's widening
>   would consume that four times over. It cannot touch us — we instantiate no
>   snora widget, our buttons are iced's and our chips are our own with
>   `theme::chip_style` — but it records a coupling that was not obvious before:
>   **the window floor and the widget library are one decision, not two.** Any
>   future move to snora's controls re-opens D-35, and the floor would have to
>   be re-measured before the move, not after.
> - **The drawing path is byte-identical, so there is no open pixel question.**
>   `snora-design`'s sources do not differ at all between 0.73 and 0.74 (only
>   Cargo metadata and README); `snora/src/design/render.rs` is identical and
>   only its tests differ; the facade's `design.rs` changes are `control`'s new
>   argument and the `text_input` re-export. The widget diffs are confined to
>   `button.rs`, `chip.rs`, `form.rs`, `progress.rs` and `toast.rs`, and the
>   fade the letter retires (`const FACTOR: f32 = 0.45`) lived in
>   `snora-style/src/button.rs`. Unlike 0.73's shadow question, the capture pass
>   is a **confirmation**, not an investigation.
> - **The text input is an input for C7, not a decision today.**
>   `snora::text_input` is legible with no styling. We have
>   `theme::text_input_style`, which exists only because D-15 found iced's
>   default running unexamined; snora's would retire it. Settings' fields carry
>   recorded frames and M6's sittings are the critical path, so the earliest
>   this can be weighed is after M6.
> - **The two sentences to re-check were never quoted here.** "Never clipped"
>   and "no IPC" appear **nowhere** in the repository. The one near-hit is our
>   own run sheet asking the owner to look for clipped text
>   (`MK-056-ux-acceptance-protocol/059`, item 2) — an observation prompt, not a
>   quotation of a snora guarantee.
> - **Nothing is relayed to the owner.** No reply is asked for and nothing
>   forces a change. The one decision it raises — take 0.74 — is mine to
>   schedule, and goes out as **task 085**.
>
> **0.76.0, 2026-12-24 — the first notice that reports a fault we may share, and
> the first since 0.73 that is not a free bump.** Letter:
> `.git-exclude/upstream/snora/receive/0.76.0/snora-0.76.0-to-app-teams-controls-that-did-not-fit.md`.
> In 0.75 and earlier, a dialog taller than its window had buttons that were
> **not drawn and still Tab-reachable and Enter-pressable**; side bars and narrow
> rows did the same. 0.76 scrolls what does not fit and refuses to press a
> control with no visible size.
>
> - **This one reaches our surface, unlike 0.74's.** `snora/src/design/render.rs`
>   is byte-identical 0.74 → 0.76, but it `use`s `crate::overlay::dialog`, and
>   **`overlay/dialog.rs` changed**: the card's content is now wrapped in
>   `scrolling_layer(…, ScrollKeys::Always, …)`. We render four dialogs and the
>   bottom drawer through `design::render` with snora's own `Dialog` and `Sheet`,
>   so **the bump is a behaviour and appearance change on a path we use**, not a
>   version string. Their note says content that fits is laid out as it was;
>   that is exactly what our six frames and the dialog captures are for, and the
>   rig can take them again since task 086.
> - **Their one request is a real question about our own tree, and I have
>   registered it rather than answered it.** *“Check a row of your own that holds
>   more controls than fit — snora cannot wrap it for you.”* Ours is the top bar.
>   Task 084 proved **no cell is over-full at the floor** on all six CI legs, but
>   that is a layout claim; **nothing in the tree says whether a clipped control
>   stays in `Region::order_for`**. **D-87**, S2 if present, and its answer
>   decides whether the 0.76 bump is a fix for us or only an upgrade.
> - **Where we have deliberately diverged, and it stands.** 0.76 shows long names
>   **whole**, on a further line. We **cut** ours to a measured budget
>   (`shell/name_fit.rs`, tasks 083–084) because the top bar is one row and
>   wrapping it would move every control below. Different problem, different
>   answer; the divergence is intentional and recorded here so it is not read as
>   drift.
> - **Nothing is relayed to the owner** — no reply is asked for. The sequencing
>   is mine: **D-87 first, then the bump**, because the investigation tells us
>   what the bump is worth.
>
> **0.78.0, 2026-12-31 — one item is already closed here, the other is C7's.**
> Letter:
> `.git-exclude/upstream/snora/receive/0.78.0/snora-0.78.0-to-app-teams-one-match-arm-and-zbus.md`.
> Two items, and they land very differently.
>
> - **The `zbus` advisory is `RUSTSEC-2026-0724`, which is our own D-94, closed at
>   task 095 on 2026-12-28 — three days before the letter.** Nothing to do, and
>   `cargo update -p zbus` would be a no-op: re-verified today, `zbus`,
>   `zvariant`, `ashpd` and `dark-light` are **all absent from `Cargo.lock`**,
>   because the workspace sets `default-features = false` on iced and lists the
>   seven defaults it keeps, `linux-theme-detection` not among them. Their letter's
>   own caveat — *"if you turned iced's `linux-theme-detection` off … it does not
>   come from snora or iced"* — is exactly our case. The standing instruction that
>   keeps it true (re-read iced's `[features] default` on every bump) is already
>   recorded in this roadmap and needs no second copy.
> - **The `MenuAction::MenuCloseRequested` arm is C7, and it is not a compile
>   break for us.** We are pinned at 0.74 and a bump is not an adoption. We *do*
>   use the header menu — `shell/view.rs:103-104` wires `.header_menu(…)` with
>   `.on_close_menus(Message::CloseWorkspaceMenu)` — but we **match on no
>   `MenuAction` anywhere** (checked), so there is no `match` to extend and no
>   wildcard hiding a dead arm. What to carry into MK-062 instead is the
>   *behaviour*: 0.78 closes a header menu on an outside click **and on Escape
>   with nothing wired**, while we already close it ourselves on both paths, and
>   task 089's invariant (`enforce_overlay_scope`) is what currently guarantees
>   the menu cannot outlive its screen. Two closers for one menu is the shape to
>   check at the bump, not a defect today. *"Tab goes round at the last control"*
>   joins 0.77's Tab item as MK-023's business.
>
> **Nothing is relayed to the owner**, and no reply is needed.

> **0.77.0, 2026-12-27 — the notice that ends the idea of a cheap snora bump.**
> Letter:
> `.git-exclude/upstream/snora/receive/0.77.0/snora-0.77.0-to-app-teams-tab-works-by-itself.md`.
> `snora::render` now **answers Tab and Shift+Tab itself**, because a window
> whose application had not wired the key had controls no keyboard could reach.
> Good for them, and **it collides head-on with MK-023**.
>
> - **Their own letter names our case: *“If you use Tab for something else, your
>   listener no longer hears it.”*** We use Tab for the region cursor — the
>   keyboard model this programme spent MK-023 building. And the collision is
>   silent by construction: `global_key_message` returns `None` for any event
>   iced reports as **`Captured`** (`app.rs`, with **`Escape` as the one named
>   exception**, handled above that guard). **Tab is not an exception.** So if
>   `render` captures Tab, our Tab arm is never reached, `Region::order_for`
>   stops receiving the key, and snora's focus moves instead — **with nothing
>   failing to compile and no warning**, which is what their letter says to
>   expect.
> - **What does *not* apply to us:** we stack no layer over `render` — every arm
>   of `shell/view.rs` returns `snora::design::render(…)` as the whole view — so
>   the `answer_tab(stack![…])` wrapper they ask for is not our fix. And we call
>   neither `snora::keyboard::traverse` nor iced's `focus_next`, so there is no
>   double-move to delete. **Our problem is the opposite of the one they
>   documented: not focus moving twice, but our own key never arriving.**
> - **With 0.76's finding beside it, the conclusion is structural.** Task 091
>   measured that 0.76's scrolling dialog **would not have fixed D-87 for us** —
>   it turns *squeezed-to-nothing* into *scrolled-away*, with the cursor still
>   able to stand on a button reachable only by scrolling. So 0.76 brings no fix
>   we need, and 0.77 takes away the key our accessibility work is built on.
> - **Decision: the snora pin holds at 0.74, and moving past it is no longer a
>   bump task.** It is **MK-062 / C7** — a negotiation between snora's keyboard
>   model and ours, to be opened with M6's findings in hand, and it may well end
>   in *“not yet”*. **Nothing is relayed to the owner**; no reply is asked for,
>   and nothing forces a change today.
>
> **Standing practice from here, set with C7's conditional authorization on
> 2026-11-09:** every snora notice that arrives gets **one paragraph here**,
> assessing it against the surface list above, written on receipt rather than
> at adoption time. It is cheap — this one took a single pass — and it is what
> keeps the distance known instead of discovered. A notice that contains a
> decision goes to the project owner; one that does not, like 0.57.0's, stops
> here.
>
> **The quoted claim was withdrawn by snora on 2026-10-20.** Their docs had said
> that without the `design` feature, rendered output *"is unchanged from v0.25 —
> a guarantee, not an aspiration"*; they now state it has not held since at least
> 0.42.0, because releases since changed default-path appearance (toast colours,
> sidebar buttons, the tab bar, label sizes) without the sentence being amended.
> **What holds is composition only**: layer order, which surfaces appear, how they
> dismiss, how they mirror.
>
> **Nothing in this RFC needs retracting, for two independent reasons.** The
> withdrawn sentence is scoped to consumers compiling **without** `design`, and we
> have had `design` enabled since MK-050 — so it never bound us. And the next
> paragraph of this section, plus §5's caveat below, already recorded the narrower
> reading in August 2026, in almost their new wording: *"`render_semantics`
> asserts composition — layer order, which surfaces materialise, dismissal, RTL
> mirroring — and nothing in their CI compares pixels."* The instruction to treat
> it as a claim to test rather than a fact is what kept the record correct.
> Annotated here so a future reader cannot lift the quoted claim without the
> qualification that followed it. Capture
screenshots of the principal screens in all four presets before and after the
bump alone, with no other phase applied. Any visual difference at this point is
a snora bug, and the handoff asks for it to be reported.

**One exception to read deliberately.** Through 0.27.1 everything added was
`design`-gated. 0.28's **stable surface identifiers are unconditional** — the
only thing in the whole jump that is not opt-in. An `Id` has no rendering
effect, so appearance is still guaranteed, but anything that walks or snapshots
the widget tree will now see labels that were not there before.

Verified for this codebase: we have no `iced_test`, no `widget::Id` usage, and
nothing that snapshots a widget tree — every `snapshot` reference in
`crates/app/src` is our own `WorkspaceSnapshot`. **The unconditional identifiers
are inert here.** Recorded so the exception is not mistaken for a risk we
overlooked.

### 2. Phase 2 — theme emission

**This corrects an existing inconsistency, not a cosmetic preference.**
`ThemeChoice::iced()` (`app.rs:77-99`) returns iced's *own* `Theme::Light` and
`Theme::Dark` for two of the four presets, and a snora-token-derived custom
palette only for the two high-contrast ones. So in Light and Dark — the presets
most users see — stock iced widgets draw from iced's built-in palette while
everything around them draws from snora tokens. **Two palettes in one window.**
Only the accessibility presets are internally consistent, which is backwards.

Wire `snora::design::theme(&Tokens)` into iced's `.theme()` hook so stock
`text_input`, `pick_list`, `scrollable`, and the window background follow the
same palette across all four presets.

The snora architect has confirmed this is precisely the condition
`design::theme` was built to remove, and that they had no downstream instance of
it before ours.

**Expect a visible change in Light and Dark**, and do not mistake it for a
Phase 1 guarantee violation — that is why Phase 1 is verified separately and
first.

**Verification:** switch to `high_contrast_dark` and confirm stock controls
change too. If only snora's own primitives change, the theme is not reaching
iced.

### 3. Phase 3 — dialog card and modal dim

Replace all six `snora::render(layout)` calls in `shell/view.rs` with
`snora::design::render(layout, &tokens)`. This is the phase that fixes the
invisible modal dim.

In the two light presets the card's fill is bitwise identical to the *undimmed*
page background by the token data's own design. Expected, not a defect to chase.

> **Correction, 2026-08-19 — this is wrong, and it came from snora.** They
> described the dialog card as border-defined against the modal dim, citing
> WCAG 2.1 SC 1.4.11. Measured by arama over photographic content and
> re-derived across the full content range, **it is not**: the border reaches
> **1.00:1 against the dim — invisible — in every preset** at some content
> luminance. What actually separates the card from the dimmed page is the
> **dim-to-fill step**, 3.16:1 or better everywhere.
>
> So the card is **fill-defined against the dim, and border-defined against its
> own surface**. The 0.34.0 border repair is still real and still necessary — it
> does its work at the card's *inner* edge, border against the card's own fill,
> at 3.38:1 (light) and 3.17:1 (dark). It simply does not do the job we were
> told it did.
>
> **Nothing rendered changed and no colour moved.** Only the explanation was
> wrong, and only the record needs fixing.


### 4. Phase 4 — explicitly out of scope

Zero call sites. Recorded so a future reader does not conclude it was
overlooked.

### 5. Verify every preset, not just the default

The handoff names this as the item most likely to be skipped and most likely to
surface a problem, and records that the defects found during snora's own
milestone were nearly all preset-specific and nearly all in high contrast.

All four presets are checked for each phase adopted. A pass recorded only
against the default is not a pass.

### 6. Feedback — sent, answered, and what remains owed

Our field feedback was sent and has been answered in full
(`reply-to-feedback-2026-08-04.md`, bundled with the 0.28 handoff). All four
requests received a disposition; three shipped:

| Request | Disposition | Shipped |
|---|---|---|
| Width-responsive layout | Width exposure **accepted**; breakpoint behaviour deliberately deferred pending evidence | `snora::responsive_render`, 0.28.0 |
| Assistive-technology position | **Accepted** — position stated with an explicit reconsideration trigger (iced exposes an accessibility API) | docs, 0.27.1 |
| Focus visibility | Already documented; **discoverability fixed** with a consumer-facing guide. Interim wrapper **declined** | 0.27.1 |
| GUI testing affordances | Stable identifiers **accepted**; a test harness **declined** as a firm non-goal | 9 identifiers + per-toast, 0.28.0 |

**A correction we owe.** Our feedback stated the focus limitation was
"discoverable only in a migration guide's 'not available' section." That was
wrong: it is documented in `contributing/semantic-accessibility.md`,
`contributing/accessibility-checklist.md`, and the API docs. We inferred a claim
about snora's documentation as a whole from the two migration guides we had been
sent. The correct statement would have been scoped to the materials in hand.

The underlying observation still landed — snora treated our not finding it as a
navigation finding and shipped a consumer-facing accessibility guide — but the
overreach was ours and is recorded here rather than left in their correspondence
uncorrected.

**Still owed to snora**, after adoption:

- whether the Phase 1 no-visual-change guarantee held across all four presets;
- which parts of `AppLayout` we use and which we ignore;
- which breakpoint thresholds we pick, if we implement them, and whether width
  alone sufficed or we wanted height — this is the evidence that decides whether
  snora ever ships breakpoint behaviour;
- whether the identifier set is the right set, and specifically anything our
  scripted verification reaches for that has no identifier.

## 7. What 0.28 unlocks that this RFC deliberately does not do

Both new capabilities answer problems this programme found. Neither belongs in
MK-058, whose scope is the dependency and the appearance. Recorded so they are
not lost.

**`responsive_render` makes MK-024 implementable.** We found this week that
MK-024's four breakpoints were never implemented, and that neither the app nor
snora could observe window width. snora now supplies the width. Implementing
MK-024 is a behaviour change requiring its own decision — including the prior
question of whether MK-024's `Implemented (v0.6.0)` status should be corrected.
Note that snora prescribes no thresholds deliberately, and has asked for ours as
the evidence deciding whether they ever ship breakpoint behaviour.

**Stable identifiers materially change L2's approach.** Task 008's central
difficulty was that the application is externally unobservable except for its
window title. `snora-modal-dim`, `snora-dialog-card`, `snora-sheet-panel`,
`snora-header`, `snora-sidebar`, `snora-body`, `snora-footer`,
`snora-menu-backdrop`, `snora-toast-stack`, and per-toast identifiers are now
addressable, and are a compatibility surface — renaming one is a minor bump,
recorded in their versioning policy.

**Correction, 2026-08-04.** The claim above that identifiers make L2's dialog
and drawer verification tractable is **wrong**, and it was checked after M8
landed rather than before it was written.

`iced::widget::Id` lives inside iced's widget tree. It is not surfaced to the
compositor, to X11, or to any accessibility API — so a process driving the
application from outside with `xdotool` or `niri msg` cannot see one. L2 is
external scripted verification; the identifiers are internal. They do not help
it.

What they do help is **in-process** testing, and snora's own testing guide is
explicit about the shape it expects: assert against application state, keep
`update` pure, and accept that "what you cannot test with this approach is the
rendered pixel output." That is the pattern this codebase already follows in its
203 reducer tests.

So the identifiers change nothing for L2, and the useful follow-up is narrower
than stated: they would matter only if this project revisited an in-process
harness such as `iced_test`, which MK-053's DEC-006 judged immature and which
snora has suggested — without pressing — may be worth re-examining.

**Task 008 is still revisited after M8**, but for a different reason: M8 changed
the appearance, so L2's captures must record the post-M8 look, and M8's own
four-preset capture can share the same live session.

### snora 0.29.0 — adopted before M8's capture (Phase 5)

This RFC keeps its `0-28` filename. It is the snora-adoption RFC, and 0.28.0 is
what Phases 1–3 shipped, so the name stays historically accurate; 0.29.0 is a
one-line follow-on folded in here rather than given an RFC of its own, which
would be overhead disproportionate to a version bump with nothing to migrate.

snora sent an unprompted heads-up
(`.git-exclude/tmp/note-2026-08-15-upgrade-before-identifier-work.md`) after our
post-adoption report: **do identifier work on 0.29.0, not 0.28.0.**

**What changed.** On 0.28.0, `snora-dialog-card` is attached to the dialog's
centring wrapper — a container filling the window — so it resolves to
window-sized bounds and never to a card. 0.29.0 splits it: `snora-dialog` is the
centring container, `snora-dialog-card` becomes the actual card on the `design`
path we adopted in Phase 3.

**Why the warning matters.** These are plain strings. An assertion written
against 0.28.0's `snora-dialog-card` would, after upgrading, silently resolve a
much smaller element with no compile error and no failing test. snora shipped
the rename on the explicit premise that no consumer had adopted 0.28.0
identifiers — a premise our own report confirmed.

**Sequencing decision, superseded — see below.** The position first recorded here
was *upgrade after M8 closes, not before*, on the reasoning that a new minor
version underneath a nearly-closed milestone re-opens it for no benefit. That
reasoning rested on one unknown: whether 0.29.0 changes rendered appearance. The
migration guide had been referenced rather than bundled, so the answer was
snora's claim rather than something we had read.

**Sequencing decision as settled, 2026-08-15: upgrade to 0.29.0 first, then
capture.** We asked for the guide; snora supplied it
(`.git-exclude/tmp/app-team-snora-0.28.0-to-0.29.0.tar.gz`) with the appearance
question answered directly and by evidence, not assertion — a semantic diff of
the two tags with comments and formatting normalised away. Exactly two files
change behaviour: `overlay/dialog.rs`, where `.id()` moves to a different
element, and `identifiers.rs`. Everything else is doc comments, `rustfmt`, or
tests. `render_semantics`, the suite backing the no-visual-change guarantee, is
semantically unmodified across the span.

That inverts the decision. The capture's entire value is that it records the
version we ship. Capturing at 0.28.0 and bumping immediately after would produce
evidence for a version we are about to leave, and no pixel evidence for the one
we keep. The cost that argued for waiting — re-opening a closed milestone — is
one line in `Cargo.toml` with nothing to migrate, verified below.

**Nothing to migrate, verified rather than assumed.** The guide names one risk
the upgrade cannot catch mechanically: a test asserting on `snora-dialog-card`
does not fail, it silently starts resolving the styled card instead of the
window-sized wrapper. `grep -rn 'snora-dialog'` across the tree returns prose in
two RFCs and no code. There are no identifier assertions to re-read. MSRV is
unchanged at 1.88, and the public API is 157 items at both tags, compared as
sets.

**One caveat snora stated unprompted, and it argues for the capture rather than
against the upgrade.** The no-visual-change guarantee is *test-backed, not
pixel-verified*: `render_semantics` asserts composition — layer order, which
surfaces materialise, dismissal, RTL mirroring — and nothing in their CI compares
pixels. No downstream team has ever checked it visually. That makes the 0.28→0.29
comparison the one snora most wants and the one nobody has run, which is why
owner task 001's optional pass has been retargeted onto it. 0.28.1 sits between
and is documentation only.

**Our §2 correction changed their documentation.** snora had recorded the premise
behind the rename as "confirmed, then expired", the expiry being an identifier
task they inferred we had scheduled. `contributing/versioning-policy.md` now says
the premise holds, with the reason we supplied: `Id`s serve in-process harnesses
only. They also recorded the process lesson — ask the adopter, do not infer from
their last reported version — and fixed the twice-repeated bundling gap at its
root, with a script that walks every link to closure and refuses to produce the
tarball if one does not resolve inside it.

**Useful detail recorded now so it is not rediscovered:** three of the ten
identifiers will never render for this application — `snora-sidebar`,
`snora-footer`, and `snora-toast-stack` with its per-toast scheme — because we
populate none of those `AppLayout` slots. The seven that will:
`snora-menu-backdrop`, `snora-modal-dim`, `snora-dialog`, `snora-dialog-card`,
`snora-sheet-panel`, `snora-header`, `snora-body`.

### snora 0.42.0 is frozen through M6 — decided 2026-09-12

snora released 0.48.0 and sent a migration note for 0.46 → 0.48
(`.git-exclude/tmp/snora-0.46-to-0.48-upgrade-note-2026-09-12.md`). **We stay on
0.42.0 until M6's sessions are complete.**

**Their own note is the strongest argument for not moving.** It opens: *"Neither
changes any API, any rendered appearance, or any feature resolution."* An upgrade
whose vendor states it buys nothing observable, taken at the moment the only
remaining work is human acceptance sessions, is cost with no named benefit.

**And it is more than two minors.** We are on 0.42.0; this note covers 0.46 →
0.48, so adopting 0.48.0 means assessing **six** unreviewed minors, not the two
the note describes.

**What the freeze protects.** M8's capture (12 screenshots) and M10's appearance
verification both describe the build at snora 0.42.0. MK-056 requires the exact
build identity be recorded for acceptance sessions. Moving the design system now
would mean the evidence we already hold and the evidence the sessions produce
describe different builds, and a finding in a session could not be attributed
cleanly to the application or to the upgrade. **This is the same reasoning the
breakpoint resolution above already applies** — "M6 is about to validate
behaviour … sequence M6 first, then decide" — applied to the design system
itself rather than to one feature of it.

**What lifts the freeze**, without needing a further decision:

1. M6's sessions complete — then upgrading is free of evidence risk;
2. an advisory against snora's **own** code, or against a crate snora alone
   pulls — a vulnerability outranks evidence continuity;
3. a defect found in M6 whose fix needs something a later snora provides.

Anything else waits. This is reversible on the project owner's word; the
default, and the safer one, is to do nothing.

#### What the freeze is now holding back — updated 2026-10-21

snora has reached **0.53.0**. Releases since our pin have changed things that
bear directly on evidence this programme has already accepted, so the lift is no
longer only a cost question:

- **0.53.0 makes dark-theme modal dims visible as a light veil, and darkens the
  light-theme dims.** That is the exact surface of **M8's case A6** — the defect
  M8 existed for, where the `high_contrast_dark` dim composited to pure black and
  was invisible. Our A6 evidence is a measured comparison at 0.42.0; a veil-based
  dim is a different mechanism, not a tuning of `DIM_ALPHA`. **Pass A must be
  re-captured on the upgrade, not reasoned about.**
- Ancestor breadcrumbs gain an underline and a pixel of row height, and toast
  text changes on six non-stock themes. Neither reaches us — we render no
  breadcrumb and populate no toast stack — but both are prefab appearance changes
  arriving in a minor, which is the pattern the withdrawn guarantee concealed.

**Added to the lifting conditions:** whichever condition triggers the upgrade,
the first task of it re-runs M8's Pass A and the D-13 contrast assertions. The
assertions will run automatically; Pass A will not, and it needs owner pointer
clicks until M12 lands.

#### The note's one action does not apply to us — verified, not assumed

§1 asks every consumer to check `quick-xml` for `RUSTSEC-2026-0194/0195`.
**Checked: `Cargo.lock` carries `quick-xml 0.41.0`**, which is the fixed version.
Nothing to do. Note also that this reaches consumers through `iced` → `winit` →
`wayland-scanner`, so it was never snora-version-dependent in the first place.

§3 (the non-colour cue for toast and notice variants, now ruled out) concerns
snora's **prefab** widgets. We compile `default-features = false, features =
["design"]` and call none of them, as snora's own per-team note says. **It does
not follow that we have no non-colour-cue obligation** — MK-056 requires
non-colour status communication of *our* surfaces, which we build ourselves. That
check belongs to M6 and is unaffected by this RFC.

#### Three discrepancies with their §2 — sent 2026-09-12, all three accepted

Their §2 predicts three advisory hits. **We ran `cargo audit`: zero
vulnerabilities, six warnings.** Initially recorded here rather than sent. Their
same-day correction then closed with an explicit standing ask — *"if your own
scan turns up something our list still misses, that is the one thing worth
telling us"* — which made the relay worth its cost, so the observations went out
as `.git-exclude/upstream/snora/send/2026-09-12-apimokka-one-miss-and-two-confirmations.md`.

**All three were accepted**, in their follow-up of 2026-09-16
(`.git-exclude/upstream/snora/receive/260912-0.49.0/snora-advisory-followup-2026-09-16.md`):

1. **`rustybuzz` is absent from our graph entirely.** Their third predicted hit
   does not exist for us.
2. **`paste` does hit our scan on Linux**, which their table says is *"absent
   from a Linux graph entirely"*. Both are true of different things and the
   sentence conflates them: `cargo tree -i paste` on the host target prints
   *nothing to print* — it arrives only via `metal` → `wgpu-hal`, Apple-only —
   but `cargo audit` scans `Cargo.lock`, which is target-agnostic. A consumer
   following their sentence would expect a clean Linux scan and be surprised.
3. **Four `unsound` advisories they do not mention at all**: `anyhow`
   (RUSTSEC-2026-0190), `event-listener` (0221), `lru` (0253), `memmap2` (0186).
   All from iced's graph, none a vulnerability, none failing our gate.

**The lesson is ours, not theirs:** a vendor's prediction of what our scanner
will say is not a substitute for running it. Had we adopted their list as our
expectation we would have been surprised by six hits where three were promised —
the stale-premise risk now recorded in `ROADMAP.md`, in its mildest form.

**Outcome, 2026-09-16.** Their follow-up corrects all three and credits the
source:

- the `paste` wording is withdrawn — *"absent from a Linux build graph, but
  `cargo audit` reads the target-agnostic lockfile and will report it on Linux
  anyway"*;
- `anyhow` is adopted into their account with our framing verbatim, *"weight it
  as a lockfile entry, not a runtime exposure"*, and they confirm it is in
  their lockfile too and compiles for no platform any consumer ships;
- **the item they had not considered is the one that mattered most.** Their
  correction said `memmap2` and `event-listener` were *"fixed in 0.49.0"*; that
  is true of snora's lockfile and does not transfer to a consumer's, since both
  crates arrive through `iced`. Four other teams could have read it as "upgrade
  snora and the fixes arrive" and still be carrying both. Their follow-up now
  says so, with the direct `cargo update` command.

They add the consequence that matters here: **clearing those two does not
require upgrading snora** — *"which matters if you are deliberately holding a
version"*. The 0.42.0 freeze above is unaffected and now externally
acknowledged as compatible with taking the fixes.

**Nothing is outstanding on either side.** Their ask is satisfied, our two
fixable advisories are cleared (2026-09-12), `anyhow` and `lru` are recorded
with their reachability in `docs/src/development-and-gates.md`'s current
inventory, and their follow-up closes *"no reply needed"*. **No further letter
is owed**, and none should be written for courtesy.

#### snora corrected themselves the same day — and two of our four were fixable

Hours after the note above, snora sent a correction
(`.git-exclude/upstream/snora/receive/260912-0.49.0/snora-advisory-gate-correction-2026-09-12.md`,
released as 0.49.0). Their `cargo-deny` `unsound` key was unset, and **that key
is a scope — `all`/`workspace`/`transitive`/`none` — whose default excludes
transitive dependencies.** Every package in their graph is transitive, so
`advisories ok` had never meant "no unsoundness". The three advisories their
gate hid are three of the four we had already listed above, found by running our
own scan rather than adopting their prediction.

**Their configuration lesson does not apply to us: we run `cargo audit`, not
`cargo-deny`**, and `cargo audit` has no equivalent default. The lesson that does
apply is the one we had already acted on — check the scanner's output yourself
rather than a vendor's account of it.

**Two of our four were one command away, and are now gone.** Applied
`cargo update -p memmap2 -p event-listener`: `memmap2` 0.9.10 → 0.9.11
(RUSTSEC-2026-0186) and `event-listener` 5.4.1 → 5.4.2 (RUSTSEC-2026-0221).
Verified as exactly two packages moving and nothing else — 314 tests pass, the
gate is green, and `cargo audit` now reports **four warnings instead of six**.
This is a lockfile change, **not a snora upgrade**, so the freeze above is
untouched; both crates reach us through `iced`, so snora's own 0.49.0 fix would
never have reached our lockfile anyway.

**`lru` is confirmed unfixable here, exactly as they say.** `cargo update -p lru`
moves zero packages: `cryoglyph` holds it below the patched 0.18.2 and has no
release that lifts it. It reaches us at run time through
`cryoglyph → iced_wgpu → iced_renderer → iced`. Reaching the use-after-free needs
a stored key whose `Drop` panics with unwinding enabled, which is not a path this
application creates — but it is memory corruption on a runtime path, a different
class from the unmaintained-crate advisories, and it is now recorded in
`ROADMAP.md`'s risk table rather than sitting unexamined in scanner output.

**We still hold one their corrected list misses**, which is the single thing
their letter asks to hear about: **`anyhow` 1.0.102, RUSTSEC-2026-0190**
(unsound, `Error::downcast_mut()`). Weight it honestly — it is reached in our
lockfile only by the `wit-bindgen`/`wasm-metadata` component-model stack, so
`cargo tree -i anyhow` prints *nothing to print* on every edge and target we
build. It is compiled for none of our three platforms. It is a lockfile entry, in
the same category as `paste`, not a runtime exposure.

## Sequencing

**M8 runs before M6's L2 live run and before L3 sessions.** Both are unrun,
which is what makes this cheap. Task 008's live run waits for M8, and should be
revisited in light of §7 before it happens.

M8 does not block participant recruitment.

## Acceptance evidence

All visual evidence is captured **at 0.29.0**, after Phase 5, per the sequencing
settled in §7.

Required:

- After Phase 2: stock controls following the palette, demonstrated by switching
  to `high_contrast_dark`.
- After Phase 3: a dialog distinguishable in all four presets, and specifically
  the `high_contrast_dark` modal dim now visible.
- `bash scripts/check-release-gates.sh` green.
- CI green on all three platforms — this changes a rendering dependency.
- Resolved `snora` family versions and checksums from `Cargo.lock`.
- The post-adoption report owed to snora under decision 6.

Optional, and **deliberately reduced to one comparison**, because each costs a
separate build and a second pass by a human whose time is this milestone's
binding constraint:

- **Phase 5, 0.28.0 → 0.29.0.** The comparison snora asked for and that no
  downstream team has ever run; their guarantee here is test-backed, not
  pixel-verified. This is the one to do.
- ~~Phase 1 alone, 0.25.2 → 0.28.0~~ — **deferred, not abandoned.** Still a valid
  isolated test of the same guarantee across the span Phase 1 crossed, but its
  value has decayed: that span is shipped, reviewed, and CI-green on three
  platforms, and snora's own `render_semantics` covers it. **Reasoning corrected
  2026-10-21:** `render_semantics` covers *composition*, never appearance — this
  RFC says so itself two sections above, and snora's 2026-10-20 withdrawal makes
  it explicit. So appearance across the 0.25.2 → 0.28.0 span was never verified
  by anything, and that clause should not have been offered as cover. **The
  deferral still stands on its other ground**: M8's capture produced direct pixel
  evidence of the build we actually ship at 0.42.0, which is worth more than
  attributing a hypothetical regression to a span we have left. If it had broken
  appearance materially, Passes A and B would be reporting a problem. Recorded
  here so the omission is a decision rather than a gap.
- Confirmation that the unconditional identifiers changed nothing here — folded
  into the above; identifiers have no rendering effect, which is now established
  by semantic diff rather than inference.

## Alternatives considered

**Target 0.27.0 as originally drafted.** Rejected. 0.28.0 is current, the plan
is identical, and 0.27.0 lacks both capabilities that answer this programme's
own findings.

**Defer everything past R2.** Rejected. It leaves a known accessibility defect
in an advertised feature, and M6 would validate an appearance we intend to
replace.

**Phase 1 only.** Rejected. The modal-dim fix arrives specifically through
`snora::design::render`, which is Phase 3. Bumping without adopting would leave
the defect in place while implying currency.

**Adopt after M6, before R2.** Rejected. It invalidates L2's screenshots and
L3's findings, requiring a re-run of the work that is hardest to repeat.

**Fold §7's work into M8.** Rejected. Responsive behaviour is a behaviour
change gated on a separate governance question; L2 rework belongs to M6. Both
are unlocked by M8, neither is M8.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Unconditional identifiers affect something unforeseen | Verified inert here — no widget-tree walking exists; Phase 1's before/after would catch a surprise |
| We are the only downstream data point on the token mapping | The snora architect states this plainly; treat unexpected geometry as a finding to report |
| Phase 2 changes appearance broadly | Adopted as its own step with per-preset verification before Phase 3 |
| The no-change guarantee does not hold | Phase 1 verified separately and first, so a violation is attributable |
| A rendering dependency behaves differently per platform | CI covers all three |
| §7's unlocked work quietly expands M8 | Named as non-goals and deferred explicitly |

## Review questions

1. Phase 2 is recommended for adoption now — not as visual unification, but
   because `ThemeChoice::iced()` currently renders Light and Dark with a split
   palette (decision 2). Accept, or limit M8 to Phase 1 + Phase 3?
2. Is M8 the right home, or should this fold into M6's preparation?
3. Is the Phase 1 before/after screenshot comparison proportionate?
4. §7 records two unlocked workstreams. Should either be scheduled now — in
   particular, does MK-024's `Implemented` status need correcting regardless of
   whether the breakpoints get built?

### Resolutions

Recommended by the programme architect and accepted with the design on
2026-08-04:

1. **Adopt Phase 2.** Not as visual unification but as a defect fix — Light and
   Dark currently render stock controls from a different palette than everything
   around them.
2. **M8, not folded into M6.** MK-056's non-goals exclude redesign from M6; this
   is a dependency and appearance change rather than UX measurement; and it
   gates M6's live runs, which reads more clearly as a prerequisite step than as
   a sub-item of the thing it gates.
3. **Keep the Phase 1 comparison**, and not only as courtesy to snora. Without
   Phase 1 baselines, an intended Phase 2 change in Light/Dark and an
   unintended Phase 1 regression are **indistinguishable**. The screenshots are
   what make attribution possible, and L2 will capture them anyway.
4. Split:
   - **MK-024's status is corrected regardless.** An RFC marked
     `Implemented (v0.6.0)` whose feature exists nowhere is a governance defect
     of exactly the class R1's finding B3 covered, and it is independent of
     whether breakpoints are ever built.
   - **Breakpoints are not scheduled now.** Implementing them is a behaviour
     change, and M6 is about to validate behaviour. snora has also asked for our
     thresholds as the evidence deciding whether they ship breakpoint behaviour
     — and we can only choose thresholds honestly after sessions show what users
     actually do at small window sizes. Sequence M6 first, then decide.
   - **Task 008 is revisited after M8**, before its live run, per §7.

## Status

Design accepted by the project owner on 2026-08-04, including the four
resolutions above. **Implemented and accepted 2026-09-04 as milestone M8**;
moved to `done/` on 2026-09-16. Phases 1–3 shipped at snora 0.28.0, Phase 5 at
0.29.0, and the dependency was later carried to 0.42.0 (`93815e7`, `5d5388e`).
Acceptance evidence is the collaborative capture in
`.git-exclude/release-evidence/2026-08-12-m8-visual-capture/` — twelve
screenshots and a filled `RESULTS.md`. Phase 4 was out of scope by design and
stays so; §7's unlocked workstreams were never authorized.

### Carried to 0.73.0 — 2026-12-19, and it needed no design

The owner authorized the move off the 0.42 pin. **It is a version string.**
`snora = "0.73"` with no other edit:

- the canonical gate passes (`cargo audit`, `cargo deny check licenses sources`,
  clippy `-D warnings`, the oracles, the rig self-test), **exit 0**; the audit
  delta against the pre-bump run is one line — 453 crates became 454, which is
  `snora-interaction 0.73.0`, and nothing else entered the lockfile;
- `sound` and `system` stay off — **but not, as this line first said, so that
  "MK-054's three unmaintained advisories stay out of the tree"; corrected
  2026-12-23**, those three (`zvariant`, `zbus_names`, `zvariant_derive`) are in
  the tree and arrive through **iced's** default `linux-theme-detection`, not
  through snora. What the two features being off actually buys is a smaller
  subtree, which is worth having on its own;
- **every captured pixel is unchanged.** One L2 run of
  `scripts/ux/run-configuration.sh --theme light` on each side of the bump — the
  worst case, because `light` is a preset that carries a non-zero shadow alpha
  (`0.12`) where the two high-contrast presets carry `0.0` — and all six frames
  are **byte-identical by MD5**: launch, routes, settings, drawer, editor and
  the Test Rule dialog. The source says why: `design::render` zeroes a dialog's
  shadow on purpose, *"border-defined, not shadow-defined"* (their RFC-039).
  Identical MD5s across two independent runs also show the rig is
  deterministic, which is worth knowing on its own.

**What this does not adopt:** `targets`, `TextScale`, `elevation`, the four new
presets, or the `control` and `list` widgets. Taking any of those is a design
question with real consequences for MK-059 and D-56, and that is what the
reserved **MK-062** is for. A version bump is not.

Survey: `rfcs/handoffs/MK-058-snora-0-28-adoption/060-the-0-73-survey.md`.

Acceptance of this design is recorded separately from authorization to
implement. The project owner authorized implementation on 2026-08-04, assigned
to the dev team. Authorization covers the scope defined here and nothing beyond
it; §7's unlocked workstreams remain out of scope and the non-goals stand.
