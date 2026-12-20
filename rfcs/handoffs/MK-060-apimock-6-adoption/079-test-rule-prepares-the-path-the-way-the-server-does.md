# Task 079 — Test Rule prepares the path the way the server does (D-67)

**RFC:** MK-060, with MK-028 (Test Rule). **Written:** 2026-12-20, architect.
**Cycle:** C8. Found by you in task 065.

Today `match_test.rs:61` compares the **typed** request path against the
**configured** rule path:
`url_operator(op).is_match(request.url_path, &rule.url_path)`. The server does
neither of those things raw. Test Rule's whole purpose is to say what the server
would do, so this is the one place a false negative costs the user their trust
in the tool.

## What I verified in 6.4.0 before writing this, because it changes the shape

1. **The request path** is percent-decoded then normalised, in that order, by
   `apimock_routing::util::http::percent_decode_url_path` and
   `normalize_url_path` — both `pub`, in a `pub mod`.
2. **The rule's own path is normalised too**, at load:
   `rule.rs:82` sets `value_with_prefix = url_path_with_prefix(value, prefix)`,
   which is `normalize_url_path(value, prefix)`. **The register row did not say
   this, and it is half the defect**: we compare a prepared request against an
   unprepared rule, so a rule written `health` or `/health/` also behaves
   differently here than on the server.
3. **`UrlPath::is_match` is not uniform across operators**:
   ```
   RuleOp::Contains => op.is_match(request, self.value)              // raw
   _                => op.is_match(request, self.value_with_prefix)  // normalised
   ```
   `Contains` deliberately matches the **raw** configured value. We would not
   have guessed that, and a hand-written version of this rule is exactly what
   our house rule forbids.

## Do

1. **Prepare the request path with the engine's own two functions, in the
   engine's order**: `percent_decode_url_path`, then `normalize_url_path`.
2. **Do not write the per-operator split yourself. Call the engine's.**
   `UrlPath` is `pub` with `pub` fields and a `pub fn is_match`, so build one —
   `value` from the rule as configured, `value_with_prefix` from
   `normalize_url_path` (the engine's own, since `url_path_with_prefix` sits
   behind a private `mod util`), `op` the mapped operator — and call
   `is_match(prepared_request_path)`. The `Contains` exception then comes from
   the engine and stays right when the engine changes it.
3. **Pass `None` as the prefix, and say why in a comment**: neither
   `RuleSetView` nor `RootSettings` represents a rule-set prefix, so there is no
   prefix to pass. **Record that as a gap** — a workspace whose TOML sets one
   would be mis-modelled here and in the editor both. One line in the request
   back to me; I will register it. Do not add the field.
4. **The result must show what was compared** when it differs from what was
   typed. A user who types `/my%20file`, gets a match, and sees only their own
   text has been told the answer without the reason. One line, both locales,
   only when prepared ≠ typed.

## Do not

- Do not reimplement decoding, normalisation, the prefix merge or the `Contains`
  exception. If something you need is private in the engine, **stop and say
  so** — that is a finding about the engine's surface, not an invitation.
- Do not touch the other conditions (method, headers, body). D-67 is the URL
  path only.
- Do not change what Test Rule says when a rule matches or does not; only the
  path preparation and the new "what was compared" line.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **The table from the register row, as a test**: `url_path equal "/my file"`
   against a typed `/my%20file` is now a **match**, as on the server. Plus a
   rule written `health` and one written `/health/` against `/health`; a
   `Contains` case that proves the raw value is used (one where normalising the
   configured value would change the answer); and `..` dropped by the engine's
   own normalisation.
3. **A mutation that would pass a hand-written version**: make `Contains` use
   `value_with_prefix` like the others. If no test goes red, the delegation is
   not real.
4. Captures only if the new line changes a default frame — it must not, since
   nothing in the six is a Test Rule with an encoded path. Say so rather than
   running the rig if that holds.
