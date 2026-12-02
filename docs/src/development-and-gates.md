# Development and gates

This page records dated stabilization evidence. It is not a continuously
updated badge and does not imply release readiness.

## M1 repository-truth baseline — 2026-07-15

The baseline was captured without changing Rust source, Cargo manifests, or
`Cargo.lock`. Current stable was Rust 1.97.0 / Cargo 1.97.0. The MSRV
toolchain was Rust 1.91.1 / Cargo 1.91.1.

| Command | Tool | Exit | Observed result | Follow-up |
|---|---|---:|---|---|
| `rustc --version` | stable | 0 | `rustc 1.97.0 (2d8144b78 2026-07-07)` | Re-run at later implementation gates |
| `cargo --version` | stable | 0 | `cargo 1.97.0 (c980f4866 2026-06-30)` | Re-run at later implementation gates |
| `cargo audit --version` | cargo-audit | 0 | `cargo-audit-audit 0.22.2` | Re-run at the programme audit cadence |
| `cargo fmt --check` | stable | 0 | Rust formatting is clean | M4/R1 final gate |
| `cargo test --workspace --lib --bins --locked` | stable | 0 | 99 tests passed (92 app, 7 model); six existing compiler warnings were emitted | Warnings are M4 quality input |
| `cargo build --workspace --locked` | stable | 0 | Workspace build passed | M4/R1 final gate |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | stable | 101 | Failed on four existing model-crate findings: three `field_reassign_with_default` and one `derivable_impls` | M4 quality remediation |
| `cargo +1.91 test --workspace --lib --bins --locked` | Rust 1.91.1 | 0 | 99 tests passed; the same six existing compiler warnings were emitted | M4/R1 MSRV gate |
| `cargo +1.91 build --workspace --locked` | Rust 1.91.1 | 101 | First attempt could not create a temporary directory because sandbox `/tmp` was read-only | Environment artifact; controlled rerun below |
| `TMPDIR=$PWD/target/tmp cargo +1.91 build --workspace --locked` | Rust 1.91.1 | 0 | Workspace build passed with repository-local temporary storage | M4/R1 MSRV gate |
| `cargo audit` | cargo-audit 0.22.2 | 1 | Two high-severity `quick-xml 0.39.4` vulnerabilities (RUSTSEC-2026-0194 and RUSTSEC-2026-0195); seven allowed warnings: five unmaintained and two unsound transitive crates | M4 security remediation |
| `scripts/check-rfcs-self-test.sh` | Bash | 0 | 25 adversarial checks passed after implementation-review hardening | Required at every RFC-governance change |
| `scripts/check-rfcs.sh` | Bash | 0 | `RFC integrity: 0 error(s)` | Required at every RFC-governance change |
| `git diff --check` | Git | 0 | No tracked-file whitespace diagnostics | Required before implementation review |
| `git diff --no-index --check /dev/null -- <new-file>` | Git | 1 for each | Clean no-index differences with zero diagnostics for the development/gates page and both checker scripts | Required before implementation review |

The audit fetched 1,160 advisories from the public RustSec database. The
database checkout was at revision
`9f3e138091487e69144f536d36976e427a7a3307`, whose commit timestamp was
`2026-07-13T19:31:41+02:00`.

The clippy and audit failures are programme baseline findings, not M1 checker
failures and not release passes. M4 owns remediation; R1 decides release
eligibility from frozen evidence.

## RFC checker runtime contract

`scripts/check-rfcs.sh` requires Bash 4 or newer and checks for the external
utilities `awk`, `basename`, `dirname`, `find`, and `sort`. Its
self-test additionally checks for `cat`, `cp`, `dirname`, `mkdir`,
`mktemp`, `rm`, `sed`, and `touch`. Other operations used by the scripts
are Bash builtins.

The checker returns 0 for a coherent repository, 1 for deterministic
repository findings, and 2 for invalid invocation, missing utilities,
unreadable required paths, or internal operational failures.

## M1 lifecycle-closure candidate — 2026-07-15

After independent acceptance of the Proposed implementation candidate, the
project owner authorized the lifecycle-closure patch. MK-051 moved to
`rfcs/done/` with `Implemented (Unreleased)`; its index entry moved to
Implemented, and the Proposed section became explicitly empty. M1 remains
`In review` with closure confirmation pending.

