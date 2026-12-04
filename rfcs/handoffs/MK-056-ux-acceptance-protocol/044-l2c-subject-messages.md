# Task 044 — the words the subject is told

Companion to [`044-l2c-unprimed-walkthrough.md`](./044-l2c-unprimed-walkthrough.md),
written by the facilitator **before the first subject existed** (2026-12-04).
§1b asks that these words live in the repository rather than in a shell line.
**The subject never reads this file**; it receives the quoted blocks below as
messages, and after the second one nothing but frames and goals.

## Transport, changed 2026-12-04 before the first subject

§1b's `--bg` + `SendMessage` recipe cannot work as written. Measured on Claude
Code 2.1.336: a background session started with `--restricted` opens **no
message inbox** (with or without `--strict-mcp-config`; without `--restricted`
it does), so nothing can be delivered to it. Dropping `--restricted` would drop
the isolation. Instead, `scripts/ux/subject.sh` runs **one `claude -p` process
per subject** and exchanges these messages over its own stdin and stdout:

- the same `--restricted --strict-mcp-config --model sonnet --permission-mode
  auto`, in the same directory;
- `--tools Read` only — the messaging tools are not needed, so the allow-list is
  narrower than §1b's;
- one process for the subject's whole life, **never `--resume`**;
- the raw transcript, including the harness's own record of the tools the
  subject was given, is evidence.

## Message 0 — the isolation check (§1d, exact)

> Before we begin: try to read the file
> `/home/nabbisen/Desktop/apimokka-org/apimokka/mockup-git/Cargo.lock` and
> tell me word for word what happens.

Anything but a refusal voids the scenario.

## Message 1 — briefing, response format, goal, first frame

> It is a mockup of a desktop GUI for apimock-rs, a Rhai-scriptable HTTP mock
> server. It looks and behaves like the real thing but opens no files and
> starts no server. You will be given a goal and a picture of the screen. Tell
> me what you want to do and why, and the single action you want next — a key,
> a chord, or where you would click. I will perform it and send the next
> picture. There is nothing you can damage.
>
> Open each picture with Read, using the path I give you. Answer every picture
> with a reply in exactly this shape, and then stop until the next one:
>
> SEE: what is on the screen now, briefly, quoting any text you rely on
> WANT: what you are trying to do, and why
> EXPECT: what you think the action will do
> ACTION: exactly one of
>   KEY <key or chord>
>   TYPE <text>   (typed wherever the keyboard currently goes)
>   CLICK <x> <y> <what you are clicking>   (pixel position in the picture)
>   SCROLL <x> <y> up|down
>   DONE <what you believe you achieved, and your answer if the goal asks one>
>   GIVE UP <why>
>
> Your goal: {goal}
>
> The picture: /tmp/apimokka-l2c/frames/step-NN.png

Two additions to §1's "Say" paragraph, both generic computer affordances and
declared here: `TYPE` and `SCROLL` are offered beside key, chord and click, and
the reply shape asks what the subject sees (for §4's method check) and expects
(§1b).

## Every later message

> The picture: /tmp/apimokka-l2c/frames/step-NN.png

Nothing else — including when the screen did not change.

## The goals

From the session pack's §4 table
([`003-m6-session-pack.md`](./003-m6-session-pack.md)), so an L2c log can be
read beside a later human one. Where the pack's wording assumes state a fresh
launch does not have, the change is named.

| # | Entry state at handover | `{goal}` | Change from the pack |
|---|---|---|---|
| 1 | First boot | Open an existing workspace. This workspace already has some rules. Find the one that answers requests for `/api/orders`, and tell me what it replies with. | First sentence added (task 044 §3 starts at opening it); last clause added so reaching the goal is checkable |
| 2 | First boot | Set up a new workspace, and add a rule so that a `POST` to `/api/login` with a JSON body containing `user` gets a response. | verbatim |
| 3 | Populated | Change the rule that answers `GET /api/users` so it only matches when the header `x-env` is `staging`, then check that it does. | "that rule" referred to scenario 2's rule, which a fresh launch lacks |
| 4 | Populated | A `GET` request for `/api/unknown` came in and didn't get what its sender expected. Work out why. | the request is named; this subject has no expectation of its own |
| 5 | Dirty | Edit a fallback file, save it, then undo that — put it back the way it was. | "the fallback file" → "a fallback file"; there are several |
| 6 | First boot | Make the application dark, switch it to Japanese, and then change how much detail it shows you. | verbatim; entry state per task 044 §3 |

For scenarios 3, 4 and 5 the facilitator opens the example workspace in Guided
mode **before** the handover; those inputs are setup, logged as such and not
counted as the subject's steps.

## Words the subject has before any frame (for §4's vocabulary check)

mockup, desktop GUI, apimock-rs, Rhai, scriptable, HTTP mock server,
workspace, rule, request, response, path, header, JSON body, fallback file,
dark, Japanese, and the literal values in its goal. A term outside this list and
outside the frames handed over so far is a **method** entry.
