# Task 066 — the bump, the oracle re-pin, and a feature we should own

**RFC:** MK-060. **Written:** 2026-12-19, architect, from task 065's survey.
**Cycle:** C4. **First of three.** 068 and 069 follow it and depend on it.

Your survey earned this: the bump itself is now the smallest part.

## Do

1. **`cargo update -p apimock-routing -p apimock-config`** to 6.4.0. No
   `Cargo.toml` version edit — the requirement is `"6"` and it already resolves.
2. **Re-pin both oracle guards** — version and checksum in
   `check-matcher-oracle.sh` and `check-engine-oracle.sh`, and whatever their
   self-tests need. You flagged that you cannot promise one line per script:
   that is fine. **If a guard's feature-set pin (`[default]`, `[default, std]`)
   has drifted, stop and report it rather than re-pinning it** — a feature-set
   change is a contract change and it is mine to read.
3. **Declare `serde_json`'s `preserve_order` in our own manifest**, and pin the
   behaviour with a test.

   Your §5 is the most valuable paragraph in the survey, so I am acting on it
   rather than recording it: today the Fallback editor's **Format JSON** sorts
   keys, after the bump it preserves them, and the cause is **another crate's
   feature arriving through Cargo's feature unification**. That is a behaviour
   our users see, decided by a dependency's manifest. Two consequences:
   - **Preserving is the behaviour we want.** Format JSON formats a user's
     JSON; re-ordering their keys is a silent edit of their data, and the
     engine's own 6.2 principle is *what you put in is what comes out*.
   - **We must own it.** Declare the feature on our own `serde_json`
     dependency so the behaviour does not depend on the engine keeping it, and
     write the test you suggested: an object with keys out of alphabetical
     order survives Format JSON in the order typed. Name the test so the next
     reader knows it is a decision, not an accident.
4. Verify what the survey already measured, on the branch this time: clippy
   clean, gate exit 0, the frames unmoved, `cargo audit` unchanged.

## Do not

- **Do not touch the PATCH sentences, `mapping.rs:96`, or Test Rule's
  unsupported path.** That is task 068, and it exists because the bump makes
  those three sentences false. 068 must be accepted **before 0.11.0 is tagged**;
  the tag checklist in `ROADMAP.md` says so.
- Do not touch `rejection_text`'s recorded table, MK-052's list, or the five
  operator cases — task 069.
- Do not update the dated 5.10.0 identities in `docs/`; you were right to leave
  them as history.

## Evidence I will check

Gate exit 0 (with the re-pinned guards), CI green on six legs, the six default
frames, the new Format JSON test plus a mutation of it, and the oracle scripts'
diff — I will read the checksums against the registry myself.
