# Handoffs — MK-054, quality and security gates

Companion execution documents for
[MK-054](../../done/MK-054-quality-and-security-gates.md). Their lifecycle
state is **inherited from that RFC** and is not managed here.

MK-054 owns the canonical gate — what it runs, what it proves, and what it
costs to run. This directory exists because the cost became a constraint:
the project owner reported on 2026-12-03 that local runs were holding the
machine at ~100% load and near its thermal ceiling.

| Task | Handoff | Covers |
|---:|---|---|
| 045 | [`045-move-the-heavy-checks-to-ci.md`](./045-move-the-heavy-checks-to-ci.md) | Run the exhaustive gate on CI so the local one can stay small: install `cargo-audit` and `cargo-deny` on a runner, run `check-release-gates.sh` there, and bring the capture rig inside the same budget. **Complete** — `401ab69`, accepted 2026-12-03: `gate.yml` runs the script itself with prebuilt, pinned tools; the rig gained the build step the handoff had assumed it already had, capped; and the rig self-test — which had partly passed **vacuously** on any host without `niri`/`wtype` — now stubs them always and fails if one is invoked. |
