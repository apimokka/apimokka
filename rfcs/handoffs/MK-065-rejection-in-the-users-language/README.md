# Handoffs — MK-065, The rejection speaks the user's language

[MK-065](../../done/MK-065-the-rejection-speaks-the-users-language.md) came
out of task 054's review, and out of two corrections to it.

The review registered **D-52** — the rejection banner showing
`root_value: ValueOutOfRange` — and recorded the fix as *content, so the
owner's*. Reading the tree afterwards made both halves wrong:

- the identifier sits in `technical_detail`, which `friendly_error.rs` and
  MK-040 **designed** to carry a raw message. The breach is not the slot; it is
  that the plain detail says *"Correct the field and try again."* for every
  rejection in the application, and never which field or why;
- **MK-036 already specifies the missing content** — its validation-message
  register holds *"Port must be a number between 1 and 65535."* and three more,
  almost verbatim. What was called a decision for the owner is mostly an
  accepted specification that was never implemented.

And it surfaced a fact the review did not have: the problem banner is **not
localised at all**. Sixteen titles and eleven details are English literals
composed in the reducer, in an application whose view layer carries no English
prose. That is **D-53**, and M6's session 2 is the Expert persona in Japanese.

Three tasks, in an order chosen so the banner is never half-translated: the
locale first, the reason second, and the guard on the reason third.

| Task | Handoff | Covers |
|---:|---|---|
| 055 | [`055-the-banner-in-the-users-language.md`](./055-the-banner-in-the-users-language.md) | Every production title and detail keyed in both locales, resolved at composition; the title crosses the presenter boundary as a `Key`; the wizard notice; the technical line untouched. Closes **D-53**. Carries task 054's required `Rule {…}` case. **Accepted 2026-12-07** (`1353bfd`): 35 keys, English byte-identical three ways, the carried case discharged three ways, and a 17th title the architect's table had missed. |
| 056 | [`056-the-banner-says-why.md`](./056-the-banner-says-why.md) | MK-065 §4's sentence table, selected by §3's identity, filling the rejection banner's detail and MK-064 §5's `{reason}` from one table. Closes **D-52** and ends MK-064 §5's interim. **Carries two items from task 055's review:** a per-file key census with counts, and the drawer naming which rule. **Issued 2026-12-07**, and larger than this RFC first thought: MK-064 §5's interim was never built, so the save banner's own sentence shows the identifier in Guided as well — see §6c. **Accepted 2026-12-08** (`e5e2797`): one selector with no wildcard over either enum, 24 keys in both locales, the three readings composed by one function, and the identifier gone from every user-visible string over 46 driven refusals as a property derived from the model's own enums. Their walk also found that the rule editor offers **PATCH**, which the pinned engine refuses in its own words — **D-56**, after M6. |
| 057 | [`057-the-sentence-is-pinned-to-its-pair.md`](./057-the-sentence-is-pinned-to-its-pair.md) | The selector recorded as a table, by hand from §4, and made total — so a *symmetric* swap of two sentences cannot survive the suite, as one did at task 056's review (`InvalidJson` ↔ `InvalidNumber`, 557 green). And **§4e**, added today: a whole unapplied rule is not a *field* and **is** saved, so it gets its own banner and its own reason clause in place of *"Nothing is saved for it."* Closes nothing in the register — it closes the guard D-52's closure rests on. **Accepted 2026-12-13** (`3eb9ee4`): a **49-row table**, hand-written from §4 and total over 20 subjects × every kind, so the selector and the record are one function; the architect derived the same 49 independently and four further mutations all red, including a symmetric swap of two path keys that moves no census row. §4e shipped in both locales. **MK-065 is complete and moved to `done/`.** |

Three things this directory deliberately does not do: touch the technical line
(MK-040 decided it), touch `FriendlyProblem`'s shape (MK-039 put it in the
model crate on purpose, and MK-065 §5 records what render-time resolution would
cost), or decide the recovery-action path that nothing produces — **D-54**,
the owner's, after M6.

**MK-065 closed 2026-12-13.** Three tasks, each reviewed and accepted: the
locale (055), the reason (056), and the guard on the reason (057). What the
directory leaves behind, deliberately: the table pins which sentence a pair
gets, never its words — copy is MK-036's register — and **D-56**, the method
picker that offers PATCH, is scheduled after M6 because MK-052 retains
unavailable choices and task 056 made the refusal legible.