| Closure check | Exit | Observed result |
|---|---:|---|
| `scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |
| `git diff --no-index --check /dev/null -- rfcs/done/MK-051-repository-truth-and-rfc-integrity.md` | 1 | Clean moved-file difference with zero diagnostics |

The no-index check covers the move destination before the closure commit; exit
1 with no diagnostics is the expected clean result. There are no other new
expected tracked files in the closure patch. Rust, dependency, clippy, audit,
and MSRV gates were not rerun because the closure patch changes lifecycle
documentation only; their M1 baseline above remains the observed record.

## M2 match-test implementation candidate — 2026-07-16

RFC MK-052 permits the `apimock-routing` 5.x and `http` 1.4 compatibility lines
in the workspace manifest. For fail-closed Test Rule conformance, `Cargo.lock`
fixes the reviewed build to `apimock-routing` 5.10.0 and `http` 1.4.2. The
lockfile and downloaded crates agreed on these checksums:

| Crate | SHA-256 / Cargo checksum |
|---|---|
| `apimock-routing 5.10.0` | `72118fbc81807a3a3e511ec638b3fc798b5eee035c8d287158ae487763003cf1` |
| `http 1.4.2` | `6970f50e31d6fc17d3fa27329444bfa74e196cf62e95052a3f6fee181dba6425` |

| Command | Exit | Observed result |
|---|---:|---|
| `cargo fmt --check` | 0 | Rust formatting is clean |
| `bash scripts/check-matcher-oracle-self-test.sh` | 0 | 6 checks passed: valid contract plus version, source, checksum, routing-feature, and HTTP-feature drift rejection |
| `bash scripts/check-matcher-oracle.sh` | 0 | Lockfile versions/sources/checksums and resolved feature sets match the reviewed oracle contract |
| `TMPDIR=$PWD/target/tmp cargo test -p apimokka match_test --locked` | 0 | 30 focused conformance/diagnostic/screen tests passed |
| `TMPDIR=$PWD/target/tmp cargo test --workspace --lib --bins --locked` | 0 | 121 tests passed (114 app, 7 model); three existing `dropping_references` warnings |
| `TMPDIR=$PWD/target/tmp cargo build --workspace --locked` | 0 | Workspace build passed |
| `TMPDIR=$PWD/target/tmp cargo +1.91 test --workspace --lib --bins --locked` | 0 | 121 tests passed; the same three warnings |
| `TMPDIR=$PWD/target/tmp cargo +1.91 build --workspace --locked` | 0 | Workspace build passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 101 | Same four M1 model findings; no MK-052 code was reached before failure |
| `cargo clippy -p apimokka --all-targets --no-deps` | 0 | Existing app warnings only; none in MK-052 paths |
| `cargo audit` | 1 | Same two `quick-xml` vulnerabilities and seven allowed warnings as M1; no MK-052-added package appeared in an advisory |
| `scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| tracked plus new-file whitespace checks | expected | No whitespace diagnostics; each of eleven untracked files returned expected no-index status 1 |

The audit used cargo-audit 0.22.2 and loaded 1,160 RustSec advisories. Clippy and
audit remain truthful M4 inputs, not M2 passes. M2 is
`In review`; this candidate does not claim implementation acceptance or
milestone completion.

The oracle guard requires Bash 4 or newer, `awk`, `dirname`, `sort`, and Cargo.
It reads package identity from `Cargo.lock` and uses `cargo tree --locked -e
features` to require `apimock-routing` features `[default]` and `http` features
`[default, std]`. Exit 0 means the reviewed contract matches, exit 1 means
identity or feature drift, and exit 2 means the check could not run. Its
self-test additionally requires `chmod`, `cp`, `env`, `mkdir`, `mktemp`, `rm`,
and `sed`.

## M2 lifecycle-closure candidate — 2026-07-16

After independent acceptance of the implementation and compatible-manifest
oracle-guard amendment, MK-052 moved to `rfcs/done/` with `Implemented
(Unreleased)`. Its index entry moved to Implemented, and the Proposed section is
explicitly empty. M2 remains `In review` with closure confirmation pending.
Before restaging this move, the still-Proposed RFC's risk table was reconciled
to name the accepted compatible-range, committed-lockfile, and executable-
oracle-guard control instead of the superseded exact-manifest-pin policy. Its
historical implementation-authorization sentence was also recast in past tense.

| Closure check | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-matcher-oracle-self-test.sh` | 0 | 6 checks passed |
| `bash scripts/check-matcher-oracle.sh` | 0 | Reviewed package identities and resolved features verified |
| `bash scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `bash scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |
| `git diff --no-index --check /dev/null -- rfcs/done/MK-052-test-rule-matcher-conformance.md` | 1 | Clean moved-file difference with zero diagnostics |

The closure patch changes lifecycle and evidence documentation only. Rust,
dependency, lint, audit, stable, and MSRV implementation gates were not rerun;
the accepted M2 evidence above remains the observed implementation record. The
oracle guard and its self-test were rerun because the adopted dependency
contract is part of MK-052 closure.

## M3 integration-boundary implementation candidate — 2026-07-22

RFC MK-053 replaces direct configuration mutation with the local
`WorkspacePort` mapping boundary, stable condition identity, atomic semantic
history, complete snapshot adoption/correlation, runtime request correlation,
and typed Global Save reporting. The adapter remains in memory; production
filesystem, subprocess, file-watching, merge, and trace-transport work is not
included.

The final documentation pass removes direct engine-mirroring claims from the
model and architecture descriptions, distinguishes canonical port state from
lossy render/prototype types, records the complete `ReferenceGap` inventory,
and refreshes the source-size baseline for later M5 planning.

| Command | Exit | Observed result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | Rust formatting is clean |
| `cargo doc -q --workspace --no-deps --locked` | 0 | Model intra-doc links and workspace documentation build |
| `cargo test -q --workspace --locked` | 0 | app 187, model 55, model doctests 4 |
| `cargo +1.91 test -q --workspace --lib --bins --locked` | 0 | app 187 and model 55 on Rust 1.91.1 |
| stable and Rust 1.91 workspace builds | 0 | Both workspace builds passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 101 | Same four M1/M2 model findings; no new M3 finding before the model crate stopped the gate |
| `cargo clippy -q -p apimokka --all-targets --all-features --locked` | 0 | Established warnings only; no M3-specific finding |
| `bash scripts/check-matcher-oracle-self-test.sh` | 0 | 6 checks passed |
| `bash scripts/check-matcher-oracle.sh` | 0 | apimock-routing 5.10.0 and http 1.4.2 contract verified |
| `bash scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `bash scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |
| `cargo audit` | 1 | Same two high-severity quick-xml vulnerabilities and seven allowed warnings; M4 remains owner |

The audit scanned 477 locked packages against 1,167 loaded RustSec advisories.
The two vulnerabilities remain RUSTSEC-2026-0194 and RUSTSEC-2026-0195 in
`quick-xml 0.39.4`; the seven allowed warnings remain five unmaintained and two
unsound transitive crates. This is current M4 input, not a passing security
gate or a claim of release readiness.

The full M3 range from accepted M2 base `a2213ae` contains 58 tracked paths.
The inventory includes the accepted app-test extraction, model port/mapping/
memory modules, app session and behavior-focused test modules, reducer and
presentation integration, RFC records, and this documentation correction.
Each implementation slice received independent review before the next slice;
the final review evaluates the integrated range and does not supersede those
accepted checkpoint records. The integrated verdict and separate lifecycle
closure were accepted on 2026-07-23.

## M3 lifecycle closure — 2026-07-23

After independent acceptance of the integrated implementation and project-owner
acceptance of the final documentation corrections, MK-053 moved to `rfcs/done/`
with `Implemented (Unreleased)`. Its index entry moved to Implemented, the
Proposed section became explicitly empty, and the Unreleased changelog records
the delivered boundary without claiming production integration. Independent
closure confirmation was accepted in
`.git-exclude/reviewed/2026-07-23-rfc-mk053-closure-confirmation-review.md`, and
the project owner committed the closure candidate before M3 was marked
`Complete`.

| Closure check | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-matcher-oracle-self-test.sh` | 0 | 6 checks passed |
| `bash scripts/check-matcher-oracle.sh` | 0 | Reviewed matcher package identities and features verified |
| `bash scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `bash scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |

