# Handoffs — MK-064, Save reports the fields it did not apply

[MK-064](../../accepted/MK-064-save-reports-unapplied-fields.md) was accepted
on 2026-12-05, the day it was written, from the owner's one-word decision on
D-50: a Save that cannot apply a field should **report** it, not refuse.

The design was then revised twice before any code existed, and both revisions
are the reason this directory is short on argument:

- the owner asked **whether a report can be missed**, which moved the lasting
  half of it off the banner and onto the field itself (§4c) — a standing,
  non-dismissible line that **names the stored value**, because once a field
  diverges from the store nothing in this application shows the store;
- task 050's review found a case where the draft **maps perfectly well** and
  still disagrees with what is stored, so the trigger became *disagreement*
  rather than *failure to map* — which also dissolved the group-granularity
  limitation the dev team had flagged.

Three content items are deliberately unsettled by acceptance — §5's wording,
the plural banner, and the drawer label — and all three come back with the
implementation, in both locales, for the owner.

| Task | Handoff | Covers |
|---:|---|---|
| 054 | [`054-the-field-that-says-what-is-stored.md`](./054-the-field-that-says-what-is-stored.md) | The whole RFC: the single predicate yielding field identities for both consumers, the drawer line, the banner's *one statement per subject*, and §4c's standing field line — the part that makes the rest safe to miss. Carries the identity-versus-key rule from task 052 (the operation key is as wide as its mapping, the report identity as narrow as the field; re-keying reopens D-51), the D-37/D-40 trap it is most likely to walk into, the requirement that the keystroke case run on the `Live` harness rather than `Simulator`, and task 053's owed notice fix at the undo-stack cap. **Closes D-50 and D-44's remaining half. Issued 2026-12-05.** |
