# Task 096 — two of three are one update away (D-95)

**RFC:** MK-054. **Written:** 2026-12-28, architect. **Cycle:** C8.
Review: `.git-exclude/reviewed/2026-12-28-task095-review.md` §advisories.

You put the three `unsound` advisories to me and said `tokio` and `rustix` are
not optional for us. Two of them move inside our existing requirements.

## What I checked, so you do not repeat it

`cargo update --dry-run -p lru -p tokio -p rustix@1.1.4`, with MSRV 1.91:
**`rustix` 1.1.4 → 1.1.7**, **`tokio` 1.52.3 → 1.55.1**, `libc` 0.2.186 →
0.2.192 following. **`lru` does not move.** No requirement changes and no pin
moves; snora stays at 0.74 and iced at 0.14.

## Do

1. **Update `rustix` and `tokio`** (and whatever cargo pulls with them).
   **Confirm from the advisories themselves** that 1.1.7 and 1.55.1 are at or
   past the patched versions — do not infer it from the audit going quiet, and
   say which version each advisory names.
2. **Measure the lock delta by package set**, as you did at 095: what left,
   what arrived, what changed version. **Not a `tail` of cargo's output** —
   that is my error from task 085 and the reason the rule exists.
3. **Six frames byte-identical**, gate exit 0, then CI with all six legs read.
   `tokio` is in the shipped binary and the MSRV leg is the one that matters.
4. **`lru`: record, do not chase.** It arrives by `cryoglyph` ← `iced_wgpu`,
   its requirement admits nothing newer, and `RUSTSEC-2026-0253` needs a cached
   value whose `Drop` panics inside `LruCache::pop()`. **Write that argument
   down once**, in the MK-054 ledger, with the date and what would overturn it
   — so C6 reads it instead of deriving it again under release pressure.
5. Say what the audit lists afterwards. **The four unmaintained and yanked
   warnings stay**; I am not asking you to chase `paste`, `pin-utils`,
   `ttf-parser` or `owned_ttf_parser`, and the last two are `cryoglyph`'s.

## Do not

- Do not add an `audit` ignore for anything, including `lru`.
- Do not bump iced, snora, or any direct dependency's requirement.
- Do not touch the baselines or the rig.

## Why this is worth doing now rather than at C6

`tokio` and `rustix` ship in every binary we will publish, and the fix costs a
lockfile line each. Finding that out at the Store or Flathub gate, with a tag
cut, is the expensive version of this task.