The closure patch changes lifecycle, roadmap, changelog, and evidence
documentation only. Rust, dependency, lint, audit, stable, and MSRV gates were
not rerun; the independently accepted M3 implementation evidence above remains
the observed implementation record.

## M4 quality and security implementation candidate — 2026-07-23

RFC MK-054 removes the optional iced syntax highlighter while preserving the
fallback JSON editor as an editable plain-text surface, clears the complete
workspace warning backlog without lint suppression, updates the retained
Wayland build path to patched `quick-xml`, and adds one canonical local release
gate with a stubbed command-contract self-test.

### Toolchains and integrated gate

The complete `bash scripts/check-release-gates.sh` run was observed after the
implementation candidate was assembled. It used repository-local temporary
storage and exited 0 with `Release gates: all checks passed`.

| Command / probe | Observed result |
|---|---|
| `bash --version` | Bash 5.3.15 |
| `git --version` | Git 2.55.0 |
| `rustc --version`; `cargo --version` | Rust 1.97.1; Cargo 1.97.1 |
| `rustc +1.91 --version`; `cargo +1.91 --version` | Rust 1.91.1; Cargo 1.91.1 |
| `cargo fmt --version` | rustfmt 1.9.0-stable |
| `cargo clippy --version` | Clippy 0.1.97 |
| `cargo audit --version` | cargo-audit 0.22.2 |
| `cargo fmt --all -- --check` | Pass |
| `cargo test --workspace --lib --bins --locked` | Pass: app 188, model 55; app/i18n library targets contain no unit tests |
| `cargo test --workspace --doc --locked` | Pass: four model compile-fail doctests; app/i18n have none |
| `cargo build --workspace --locked` | Pass |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Pass with no warnings |
| `cargo +1.91 test --workspace --lib --bins --locked` | Pass: app 188, model 55 |
| `cargo +1.91 build --workspace --locked` | Pass |
| `cargo audit` | Pass: zero vulnerabilities; five allowed warnings inventoried below |
| matcher oracle self-test / checker | Pass: 6 checks; apimock-routing 5.10.0 and http 1.4.2 verified |
| RFC checker self-test / checker | Pass: 25 checks; 0 errors |
| `git diff --check` | Pass: no tracked whitespace diagnostics |

The first sandboxed integrated attempt reached `cargo audit` after the preceding
stable and MSRV gates passed, then exited 1 because the sandbox made the
advisory-database lock path read-only. The complete command was rerun outside
that restriction and passed from its first probe through its final whitespace
gate. The passing rerun, not the environmental failure, is the candidate gate
evidence.

The separately invoked
`bash scripts/check-release-gates-self-test.sh` passed 11 cases. Its independent
NUL-delimited argv log verifies the complete successful command order and exact
arguments. It also covers first-format, middle-Clippy, and final-Git failure
propagation; missing Rust 1.91, rustfmt, Clippy, cargo-audit, and Git; temporary-
directory failure; unsupported arguments; and invocation outside the repository
root. No real Rust suite runs inside those stub cases.

Focused command
`cargo test -p apimokka fallback_plain_text_editor_builds_and_preserves_draft_edits
--locked` passed one test. It builds the fallback editor with plain-text JSON,
preserves the edited draft, and keeps the draft dirty for the normal save flow.

### Dependency and audit evidence

`Cargo.lock` now contains these reviewed registry identities:

| Package | Version | Source | Checksum |
|---|---:|---|---|
| `quick-xml` | 0.41.0 | `registry+https://github.com/rust-lang/crates.io-index` | `e660451e55124f798a69a5af3f49ccfbefbd41910eefd25caf2393e1f3473ec1` |
| `wayland-scanner` | 0.31.11 | `registry+https://github.com/rust-lang/crates.io-index` | `338e30461b3a2b67d70eb30a6d89f8e0c93a833e07d2ae89085cd070c4a00ac0` |

