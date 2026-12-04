# Handoffs — MK-056, UX and accessibility acceptance protocol

Companion execution documents for
[MK-056](../../accepted/MK-056-ux-acceptance-protocol.md). Lifecycle state is
inherited from that RFC.

Two of these are **project-owner facing** rather than dev-team facing: M6's L3
sessions are facilitated by the owner, so the execution guidance is addressed to
them. They are tracked because a production team inheriting this repository needs
the protocol as it was actually run, not only as it was designed. The third
(task 037) is dev-team work — the L2 half of the same protocol, which became
reachable only when D-12 closed.

| Handoff | Covers |
|---|---|
| [`002-m6-participant-recruitment.md`](./002-m6-participant-recruitment.md) | Personas, screening questions, what to say and not say, the one-shot first-boot rule, logistics |
| [`003-m6-session-pack.md`](./003-m6-session-pack.md) | The six scenarios as goals, coverage matrix, facilitator rules, the readability probe, severity, per-session log template. **§0 was withdrawn 2026-09-17 and restored 2026-11-04** when D-12 closed. |
| [`037-m6-l2-mandatory-combinations.md`](./037-m6-l2-mandatory-combinations.md) | **Dev team.** Decision 7's four mandatory combinations as L2 runs, and `scripts/ux/` brought onto the capture recipe that works. **Ran 2026-11-07** (`1634aed`): harness and three combinations accepted — **no clipping at 880×700, Japanese included** — but **combination 2 failed into D-29** and **combination 4 has not yet rendered the rule editor**, the density its own wording names. **Stays open** for those two re-runs; the first waits on task 038.  **Round 2 ran 2026-11-08** (`43d3cad`): §9.2 and §9.3 **accepted** — the editor and Test Rule captured at 880×700, and a frame manifest (MD5 + measured ground per frame) that fails a run on a duplicate or a contradicted theme, verified against task 039's own bad frames. The 880×700 editor opened **D-31 (S1)** and **D-32 (S2)** → task 040. **Open: §9.1 only**, combination 2's wgpu re-run, blocked on a host reboot.  **§9.1 ran 2026-11-08** (`7439269`) on **wgpu** and was accepted: combination 2 records a pass — the ring proved against round 1's own frames (+844 primary pixels on the same screen after one Tab), cursored/selected/unselected in one frame in both HC presets, and the 880×700 condition evidence captured through the application's own scroll. **Task complete; all four mandatory combinations have a recorded L2 pass.** Its last finding is **D-36 (S2)** → task 042. |
| [`043-headless-ui-level.md`](./043-headless-ui-level.md) | **Dev team.** The level the owner's 2026-11-11 rules name and this programme lacked: `iced_test`'s headless simulator for layout and interaction across size × theme × locale. **Complete 2026-11-18** — the spike held, the matrix is live: **320 cells on every `cargo test` in 3.1 s**, red on the history that produced D-31…D-34 (and a fourth instance nobody had listed, the Delay unit `"ms"`), green on **all six CI legs** including macOS and Windows, whose CJK metrics the thresholds absorbed. The rig's five gaps closed with `rig-selftest.sh` inside the gate. |
| [`044-l2c-unprimed-walkthrough.md`](./044-l2c-unprimed-walkthrough.md) | **Dev team, facilitating.** L2c, the layer MK-056 gained on 2026-12-03: a **fresh model session with no repository access** drives the six primary scenarios from frames alone, because no participants are available and everyone who has driven this application built it. **It is not L3** — the readability probe is omitted, interpretive findings are capped at S2, and the participant criterion stays unmet. **Authorized 2026-12-03**, **amended 2026-12-04**: the owner declined the relay, so the subject is now a session the harness cannot let read this tree — `--restricted` plus a four-tool allow-list, measured — which the dev team starts and drives itself over `SendMessage`. The 2026-12-03 prohibition on a locally spawned agent stands: it was about reach, not authorship. The owner's only step is one interactive trust prompt, once, for the `/tmp/apimokka-l2c` handover directory — **nothing is created outside this worktree and `/tmp`** (owner's constraint, 2026-12-04). Every scenario opens with the subject's verbatim refusal to read a file here (§1d) or it is not evidence. |
| [`044-l2c-subject-messages.md`](./044-l2c-subject-messages.md) | **Dev team.** Task 044's companion: the exact messages and goals the subject receives, written before the first subject existed, with each change from the session pack's wording named. |

All three carry dated correction blocks where earlier guidance was withdrawn;
read those first.
