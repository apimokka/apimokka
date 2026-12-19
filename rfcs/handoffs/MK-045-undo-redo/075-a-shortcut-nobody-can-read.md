# Task 075 — a shortcut nobody can read (D-68)

**RFCs:** MK-045 owns both buttons; **MK-059 §7.1** owns the contrast audit and
its fixture, and that is where the hole is. **Written:** 2026-12-20, architect.
**Cycle:** C8. **Found by you, in task 073, and reported instead of quietly
fixed — which is why it is a task with a number rather than a line in a diff.**

## The measurement

From your own English capture of the redo banner, sampled by pixel:

| | colour | ratio on the button fill `#1D4ED8` |
|---|---|---|
| the label **Redo** | `#F4F6F8` | 6.19 : 1 |
| the shortcut **Ctrl+Shift+Z** | `#6A717E` (`theme::muted`) | **1.36 : 1** |

AA asks 4.5:1 of text and 3:1 even of non-text UI. **1.36:1 is not dim, it is
absent.** Your reading that the Undo button has the same defect is correct —
`shell/view.rs:334-336` is the same two lines and predates task 073.

## Do

1. **Both buttons' shortcut text takes the label's colour**, not a dimmed one.
   The rule is ours already, from task 036: *on a surface with one guaranteed
   colour, reuse that colour; never dim it or invent a second pairing.* A filled
   button is exactly such a surface. If the gap between label and shortcut needs
   to read as a gap, that is spacing's job, not colour's.
2. **Take the colour from the token the button's own fill pairs with** —
   whatever snora names as the foreground for that fill. Do not write a literal
   `#F4F6F8`, and do not reach for `theme::muted`.
3. **Make the assertion able to see it.** `muted_surfaces` in `theme/tests.rs`
   is five *container* styles, which is why this survived: the one place we put
   muted text on a saturated fill is the one place the test cannot look. Extend
   the fixture to cover **text on a filled control**, so any future
   muted-on-primary pairing fails the gate in all four presets. If the shape of
   that fixture resists, say so rather than forcing it — §7.1's list was written
   for containers and may want a sibling rather than a stretch.
4. **Check the rest of the tree for the same pairing**: any other `theme::muted`
   inside a filled button or a saturated chip. Report what you find; fix only
   what is the same defect.

## Do not

- Do not restyle either banner, change its words, its spacing, or when it shows.
- Do not change `theme::muted` itself. It is correct on the containers it was
  measured against; the defect is where it was used.

## Evidence I will check

1. Gate exit 0; clippy exit 0; CI green.
2. **The computed ratio, in a test**, for the shortcut on both buttons in all
   four presets — a number in an assertion, not a screenshot. That is what makes
   it a regression rather than a repair.
3. **Recaptures of both banners** in both locales, read at size: the redo banner
   via `--redo-banner`, and the **Undo banner, which has never been captured**.
   Check the machine is quiet first; task 072 will tell you.
4. **The six default frames unmoved** — neither banner appears in them, so a
   moved frame means something else changed.
5. Mutations: the shortcut back to `theme::muted`; the new fixture entry removed
   (the assertion must then have nothing to say, which is itself the thing to
   see).