Locked Cargo metadata reports the same two versions and crates.io sources.
Manifest/config inspection found no patch, Git dependency, alternate registry,
vendored source, or source replacement. The resolved feature graph contains one
`quick-xml` package, reached only through the `wayland-scanner` proc-macro path,
and retains iced X11 and Wayland features. `iced_highlighter`, `syntect`,
`plist`, `bincode`, and `yaml-rust` are absent from `Cargo.lock` and the active
graph.

The passing audit scanned 460 locked packages against 1,167 advisories. Its
database revision was `b54e9b51596ad6a02ca5355c1f2743cc5b5d502f`, timestamped
`2026-07-22T19:32:51+02:00`. No vulnerability or exception remains. The five
allowed warnings are recorded, but are not silently promoted beyond the M4
policy:

| Advisory | Package | Version | Category | Resolved workspace dependency path |
|---|---|---:|---|---|
| RUSTSEC-2024-0436 | `paste` | 1.0.15 | unmaintained | `paste → metal → wgpu-hal → wgpu → iced_wgpu → iced_renderer → iced → apimokka` (Apple Metal target path) |
| RUSTSEC-2026-0206 | `rustybuzz` | 0.20.1 | unmaintained | `rustybuzz → usvg → resvg → iced_tiny_skia → iced_renderer → iced → apimokka`; also `rustybuzz → usvg → resvg → iced_wgpu → iced_renderer → iced → apimokka` |
| RUSTSEC-2026-0192 | `ttf-parser` | 0.25.1 | unmaintained | Font/text: `ttf-parser → fontdb → cosmic-text → iced_graphics → iced_program → iced_winit → iced → apimokka`; window decoration: `ttf-parser → owned_ttf_parser → ab_glyph → sctk-adwaita → winit → iced_winit → iced → apimokka`; SVG: `ttf-parser → rustybuzz → usvg → resvg → iced_tiny_skia → iced_renderer → iced → apimokka` |
| RUSTSEC-2026-0190 | `anyhow` | 1.0.102 | unsound | No resolved workspace path: both host and `--target all` inverse trees are empty. It is lockfile-only unreachable residue referenced by the `wasm-metadata`, `wit-bindgen-core`, `wit-bindgen-rust`, `wit-bindgen-rust-macro`, `wit-component`, and `wit-parser` lock entries. |
| RUSTSEC-2026-0186 | `memmap2` | 0.9.10 | unsound | Font/text: `memmap2 → fontdb → cosmic-text → iced_graphics → iced_program → iced_winit → iced → apimokka`; Wayland decoration: `memmap2 → sctk-adwaita → winit → iced_winit → iced → apimokka`; clipboard: `memmap2 → smithay-client-toolkit → smithay-clipboard → clipboard_wayland → window_clipboard → iced_winit → iced → apimokka`; software rendering: `memmap2 → softbuffer → iced_tiny_skia → iced_renderer → iced → apimokka` |

Explicit no-index whitespace checks for both untracked release-gate scripts
returned the expected exit 1 with no whitespace diagnostics. The scripts are
executable. M4 is `In review`: this evidence does not claim independent
acceptance, milestone completion, R1 GO, release eligibility, or a release.

## M4 lifecycle-closure candidate — 2026-08-01

Independent rereview accepted the integrated MK-054 implementation in
`.git-exclude/reviewed/2026-08-01-rfc-mk054-quality-and-security-gates-implementation-rereview.md`,
and the project owner committed it as `160456c`. The project owner then
authorized this lifecycle-closure patch. MK-054 moved to `rfcs/done/` with
`Implemented (Unreleased)`, its index entry moved to Implemented, and the
Proposed section became explicitly empty. Its historical
implementation-authorization sentence was recast in past tense, matching the
MK-052 closure precedent. The Unreleased changelog entry now cites the RFC
number so the delivered gate work is traceable from the release record.

The architecture source-size baseline was refreshed in the same patch. The
2026-07-22 table predated the MK-054 warning and highlighter changes and had
drifted on five files: `app.rs` 4,363 to 4,343, `screens/routes.rs` 1,547 to
1,542, `model/mock.rs` 537 to 543, `theme.rs` 420 to 417, and `app/tests.rs`
381 to 398. These remain recorded facts for M5 planning, not exceptions to the
project guideline.

| Closure check | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `bash scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `bash scripts/check-matcher-oracle-self-test.sh` | 0 | 6 checks passed |
| `bash scripts/check-matcher-oracle.sh` | 0 | apimock-routing 5.10.0 and http 1.4.2 contract verified |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | 0 | Reproduced green on the closure tree |

The closure patch changes lifecycle, index, changelog, and evidence
documentation only. No Rust source, manifest, or lockfile changed, so the
stable, MSRV, audit, and full release-gate runs were not repeated; the
independently accepted 2026-07-23 M4 implementation evidence above remains the
observed implementation record. The Clippy line was reproduced because it is
inexpensive against the existing build fingerprints and confirms the closure
tree is the accepted tree.

The project owner reviewed and accepted this closure candidate on 2026-08-01,
and M4 moved to `Complete`.

The confirmation route differed from M1–M3 and is recorded rather than
smoothed over. Those closures each received a separate independent
closure-confirmation review. This candidate was prepared by the programme
architect, who is also the project's implementation reviewer, so an
independent confirmation would have required a reviewer outside that role. The
project owner — M4's named evidence approver in the ownership table —
performed the confirmation directly instead. The substance being confirmed had
already passed independent security/release review on 2026-08-01, and the
closure patch changed no Rust source, manifest, or lockfile.

This acceptance closes MK-054 and completes M4 only. It does not decide R1,
claim release eligibility, or authorize a release, a version bump, a tag, or a
push.

## M4 security-evidence addendum — 2026-08-01

`cargo audit` now reports **six** allowed warnings where the accepted M4
evidence above recorded five. The M4 record is not rewritten: it was accurate
when observed on 2026-07-23 and remains the frozen implementation evidence.
This addendum records what changed after it.

What changed is the advisory database, not the dependency graph. `Cargo.lock`
is untouched since the M4 candidate, the same 460 packages are scanned, and the
resolved versions are unchanged. The database moved from revision
`b54e9b51596ad6a02ca5355c1f2743cc5b5d502f` (1,167 advisories, timestamped
`2026-07-22T19:32:51+02:00`) to `685d32fd681b540aa64019820639613c5a4fd922`
(1,177 advisories, timestamped `2026-07-31T18:37:42+02:00`).

The additional warning, recorded to the same advisory ID, package, version,
category, and dependency-path contract as the M4 inventory:

| Advisory | Package | Version | Category | Resolved workspace dependency path |
|---|---|---:|---|---|
| RUSTSEC-2026-0221 | `event-listener` | 5.4.1 | unsound | `event-listener → async-broadcast → zbus → mundy → iced_winit → iced → apimokka` (desktop appearance detection; also reached via `async-lock`, `async-process`, and `event-listener-strategy` branches of the same `zbus` subtree) |

The advisory is titled "`event-listener` allows `!Send` tags to cross thread
boundaries via `StackSlot`" and carries advisory date 2026-07-13, which is
earlier than the M4 database revision. Since the M4 run did not report it, the
inference — not an independently verified fact — is that it entered the
database after that revision was taken. It is reachable on `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`, and
`aarch64-apple-darwin`, so it is not platform-conditional.

| Command | Exit | Observed result |
|---|---:|---|
| `cargo audit` | 0 | Zero vulnerabilities; six allowed warnings; 1,177 advisories loaded; 460 packages scanned |

This does not reopen M4. RFC MK-054's security policy blocks completion on a
remaining or newly disclosed **vulnerability**; unmaintained and unsound
warnings are inventoried rather than promoted to blocking. No vulnerability
exists, no exception was added, and the blocking `cargo audit` gate passes.

R1 should expect six allowed warnings when it re-runs the canonical gate, and
should treat this addendum rather than the 2026-07-23 count as the current
inventory. Warning counts are expected to drift with the advisory database
between milestones; that drift is not by itself a gate regression.

## M7 engine-contract conformance implementation — 2026-08-02

RFC MK-055 adopted `apimock-config` 5.10.0 as a test-only dev-dependency of
`crates/model` and executed the MK-053 `WorkspacePort` mapping against it, in
place of the never-published 5.10.1 prose reference. Delivery came in two
independently reviewed stages: a harness checkpoint (implementation sequence
steps 1–3) and the full suite (steps 4–7). Committed as `fec0fbf`.

This section was added at closure. RFC MK-055's documentation decision named
`architecture.md`, `crates/model/README.md`, and `match-test-conformance.md`
but omitted this page, unlike every prior milestone — an RFC-authoring gap, not
a delivery gap.

| Command / probe | Observed result |
|---|---|
| `bash scripts/check-release-gates.sh` | Pass: `Release gates: all checks passed` |
| `cargo doc --workspace --no-deps --locked` | Pass — new gate step added by MK-055 |
| `cargo test --workspace --locked` | Pass: app 202, model 56, engine_conformance 26, model doctests 4 |
| Conformance suite composition | 13 Tier 1 mapping-totality, 12 Tier 2 scenario, 1 harness proof |
| `cargo +1.91 test`/`build --workspace --locked` | Pass on MSRV |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Pass, no warnings |
| `cargo audit` | Pass: zero vulnerabilities; six allowed warnings, unchanged set per the addendum above |
| `bash scripts/check-engine-oracle-self-test.sh` | Pass: 5 checks |
| `bash scripts/check-engine-oracle.sh` | Pass: `apimock-config 5.10.0 contract verified` |
| `bash scripts/check-release-gates-self-test.sh` | Pass: 11 checks against the extended gate |
| `cargo tree --locked --workspace -e normal,build` | No `apimock-config` edge from any workspace member |

Reviewed dependency identities:

| Package | Version | Source | Checksum |
|---|---:|---|---|
| `apimock-config` | 5.10.0 | `registry+https://github.com/rust-lang/crates.io-index` | `87b84070260c09db1ce2f18ef360cdaf32ff32fbdc860014bb31b6cfe9646a16` |
| `apimock-routing` | 5.10.0 | `registry+https://github.com/rust-lang/crates.io-index` | unchanged from the MK-052 contract |

`apimock-config` 5.10.0 declares `apimock-routing >= 5.6.0` and deduplicated
against the existing 5.10.0 pin rather than resolving a second copy. Both
oracle guards now run in the canonical gate, so neither identity can drift
without failing it.

### Outcome

Nine divergences from the prose reference were classified with evidence and are
recorded in `docs/src/architecture.md`. One was a genuine defect and was
corrected: response delay is now range-checked against the engine's `u32`,
with a regression test. **No MK-053 decision was contradicted**, so the RFC's
design-conflict path was never taken and no amendment was required.

Two findings are carried to R1 as production-adapter requirements rather than
mockup defects: the engine performs no path containment or traversal
protection, and this UI's strategy/log-format vocabulary is rejected verbatim
by the engine. Both are recorded in `architecture.md`'s production-adapter
inheritance list.

## M7 lifecycle-closure candidate — 2026-08-02

MK-055 moved to `rfcs/done/` with `Implemented (Unreleased)`, its index entry
moved to Implemented, the Proposed section became explicitly empty, and the
Unreleased changelog records the verification without claiming production
integration.

| Closure check | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-rfcs-self-test.sh` | 0 | 25 checks passed |
| `bash scripts/check-rfcs.sh` | 0 | `RFC integrity: 0 error(s)` |
| `bash scripts/check-matcher-oracle.sh` | 0 | apimock-routing 5.10.0 and http 1.4.2 verified |
| `bash scripts/check-engine-oracle.sh` | 0 | apimock-config 5.10.0 verified |
| `git diff --check` | 0 | No tracked-file whitespace diagnostics |

The closure patch changes lifecycle, index, changelog, roadmap, and evidence
documentation only. No Rust source, manifest, or lockfile changed, so the
stable, MSRV, audit, and full-gate runs were not repeated; the independently
accepted implementation evidence above remains the observed record.

M7 remains `In review` with closure confirmation pending. Marking it `Complete`
requires closure confirmation and recorded project-owner acceptance.

## R1-1 gate correction — 2026-08-02

R1's blocking architecture re-review
(`.git-exclude/reviewed/2026-08-02-r1-blocking-architecture-re-review.md`)
found that `scripts/check-release-gates.sh` ran `cargo test --workspace --lib
--bins --locked` plus a separate `cargo test --workspace --doc --locked`,
neither of which selects targets under `tests/`. The MK-055
`engine_conformance` suite — the entire evidentiary basis for architecture
finding B2's closure — therefore never ran inside the gate; it passed, but a
change that broke it would have left every gate green. This was not an
MK-055 defect: MK-054 defined the `--lib --bins` contract when no workspace
crate had a `tests/` directory, and MK-055 created the first one. Flagged as
R1-1, a condition of R1's CONDITIONAL GO that had to close before M5
implementation could begin.

Both lines are replaced with one command:

```sh
cargo test --workspace --locked
```

Verified to cover all four target classes in one invocation: lib unittests,
bin unittests, `tests/engine_conformance.rs`, and the doctests for all three
crates. The gate now contains exactly one stable-toolchain `cargo test`
command instead of two.

| Command | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-release-gates.sh` | 0 | `Release gates: all checks passed`; log now contains `Running tests/engine_conformance.rs` and `test result: ok. 26 passed` |
| `bash scripts/check-release-gates-self-test.sh` | 0 | 11 checks passed against the modified gate |

`scripts/check-release-gates-self-test.sh`'s `write_expected()` was updated
to the same ordered contract; no new failure-injection case was added, per
MK-054's three-representative-point sampling policy (first substantive gate,
a middle gate, the final gate) and the successful-run ordered-argv comparison
already catching an omitted, duplicated, or reordered command. No Rust
source, `Cargo.toml`, or `Cargo.lock` changed.

**MSRV extension.** The implementation review
(`.git-exclude/reviewed/2026-08-02-r1-1-gate-integration-coverage-review.md`)
found the delivered change correctly scoped to only the two named
stable-toolchain lines, per handoff 004's explicit non-change scope — but
identified that this left `cargo +1.91 test --workspace --lib --bins
--locked` uncorrected, so the conformance suite still ran unguarded on the
MSRV toolchain. The review authorized the same fix there as a scope
amendment. `cargo +1.91 test --workspace --lib --bins --locked` became
`cargo +1.91 test --workspace --locked`, with `write_expected()` updated to
match. The full gate was rerun rather than assumed to pass:

| Command | Exit | Observed result |
|---|---:|---|
| `bash scripts/check-release-gates.sh` (rerun) | 0 | `Release gates: all checks passed`; the `cargo +1.91 test --workspace --locked` section shows app 202, model 56, `Running tests/engine_conformance.rs` with `26 passed`, and doctests `0`/`0`/`4` — identical composition to the stable pass |
| `bash scripts/check-release-gates-self-test.sh` | 0 | 11 checks passed against the further-modified gate |

Both toolchains now run the full workspace test surface inside the canonical
gate. R1-1 closes with this correction.

## M6 layer L1 — first cross-platform evidence — 2026-08-03

RFC MK-056 defines three verification layers. This records the first run of
**L1 — cross-platform CI**, which is also the first time this workspace has ever
been compiled on macOS or Windows.

Before this run, the branch had never been pushed: 46 commits spanning M1
through M7, R1, and five RFCs existed only on the development machine. The push
of `mockup-v0-01` at `469e6cf` both established the remote and triggered the
workflow.

**Run:** GitHub Actions ID `30824280662`, branch `mockup-v0-01`, commit
`469e6cf`, 2026-08-03 14:46:08Z → 14:51:08Z (five minutes, cold, no populated
cache).

| Platform | stable | Rust 1.91 |
|---|---|---|
| `ubuntu-latest` | success | success |
| `macos-latest` | success | success |
| `windows-latest` | success | success |

All six legs ran `cargo build --workspace --locked` then `cargo test --workspace
--locked`. `fail-fast: false` ensured every leg reported independently rather
than the first failure cancelling the rest.

### Verification performed

Leg conclusions were read from the run summary. Because a green leg could in
principle build without running tests, **two legs were spot-checked against
their raw logs** — `windows-latest / stable` and `macos-latest / 1.91`. Both
report the same composition as the local Linux gate:

| Target class | Count |
|---|---:|
| `apimokka` (app) | 202 |
| `apimokka-model` | 56 |
| `engine_conformance` integration suite | 26 |
| Doctests | 4 |

The remaining four legs were not individually log-checked.

The 26 is the load-bearing number. The MK-055 conformance suite creates real
workspaces on disk in temporary directories and drives
`apimock_config::Workspace::load` against them — genuine file I/O, path
handling, and TOML loading. It is the most platform-sensitive code in the
repository, and it passes unmodified under Windows path semantics.

### The predicted failure did not occur

The implementation review recorded a candidate explanation should the Linux legs
fail: GitHub-hosted `ubuntu-latest` runners not shipping Wayland/X11/xkbcommon
development headers that iced's winit/wgpu stack can need at link time. An
`apt-get` step was pre-authorized to avoid a round trip.

It was not needed. The image ships what the stack requires. The decision not to
add an unverified step for an unobserved problem was correct, and the
pre-authorization goes unused.

### What this establishes, and what it does not

**Establishes:** the workspace builds, and its logic holds, on Linux, macOS, and
Windows, on both stable and the declared MSRV. The roadmap's cross-platform
support claim has evidence behind it for the first time.

**Does not establish** anything about how the application looks or behaves on
macOS or Windows. This is build-and-test evidence only. MK-056's layer L2
(scripted GUI verification) and layer L3 (human sessions) are both entirely
undone, and no interaction, layout, focus, or visual claim may be made from this
run.

`README.md:40` states a Linux desktop prerequisite and attributes it to iced
0.14. This run demonstrates both halves of that statement to be false. Its
correction is already in scope for the M6 preparation gate.

**The living command contract is `check-release-gates-self-test.sh`'s
`write_expected()` function, which asserts the gate's argv byte-for-byte —
not any prose list, including the one in this document or in MK-054's RFC
body.** MK-054 §5's "complete ordered external-command contract" is a
frozen design-time record of what the gate ran when MK-054 shipped; it does
not update itself when the gate's contract later changes, as it just did
here. This was flagged as NB1 in the MK-055 checkpoint review
(`.git-exclude/reviewed/2026-08-01-rfc-mk055-harness-checkpoint-review.md`)
and is stated plainly here so a future reader of MK-054 does not mistake its
historical list for the current gate.

## Advisory inventory — current entry, 2026-09-16

The M4 table (2026-07-23) and its 2026-08-01 addendum above are frozen evidence
for those milestones and are correct as records of them. **This is the current
inventory**, and it is the one R2 should read.

RFC MK-054's policy is unchanged and is deliberate: `cargo audit` blocks on a
**vulnerability**; unmaintained and unsound warnings are inventoried here rather
than promoted to blocking. MK-054's non-goals reject denying every RustSec
category, and its alternatives reject an exception registry, on the grounds that
a compatible patched release was available for the advisories that mattered.

| Command | Exit | Observed result |
|---|---:|---|
| `cargo audit` | 0 | **Zero vulnerabilities; four allowed warnings**; 1,246 advisories loaded; 434 packages scanned |

cargo-audit 0.22.2; advisory database revision
`e2e640471715167f73e22eaf761f2e547adafeec`, timestamped
`2026-09-14T18:06:06+02:00`.

| Advisory | Package | Version | Category | Compiled | Resolved workspace dependency path |
|---|---|---:|---|---|---|
| RUSTSEC-2024-0436 | `paste` | 1.0.15 | unmaintained | **No** | `paste → metal → wgpu-hal → …` — Apple-only. `cargo tree -i paste` on a Linux host prints *nothing to print*; `cargo audit` still reports it because it scans the target-agnostic `Cargo.lock`. |
| RUSTSEC-2026-0192 | `ttf-parser` | 0.25.1 | unmaintained | **Yes** | Font/text, window decoration. Unchanged from the M4 inventory. |
| RUSTSEC-2026-0190 | `anyhow` | 1.0.102 | unsound | **No** | Empty inverse tree on every target and edge kind; lockfile-only residue referenced by the `wit-bindgen`/`wasm-metadata` component-model entries. |
| RUSTSEC-2026-0253 | `lru` | 0.16.4 | unsound | **Yes** | `lru → cryoglyph → iced_wgpu → iced_renderer → iced → apimokka`. See the acceptance below. |

### What changed since the 2026-08-01 addendum

- **`memmap2` 0.9.10 → 0.9.11 (RUSTSEC-2026-0186) and `event-listener` 5.4.1 →
  5.4.2 (RUSTSEC-2026-0221) are resolved.** Applied 2026-09-12 by
  `cargo update -p memmap2 -p event-listener`, which moved exactly those two
  packages. Both reach us through `iced`, not through `snora`.
- **`rustybuzz` (RUSTSEC-2026-0206) has left the graph entirely.** It is no
  longer a dependency at any version; `cargo tree -i rustybuzz` reports no
  matching package.
- Warning count 6 → 4. Two unmaintained, two unsound, zero vulnerabilities.

### `lru` — an accepted risk, distinct from the rest

`lru` is **the only advisory in this graph that is both unsound and actually
compiled.** It is a potential use-after-free from lack of panic safety in
`LruCache::pop()`, on the wgpu render path, which is iced's default renderer.

**It cannot be cleared by us or by any consumer of iced today**: `cargo update
-p lru` moves zero packages, because `cryoglyph` constrains it below the patched
0.18.2 and has published no release that lifts the constraint. Reaching the
failure requires a stored key whose `Drop` panics with unwinding enabled — a
path this application does not create.

**Retirement condition:** re-check on any `cryoglyph` or `iced` release. This is
recorded as an accepted risk in `ROADMAP.md`'s risk table, not merely left in
scanner output, because it is a different class from the unmaintained-crate
advisories and should not be read alongside them.

### Provenance

`memmap2` and `event-listener` were surfaced by snora's 2026-09-12 advisory-gate
correction, which disclosed that their own `cargo-deny` configuration left
`unsound` unset — a scope whose default excludes transitive dependencies, so
their gate had never reported unsoundness at all. That default does not apply
here: this repository runs `cargo audit`, which has no equivalent setting, and
all four unsound advisories were already in hand from running the scan rather
than from adopting their published list. Their correction is what identified two
of them as fixable.

### Addendum, 2026-09-17 — `anyhow` cleared; three warnings

`cargo update -p anyhow` moved exactly one package, 1.0.102 → 1.0.104,
clearing **RUSTSEC-2026-0190**. 314 tests pass; the gate is green. `cargo audit`
now reports **zero vulnerabilities and three warnings** — `paste` and
`ttf-parser` (unmaintained) and `lru` (unsound, the accepted risk above).

**Why take a patch for a crate this graph never compiles.** The 2026-09-16 entry
records `anyhow` as lockfile-only here: its inverse tree is empty on every target
and edge kind. That measurement stands. snora's third advisory note
(2026-09-16) withdrew its own advice to weight `anyhow` that way, because two
other consumers compile it directly. Their correction does not change *our*
reachability — it was always our own measurement — but the reasoning a consumer
gave them applies with more force here: *"not called"* is a weaker guarantee
than *"not there"*, and *"not compiled"* still leaves a row every future reader
must re-derive. One package, no collateral.

**Also confirmed while checking their note.** They report `crossbeam-epoch`
**RUSTSEC-2026-0204** (a vulnerability, patched in 0.9.20) reaching iced
consumers who enable its `image` feature. We do not enable `image`, but we carry
the crate anyway, by a path snora never sees:
`crossbeam-epoch → crossbeam-deque → ignore → apimock-routing 6.0.0 → apimokka`
— part of the eleven-crate growth recorded at M11. **Our lockfile already
resolves 0.9.20, the patched version**, so nothing is owed. It is recorded
because it is a clean instance of their closing rule: a dependency's advisory
list describes its graph, never a bound on ours.

### Addendum, 2026-10-21 — three new unmaintained advisories; six warnings

| Command | Exit | Observed result |
|---|---:|---|
| `cargo audit` | 0 | **Zero vulnerabilities; six allowed warnings**; 1,348 advisories loaded; 434 packages scanned |

Three advisories were added to the database since the 2026-09-17 entry, all
**unmaintained**, none a vulnerability:

| Advisory | Package | Version | Compiled | Resolved workspace dependency path |
|---|---|---:|---|---|
| RUSTSEC-2026-0370 | `zvariant` | 5.11.0 | **Yes**, Linux only | `zvariant → zbus 5 → mundy → iced_winit → iced → apimokka` |
| RUSTSEC-2026-0371 | `zbus_names` | — | **Yes**, Linux only | same subtree |
| RUSTSEC-2026-0372 | `zvariant_derive` | — | **Yes**, Linux only | same subtree |

Carried over unchanged: `paste` (RUSTSEC-2024-0436, lockfile-only),
`ttf-parser` (RUSTSEC-2026-0192), and `lru` (RUSTSEC-2026-0253, the accepted
unsound risk recorded in `ROADMAP.md`'s risk table).

**The gate is unaffected, by MK-054's deliberate policy**, not by accident: it
blocks on a **vulnerability**, while unmaintained and unsound warnings are
inventoried here. That policy was chosen in M4 and its non-goals explicitly
reject denying every RustSec category.

**Disclosed by snora on 2026-10-20 and independently confirmed here**, including
the dependency path. They reach the graph through iced's default
`linux-theme-detection` feature and do not depend on the snora version.

**The remedy snora suggests is not available to this programme.** They offer
*"turn off iced's `linux-theme-detection` if you don't need the system colour
scheme"*. We do not need it — apimokka selects among four explicit presets and
reads no system appearance — but **MK-054's non-goals list *"disable iced
defaults"***, so switching a default iced feature off is out of scope for the
mockup. Recorded instead as a production-integration input: the production
project can clear three advisories and drop the whole `mundy`/`zbus` subtree if
it likewise has no use for system theme detection.

### Addendum, 2026-12-03 — the yanked crates cleared; nine warnings

`cargo audit` reported **two yanked crates** on 2026-12-02 — `async-executor`
1.14.0 and `clipboard-win` 5.4.1 — among eleven warnings. A yanked version in
the lockfile is a supply-chain signal rather than a style one, and the M6
session build is about to be frozen, so they were cleared **before** the
freeze rather than after.

`cargo update -p async-executor -p clipboard-win` moved **exactly two
packages** (1.14.0 → 1.14.1, 5.4.1 → 5.4.3), verified from the lockfile diff
rather than from the command's own summary — the near-miss recorded under
task 015, where a bare `cargo update` would have carried the engine with it.

**A third yank appeared between the two runs, and was not caused by the
update:** `pin-project-lite` 0.2.17, which the lockfile diff shows did not
move, so crates.io yanked the version we already held. `cargo update -p
pin-project-lite` moved it 0.2.17 → 0.2.19, one package.

**State after, measured:** 453 crates scanned, **zero vulnerabilities, nine
allowed warnings** — six unmaintained (`paste`, `pin-utils`, `ttf-parser`,
`zbus_names`, `zvariant`, `zvariant_derive`), three unsound (`lru`, `rustix`,
`tokio`), **no yanked crates**. Three packages moved in total and nothing else;
the gate is green on both toolchains, 470 tests, and `cargo deny check
licenses sources` reports `licenses ok, sources ok`. **No snora or apimock-rs
version changed** — the pins hold.
