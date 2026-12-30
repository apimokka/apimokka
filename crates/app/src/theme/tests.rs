//! D-13 contract tests (task 021 and its correction round). They pin the §5
//! measurements so a later change cannot silently trade muted-text contrast
//! for surface separation, or the reverse.
//!
//! Boundary decision: single-responsibility — this is `theme.rs`'s entire
//! contract-test suite (D-13, D-15, D-21 and its round-2 correction), one
//! `#[cfg(test)] mod tests` the design module includes by `#[path]` rather
//! than inlining; splitting the design module's own tests from its own
//! source would be the opposite boundary to every other module in this
//! crate, not a cleaner one. Task 036 round 2 grew it past the 500-line
//! signal threshold by adding D-21's missed colours (buttons, the cursor
//! ring, a call-site census) to the same surface's existing contract, not
//! by taking on a second responsibility.

use super::*;
use snora::design::{Tokens, theme as snora_theme};

/// WCAG 2.x relative luminance.
fn luminance(c: Color) -> f32 {
    let lin = |v: f32| {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// `fg` composited over an opaque `bg`, in sRGB.
fn over(fg: Color, bg: Color) -> Color {
    let a = fg.a;
    Color {
        r: fg.r * a + bg.r * (1.0 - a),
        g: fg.g * a + bg.g * (1.0 - a),
        b: fg.b * a + bg.b * (1.0 - a),
        a: 1.0,
    }
}

/// WCAG contrast ratio of `fg` on `bg`. `bg` must be opaque: a translucent
/// fill is composited over the page it sits on first (see `over`), so the
/// figure is what renders. Passing a translucent `bg` is a bug in the caller.
fn ratio(fg: Color, bg: Color) -> f32 {
    assert!(
        bg.a >= 1.0,
        "ratio needs an opaque background; composite over the page first"
    );
    let fg = over(fg, bg);
    let (a, b) = (luminance(fg), luminance(bg));
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

struct Preset {
    name: &'static str,
    tokens: Tokens,
    high_contrast: bool,
}

fn presets() -> [Preset; 4] {
    [
        Preset {
            name: "light",
            tokens: Tokens::light(),
            high_contrast: false,
        },
        Preset {
            name: "dark",
            tokens: Tokens::dark(),
            high_contrast: false,
        },
        Preset {
            name: "hc_light",
            tokens: Tokens::high_contrast_light(),
            high_contrast: true,
        },
        Preset {
            name: "hc_dark",
            tokens: Tokens::high_contrast_dark(),
            high_contrast: true,
        },
    ]
}

/// Every style that places muted text, as the §7.1 audit and its correction
/// round identified them. No exclusions.
fn muted_surfaces(t: &Theme) -> [(&'static str, container::Style); 5] {
    [
        ("panel_style", panel_style(t)),
        ("chip_style", chip_style(t)),
        ("card_style", card_style(t)),
        ("card_selected_style", card_selected_style(t)),
        ("card_parent_selected_style", card_parent_selected_style(t)),
    ]
}

fn fill(style: &container::Style) -> Color {
    match style.background {
        Some(Background::Color(c)) => c,
        other => panic!("expected a solid fill, got {other:?}"),
    }
}

/// The page a surface sits on in these tests: the preset's base colour.
fn page_of(t: &Theme) -> Color {
    t.extended_palette().background.base.color
}

/// MK-064 §4c: the standing line sits on a card (the editor) and on a
/// settings section; its colour is a token with a guarantee on that fill, and
/// this measures it rather than trusting the token's own doc.
#[test]
fn the_unapplied_line_meets_aa_on_every_surface_a_field_sits_on() {
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let page = page_of(&t);
        let text = unapplied_text(&t);
        for (name, style) in muted_surfaces(&t) {
            let r = ratio(text, over(fill(&style), page));
            println!("unapplied line {} on {name}: {r:.2}:1", p.name);
            if r < 4.5 {
                failures.push(format!("{} {name} {r:.2}:1", p.name));
            }
        }
    }
    assert!(failures.is_empty(), "below AA 4.5:1: {failures:?}");
}

#[test]
fn muted_text_meets_aa_on_every_muted_surface_in_all_presets() {
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let page = page_of(&t);
        let muted = muted(&t);
        for (name, style) in muted_surfaces(&t) {
            let r = ratio(muted, over(fill(&style), page));
            if r < 4.5 {
                failures.push(format!("{} {name} {r:.2}:1", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "muted text below AA 4.5:1: {failures:?}"
    );
}

#[test]
fn light_and_dark_muted_surfaces_fill_with_their_snora_tokens() {
    for p in presets().into_iter().filter(|p| !p.high_contrast) {
        let t = snora_theme(&p.tokens);
        let surface = to_iced_color(p.tokens.palette.surface);
        let raised = to_iced_color(p.tokens.palette.surface_raised);
        for (name, style) in muted_surfaces(&t) {
            // The selected parent is the one deliberate exception: F8 gives it
            // the snora `surface_raised` token as its state fill.
            let expected = if name == "card_parent_selected_style" {
                raised
            } else {
                surface
            };
            assert_eq!(fill(&style), expected, "{} {name} fill", p.name);
        }
    }
}

#[test]
fn light_and_dark_surfaces_carry_token_borders_with_visible_contrast() {
    // `surface` is 1.08–1.11:1 from the page in Light and Dark (§5), so the
    // border is the edge. Each border must be a snora token and clear the
    // WCAG 1.4.11 non-text threshold of 3:1 against the surface it outlines.
    for p in presets().into_iter().filter(|p| !p.high_contrast) {
        let t = snora_theme(&p.tokens);
        let surface = to_iced_color(p.tokens.palette.surface);
        let token_border = to_iced_color(p.tokens.palette.border);
        let primary = t.extended_palette().primary.base.color;
        let expected = [
            ("panel_style", token_border, 1.0),
            ("chip_style", token_border, 1.0),
            ("card_style", token_border, 1.0),
            ("card_selected_style", primary, 2.0),
            ("card_parent_selected_style", token_border, 2.0),
        ];
        for ((name, style), (expected_name, colour, width)) in
            muted_surfaces(&t).into_iter().zip(expected)
        {
            assert_eq!(name, expected_name);
            assert_eq!(style.border.width, width, "{} {name} border width", p.name);
            assert_eq!(
                style.border.color, colour,
                "{} {name} border colour",
                p.name
            );
            let r = ratio(colour, surface);
            assert!(
                r >= 3.0,
                "{}: {name} border is {r:.2}:1 against the surface, below 3:1",
                p.name
            );
        }
    }
}

#[test]
fn muted_surfaces_stay_pairwise_distinct() {
    // Pairwise distinctions the design relies on. Some pairs share a fill and
    // are told apart by border; the selected parent differs by fill and shadow.
    for p in presets().into_iter().filter(|p| !p.high_contrast) {
        let t = snora_theme(&p.tokens);
        let panel = panel_style(&t).border;
        let chip = chip_style(&t).border;
        let card = card_style(&t).border;
        let selected = card_selected_style(&t).border;
        let parent = card_parent_selected_style(&t).border;

        // Card on panel: same fill, so the card's border must exist.
        assert!(
            card.width > 0.0 && card.width == panel.width,
            "{} card vs panel",
            p.name
        );
        // Chip on panel: same fill, same border token; the pill shape carries it.
        assert_eq!(chip.color, panel.color, "{} chip vs panel colour", p.name);
        // Selected card vs unselected card: width and colour both differ.
        assert!(
            selected.width > card.width,
            "{} selected vs card width",
            p.name
        );
        assert_ne!(
            selected.color, card.color,
            "{} selected vs card colour",
            p.name
        );
        // Selected parent vs unselected card: width differs.
        assert!(parent.width > card.width, "{} parent vs card width", p.name);
        // Selected parent vs selected card: colour differs.
        assert_ne!(
            parent.color, selected.color,
            "{} parent vs selected colour",
            p.name
        );
        // F8: selected parent vs unselected card must have two independent
        // cues, at least one not a border-width delta. Fill (surface_raised vs
        // surface) and shadow parity (the raised shadow, same as the card's).
        let parent_fill = fill(&card_parent_selected_style(&t));
        assert_eq!(
            parent_fill,
            to_iced_color(p.tokens.palette.surface_raised),
            "{} parent fill is the raised token",
            p.name
        );
        assert_ne!(
            parent_fill,
            to_iced_color(p.tokens.palette.surface),
            "{} parent fill differs from the card fill",
            p.name
        );
        assert_eq!(
            card_parent_selected_style(&t).shadow,
            card_style(&t).shadow,
            "{} parent carries the card shadow",
            p.name
        );
    }
}

#[test]
fn high_contrast_presets_keep_their_iced_slots_and_borders() {
    // §8.3: the high-contrast presets already pass and are border-defined.
    // Their appearance must not move — except the two selected styles, whose
    // border was 0.0 px (selection drawn by a 1.35-1.60:1 wash alone) until
    // D-30 gave them a 3 px token border; the rule that keeps them
    // distinguishable lives in `selected_cards_are_distinguishable_...`.
    for p in presets().into_iter().filter(|p| p.high_contrast) {
        let t = snora_theme(&p.tokens);
        let ep = t.extended_palette();
        assert_eq!(
            fill(&panel_style(&t)),
            ep.background.weak.color,
            "{} panel",
            p.name
        );
        assert_eq!(panel_style(&t).border.width, 1.0, "{} panel border", p.name);
        assert_eq!(
            fill(&chip_style(&t)),
            ep.background.strong.color,
            "{} chip",
            p.name
        );
        assert_eq!(chip_style(&t).border.width, 0.0, "{} chip border", p.name);
        assert_eq!(card_style(&t).border.width, 1.5, "{} card border", p.name);
        assert_eq!(
            card_selected_style(&t).border.width,
            3.0,
            "{} selected card border",
            p.name
        );
        assert_eq!(
            card_parent_selected_style(&t).border.width,
            3.0,
            "{} parent border",
            p.name
        );
    }
}

// ── D-21 contract tests (task 036). The friendly-error banner's fill and
// text, pinned the same way the D-13 tests above pin the muted-surface
// walk — a parallel walk rather than an entry in `muted_surfaces()` itself,
// because the banner's real foreground is `warning_text`, not `muted()`:
// adding it to that array would check the wrong pairing (and fail, since
// `text_muted` carries no guarantee against a `warning` fill). ────────────

#[test]
fn banner_text_meets_aa_on_its_own_fill_in_all_presets() {
    // Both of the banner's text roles — the message text and any muted text
    // on it (`shell::view`'s `feedback_banner`, detail/technical_detail) —
    // share `banner_text`, the one snora foreground guaranteed against
    // `warning` (see `banner_text`'s own doc comment for why there is no
    // second, dimmer role here the way `text_muted` is one elsewhere).
    // Checking it once below therefore covers both call sites.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let fill = fill(&banner_style(&t));
        let r = ratio(banner_text(&t), fill);
        if r < 4.5 {
            failures.push(format!("{} {r:.2}:1", p.name));
        }
    }
    assert!(
        failures.is_empty(),
        "banner text below AA 4.5:1: {failures:?}"
    );
    // Discriminates against the pre-fix pairing: `ep.background.base.text`
    // on `ep.warning.weak.color` measured 1.25–2.54:1 in every preset
    // (task 036 §2), and `theme::muted` on the same fill measured
    // 1.05–2.36:1 for the detail/technical_detail roles.
}

#[test]
fn banner_fill_and_text_come_from_their_snora_tokens_in_all_presets() {
    // Unlike `light_and_dark_muted_surfaces_fill_with_their_snora_tokens`,
    // this covers all four presets: the banner's high-contrast pairing
    // failed too (1.94 / 1.25:1), so high contrast is not left on its old
    // iced-derived slot the way the other muted surfaces are.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        assert_eq!(
            fill(&banner_style(&t)),
            to_iced_color(p.tokens.palette.warning),
            "{} banner fill",
            p.name
        );
        assert_eq!(
            banner_text(&t),
            to_iced_color(p.tokens.palette.warning_text),
            "{} banner text",
            p.name
        );
    }
}

// ── D-21 round 2 (task 036, F1/F2). Round 1's own test asserted the roles
// it touched while the surface still failed elsewhere — the review's own
// diagnosis. These two walk every exposed colour `banner_style`'s users can
// draw (the button label role and the cursor-ring role this round adds),
// plus a census of every call site, so a sixth user cannot go unchecked the
// way the first five already did once. ──────────────────────────────────

/// Every `.style(theme::banner_style)` site, recorded 2026-11-04 (task 036
/// round 2). `theme::banner_style` (qualified) appears nowhere in this
/// crate except as a real call site — not in a doc comment, not in
/// `theme.rs`'s own unqualified definition — so counting it is the same
/// "table goes stale, that is the alarm" shape `app/control_census.rs`
/// already uses for its own needles. On failure: read the new or changed
/// site, confirm every colour it draws is `banner_text`/
/// `banner_text_button`/`banner_cursor_style` (or bare inheritance of the
/// container's own `text_color`), then update this table — do not loosen
/// the needle or drop a row to make this pass.
const BANNER_STYLE_SITES: &[(&str, usize)] = &[
    ("shell/view.rs", 1),
    ("screens/routes/rule_editor.rs", 1),
    ("screens/test_rule.rs", 2),
    ("screens/trace.rs", 1),
];

#[test]
fn every_banner_style_site_is_recorded_and_the_census_catches_a_new_one() {
    // `theme.rs` (the unqualified definition) and this file itself (which
    // names the qualified form in prose, including right here) are not
    // call sites and are excluded from the walk for that reason — not to
    // narrow the net, but because they are the one place the string is
    // expected to appear without being a usage.
    let files: std::collections::BTreeMap<String, String> =
        crate::app::tests_mk023::all_source_files()
            .into_iter()
            .filter(|(path, _)| path != "theme.rs" && path != "theme/tests.rs")
            .collect();

    let mut mismatches = Vec::new();
    for &(path, expected) in BANNER_STYLE_SITES {
        match files.get(path) {
            Some(contents) => {
                let actual = contents.matches("theme::banner_style").count();
                if actual != expected {
                    mismatches.push(format!("{path}: recorded {expected}, counted {actual}"));
                }
            }
            None => mismatches.push(format!("{path}: recorded but no longer exists")),
        }
    }

    let recorded: std::collections::BTreeSet<&str> =
        BANNER_STYLE_SITES.iter().map(|&(p, _)| p).collect();
    for (path, contents) in &files {
        if !recorded.contains(path.as_str()) && contents.contains("theme::banner_style") {
            mismatches.push(format!("{path}: new banner_style user, not in the census"));
        }
    }

    assert!(
        mismatches.is_empty(),
        "the banner_style census in theme/tests.rs is stale: {mismatches:#?}"
    );
}

#[test]
fn banner_text_button_meets_aa_in_every_status_and_every_preset() {
    // F1a: "Show/Hide details" and "✕" (`shell/view.rs`'s error branch) used
    // `iced::widget::button::text`, which paints `ep.background.base.text` —
    // a button's label is not reached by a container's `text_color`, so
    // round 1's fix to `banner_style` never reached these. All three
    // non-disabled statuses are checked, not only Active: `button::text`'s
    // own stock shape dims Hovered by alpha, which this function
    // deliberately does not do (see its own doc comment — a measured 4.09:1
    // on Light is why), and this test is what keeps a future edit from
    // quietly reintroducing that dimming.
    use iced::widget::button::Status;

    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let fill = fill(&banner_style(&t));
        for status in [Status::Active, Status::Hovered, Status::Pressed] {
            let r = ratio(banner_text_button(&t, status).text_color, fill);
            if r < 4.5 {
                failures.push(format!("{} {status:?} {r:.2}:1", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "banner button label below AA 4.5:1: {failures:?}"
    );
    // Discriminates against the pre-fix role: `ep.background.base.text` on
    // `warning` measures 1.25–2.54:1 (the same numbers D-21's own §2 table
    // names for the message text, because it was the same slot).
}

#[test]
fn banner_cursor_ring_meets_non_text_contrast_in_all_presets() {
    // F2: `cursor_style`'s primary-coloured border measures 1.13–2.33:1 on
    // this fill — below the WCAG 1.4.11 non-text floor (3:1). The banner's
    // three controls (`DetailsToggle`, `Action`, `Dismiss`) each take
    // `banner_cursor_style` instead (`shell/view.rs`'s `feedback_banner_
    // cursor_wrap` call sites), which reuses the already-AA-guaranteed
    // `banner_text` as the ring colour — comfortably above the lower,
    // non-text floor this check uses.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let fill = fill(&banner_style(&t));
        let r = ratio(banner_cursor_style(&t).border.color, fill);
        if r < 3.0 {
            failures.push(format!("{} {r:.2}:1", p.name));
        }
    }
    assert!(
        failures.is_empty(),
        "banner cursor ring below non-text 3:1: {failures:?}"
    );
}

#[test]
fn both_cursor_styles_paint_a_visible_opaque_ring_in_all_presets() {
    // D-29: `cursor_style` borrowed `card_selected_style`'s border, whose
    // high-contrast branch is `Border::default()` — width 0, nothing
    // painted — so the keyboard cursor was invisible in both HC presets,
    // application-wide. MK-023's own "every region's indicator is rendered"
    // test asserted that in the model only; this asserts it is *visible*,
    // in every preset, for every cursor treatment the application has.
    // `cursor_style` is drawn on the page, `surface`, `surface_raised` or
    // `chip_style`'s fill;
    // `banner_cursor_style` on the banner's own fill.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let grounds = [
            ("page", page_of(&t)),
            ("surface", to_iced_color(p.tokens.palette.surface)),
            (
                "surface_raised",
                to_iced_color(p.tokens.palette.surface_raised),
            ),
            // The undo / notice banners (`shell/view.rs`) draw it on this.
            ("chip", fill(&chip_style(&t))),
        ];
        let banner_fill = fill(&banner_style(&t));
        type Case<'a> = (&'a str, Border, Vec<(&'a str, Color)>);
        let cases: [Case; 2] = [
            ("cursor_style", cursor_style(&t).border, grounds.to_vec()),
            (
                "banner_cursor_style",
                banner_cursor_style(&t).border,
                vec![("banner fill", banner_fill)],
            ),
        ];
        for (style, border, grounds) in cases {
            if border.width < 1.0 {
                failures.push(format!("{} {style} width {}", p.name, border.width));
            }
            if border.color.a < 1.0 {
                failures.push(format!("{} {style} alpha {}", p.name, border.color.a));
            }
            for (ground, bg) in grounds {
                let r = ratio(border.color, bg);
                if r < 3.0 {
                    failures.push(format!("{} {style} on {ground} {r:.2}:1", p.name));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "keyboard cursor ring not visible (width/opacity/3:1 non-text): {failures:?}"
    );
}

#[test]
fn selected_cards_are_distinguishable_from_unselected_in_all_presets() {
    // D-30: in both HC presets the selected card carried its state by a
    // 1.35-1.60:1 fill wash and *lost* its border (1.5 -> 0.0 px) — below
    // WCAG 1.4.11's 3:1 for identifying a component's state, and the
    // inverse of emphasis. MK-028's non-colour rule, encoded: against the
    // unselected `card_style` a selected card must differ by EITHER fill
    // (>= 3:1) OR by a border at least 1 px wider whose colour clears 3:1
    // against the selected card's own fill. Light/Dark pass by the border;
    // this is what HC failed. A translucent selected fill is composited over
    // the ground it is drawn on — the sidebar's `panel_style` (where the
    // selected rows live) and the page (dialogs, mode picker) — and the
    // rule must hold on both.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let unselected = card_style(&t);
        let unselected_fill = fill(&unselected);
        for (ground_name, ground) in [
            ("page", page_of(&t)),
            ("panel", over(fill(&panel_style(&t)), page_of(&t))),
        ] {
            for (name, style) in [
                ("card_selected_style", card_selected_style(&t)),
                ("card_parent_selected_style", card_parent_selected_style(&t)),
            ] {
                let selected_fill = over(fill(&style), ground);
                let fill_ratio = ratio(selected_fill, unselected_fill);
                let wider = style.border.width - unselected.border.width;
                let border_ratio = ratio(style.border.color, selected_fill);
                let by_fill = fill_ratio >= 3.0;
                let by_border = wider >= 1.0 && border_ratio >= 3.0;
                if !(by_fill || by_border) {
                    failures.push(format!(
                        "{} {name} on {ground_name}: fill {fill_ratio:.2}:1, border {wider:+}px at {border_ratio:.2}:1",
                        p.name
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "selected card not distinguishable from unselected (fill >=3:1 or border >=+1px at >=3:1): {failures:#?}"
    );
}

// ── D-15 contract tests (task 023). text_input's colour roles, pinned so a
// later change cannot silently reintroduce an unguaranteed colour. ──────────

use iced::widget::text_input::{self, Status};

#[test]
fn text_input_placeholder_meets_aa_in_all_presets() {
    // Active, Hovered and Focused all use the same placeholder colour.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let base = page_of(&t);
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Focused { is_hovered: false },
        ] {
            let r = ratio(text_input_style(&t, status).placeholder, base);
            if r < 4.5 {
                failures.push(format!("{} {status:?} {r:.2}:1", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "placeholder below AA 4.5:1: {failures:?}"
    );
    // Discriminates against the pre-fix value: stock `secondary.base` measures
    // 1.00–1.09 against `background.base` in every preset (task 023 §3).
}

#[test]
fn text_input_disabled_value_and_placeholder_meet_aa_in_all_presets() {
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let weak = t.extended_palette().background.weak.color;
        let style = text_input_style(&t, Status::Disabled);
        for (role, colour) in [("value", style.value), ("placeholder", style.placeholder)] {
            let r = ratio(colour, weak);
            if r < 4.5 {
                failures.push(format!("{} disabled {role} {r:.2}:1", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "disabled text below AA 4.5:1: {failures:?}"
    );
    // Discriminates: stock disabled `value` (= active placeholder) measures
    // 1.02–1.35 against `background.weak`; stock disabled `placeholder`
    // (`background.strongest`) measures 1.14–1.46 (task 023 §3).
}

#[test]
fn text_input_borders_meet_non_text_contrast_in_all_presets() {
    // Active's border sits on `background.base`; Disabled's sits on
    // `background.weak` and is not the same token (see `text_input_style`'s
    // doc comment — `border_token` alone does not clear 3:1 there).
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let base = page_of(&t);
        let weak = t.extended_palette().background.weak.color;
        let active = ratio(text_input_style(&t, Status::Active).border.color, base);
        let disabled = ratio(text_input_style(&t, Status::Disabled).border.color, weak);
        if active < 3.0 {
            failures.push(format!("{} active border {active:.2}:1", p.name));
        }
        if disabled < 3.0 {
            failures.push(format!("{} disabled border {disabled:.2}:1", p.name));
        }
    }
    assert!(failures.is_empty(), "border below 3:1: {failures:?}");
    // Discriminates: stock border (`background.strong`) measures 1.54–1.58
    // against `background.base` in every preset (task 023 §3).
}

#[test]
fn text_input_focus_ring_stays_above_non_text_contrast() {
    // Pin: already passes today (10.00–17.70); not touched by the fix. Assert
    // it so a future change cannot quietly take it away.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let base = page_of(&t);
        let r = ratio(
            text_input_style(&t, Status::Focused { is_hovered: false })
                .border
                .color,
            base,
        );
        assert!(r >= 3.0, "{}: focus ring {r:.2}:1, below 3:1", p.name);
    }
}

#[test]
fn focused_text_input_is_distinguishable_from_resting_in_all_presets() {
    // D-36. Two guards exist on purpose: `text_input_focus_ring_stays_above_
    // non_text_contrast` measures the focus ring against the PAGE, and it holds
    // in every preset — but a ring can clear the page and still vanish against
    // the border beside it, which is what the eye compares. Text inputs take
    // no region cursor, so their focus indication is this border alone. Rule
    // (MK-028's non-colour rule, the shape of D-30's guard): against the
    // resting (Active) border, focus must differ by EITHER a colour clearing
    // 3:1 OR a border at least 1 px wider. Before the fix focus was a hue
    // change only — 3.74 / 2.63 / 1.40 / 1.19:1 with width +0.0 — and passed
    // the colour clause in Light alone.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let resting = text_input_style(&t, Status::Active).border;
        let focused = text_input_style(&t, Status::Focused { is_hovered: false }).border;
        let by_colour = ratio(focused.color, resting.color) >= 3.0;
        let by_width = focused.width - resting.width >= 1.0;
        if !(by_colour || by_width) {
            failures.push(format!(
                "{}: colour {:.2}:1, width {:+}px",
                p.name,
                ratio(focused.color, resting.color),
                focused.width - resting.width
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "focused text input not distinguishable from resting (colour >=3:1 or +1px): {failures:#?}"
    );
}

#[test]
fn text_input_style_starts_from_iced_default() {
    // Task 023 §4.1 / acceptance criterion 2: every untouched role (icon,
    // selection, hover/focus border, active/hovered/focused background) must
    // still equal what `text_input::default` produces, so M8's Pass B
    // evidence (stock controls follow the palette) stays valid.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        for status in [
            Status::Active,
            Status::Hovered,
            Status::Focused { is_hovered: false },
            Status::Disabled,
        ] {
            let base = text_input::default(&t, status);
            let ours = text_input_style(&t, status);
            assert_eq!(
                ours.background, base.background,
                "{} {status:?} background",
                p.name
            );
            assert_eq!(ours.icon, base.icon, "{} {status:?} icon", p.name);
            assert_eq!(
                ours.selection, base.selection,
                "{} {status:?} selection",
                p.name
            );
        }
        // The Hover border is untouched (not in the failing set).
        let hover_base = text_input::default(&t, Status::Hovered).border;
        let hover_ours = text_input_style(&t, Status::Hovered).border;
        assert_eq!(hover_ours, hover_base, "{} hover border", p.name);
        // The focus border keeps iced's colour and radius; since D-36 it is
        // 2 px wide (the width cue) — see
        // `focused_text_input_is_distinguishable_from_resting_in_all_presets`.
        let focus_base = text_input::default(&t, Status::Focused { is_hovered: false }).border;
        let focus_ours = text_input_style(&t, Status::Focused { is_hovered: false }).border;
        assert_eq!(
            focus_ours.color, focus_base.color,
            "{} focus colour",
            p.name
        );
        assert_eq!(
            focus_ours.radius, focus_base.radius,
            "{} focus radius",
            p.name
        );
        assert_eq!(focus_ours.width, 2.0, "{} focus width", p.name);
    }
}

// ── D-98 (task 112): the region cursor on a text input ───────────────────────
//
// The focused ring is already `primary.strong`, so hue cannot carry "the region cursor
// is here" on top of "this widget has focus". Width does: resting 1 px, focused 2 px
// (D-36), region cursor 3 px, the status's own colour untouched.

fn text_input_statuses() -> [Status; 5] {
    [
        Status::Active,
        Status::Hovered,
        Status::Focused { is_hovered: false },
        Status::Focused { is_hovered: true },
        Status::Disabled,
    ]
}

#[test]
fn without_the_cursor_text_input_cursor_style_is_text_input_style_exactly() {
    for p in presets() {
        let t = snora_theme(&p.tokens);
        for status in text_input_statuses() {
            assert_eq!(
                text_input_cursor_style(false)(&t, status),
                text_input_style(&t, status),
                "{} {status:?}: the cursor off must change nothing",
                p.name
            );
        }
    }
}

#[test]
fn the_cursor_changes_the_border_width_and_nothing_else() {
    for p in presets() {
        let t = snora_theme(&p.tokens);
        for status in text_input_statuses() {
            let without = text_input_style(&t, status);
            let with = text_input_cursor_style(true)(&t, status);
            assert_eq!(
                with.border.width, TEXT_INPUT_CURSOR_WIDTH,
                "{} {status:?}",
                p.name
            );
            assert_eq!(
                with.border.color, without.border.color,
                "{} {status:?}: no new colour",
                p.name
            );
            let mut normalised = with;
            normalised.border.width = without.border.width;
            assert_eq!(
                normalised, without,
                "{} {status:?}: only the width differs",
                p.name
            );
        }
    }
}

#[test]
fn the_region_cursor_on_a_text_input_is_distinguishable_in_all_presets() {
    // The project's own rule (MK-028's non-colour rule): against each state the
    // cursor must be told from, colour >= 3:1 OR a border at least 1 px wider.
    // Measured in all four presets and printed (`--nocapture`).
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let cases = [
            (
                "cursor on a field without native focus, against a field at rest",
                text_input_cursor_style(true)(&t, Status::Active),
                text_input_style(&t, Status::Active),
            ),
            (
                "cursor on a focused field, against the focused field without it",
                text_input_cursor_style(true)(&t, Status::Focused { is_hovered: false }),
                text_input_style(&t, Status::Focused { is_hovered: false }),
            ),
            (
                "cursor on a field without native focus, against a focused field without it",
                text_input_cursor_style(true)(&t, Status::Active),
                text_input_style(&t, Status::Focused { is_hovered: false }),
            ),
        ];
        for (what, seen, other) in cases {
            let (a, b) = (seen.border, other.border);
            let by_colour = ratio(a.color, b.color) >= 3.0;
            let by_width = a.width - b.width >= 1.0;
            println!(
                "{}: {what}: colour {:.2}:1, width {:+}px -> {}",
                p.name,
                ratio(a.color, b.color),
                a.width - b.width,
                if by_colour || by_width { "ok" } else { "FAIL" }
            );
            if !(by_colour || by_width) {
                failures.push(format!("{}: {what}", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the region cursor is not visible: {failures:#?}"
    );
}

// ── D-90 (task 112): a pick_list border takes no `primary` ─────────────────
//
// iced's stock `pick_list::default` paints Hovered and Opened with
// `primary.strong`, the region cursor's colour, on a control the region cursor is
// not on. Task 092 measured it: 312 pixels going (206,206,206) -> (4,0,180).

use iced::widget::pick_list::{self, Status as PickStatus};

/// Every `pick_list` status. The `match` has no wildcard, so a status a future
/// iced adds stops this file compiling until it is listed here and in the style.
fn pick_list_statuses() -> [PickStatus; 4] {
    fn exhaustive(s: PickStatus) {
        match s {
            PickStatus::Active | PickStatus::Hovered | PickStatus::Opened { .. } => {}
        }
    }
    exhaustive(PickStatus::Active);
    [
        PickStatus::Active,
        PickStatus::Hovered,
        PickStatus::Opened { is_hovered: false },
        PickStatus::Opened { is_hovered: true },
    ]
}

#[test]
fn the_stock_pick_list_does_paint_primary_on_hover_so_the_test_below_can_fail() {
    // The control for the tests that follow: if the stock style did not do this,
    // "no shade of primary" would pass whatever the style did.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let stock = pick_list::default(&t, PickStatus::Hovered).border.color;
        assert_eq!(
            stock,
            t.extended_palette().primary.strong.color,
            "{}: iced's hovered pick_list border is primary.strong (D-90)",
            p.name
        );
    }
}

#[test]
fn a_pick_list_border_is_no_shade_of_primary_in_any_preset_and_status() {
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let primary = &t.extended_palette().primary;
        let shades = [
            ("weak", primary.weak.color),
            ("base", primary.base.color),
            ("strong", primary.strong.color),
        ];
        for status in pick_list_statuses() {
            let border = cycler_pick_list_style(&t, status).border.color;
            for (name, shade) in shades {
                assert_ne!(
                    border, shade,
                    "{} {status:?}: the border is primary.{name}, the region cursor's colour",
                    p.name
                );
            }
        }
    }
}

#[test]
fn a_hovered_or_open_pick_list_is_distinguishable_from_resting_in_all_presets() {
    // MK-028's non-colour rule, the shape of D-36's: colour >= 3:1 OR a border at
    // least 1 px wider. No new colour, so it is carried by width.
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let resting = cycler_pick_list_style(&t, PickStatus::Active).border;
        for status in pick_list_statuses().into_iter().skip(1) {
            let seen = cycler_pick_list_style(&t, status).border;
            let by_colour = ratio(seen.color, resting.color) >= 3.0;
            let by_width = seen.width - resting.width >= 1.0;
            if !(by_colour || by_width) {
                failures.push(format!(
                    "{} {status:?}: colour {:.2}:1, width {:+}px",
                    p.name,
                    ratio(seen.color, resting.color),
                    seen.width - resting.width
                ));
            }
            println!(
                "{} {status:?}: colour {:.2}:1 against resting, width {:+}px",
                p.name,
                ratio(seen.color, resting.color),
                seen.width - resting.width
            );
        }
    }
    assert!(
        failures.is_empty(),
        "hover not visible without primary (colour >=3:1 or +1px): {failures:#?}"
    );
}

#[test]
fn the_pick_list_style_starts_from_iced_default() {
    // Every role this style does not touch still equals `pick_list::default`
    // (the same promise `text_input_style_starts_from_iced_default` makes), so
    // stock controls keep following the palette.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        for status in pick_list_statuses() {
            let base = pick_list::default(&t, status);
            let ours = cycler_pick_list_style(&t, status);
            assert_eq!(
                ours.text_color, base.text_color,
                "{} {status:?} text",
                p.name
            );
            assert_eq!(
                ours.background, base.background,
                "{} {status:?} fill",
                p.name
            );
            assert_eq!(
                ours.placeholder_color, base.placeholder_color,
                "{} {status:?} placeholder",
                p.name
            );
            assert_eq!(
                ours.handle_color, base.handle_color,
                "{} {status:?} handle",
                p.name
            );
            assert_eq!(
                ours.border.radius, base.border.radius,
                "{} {status:?} radius",
                p.name
            );
        }
        // Resting is wholly stock; hovered/open keep the resting colour.
        assert_eq!(
            cycler_pick_list_style(&t, PickStatus::Active),
            pick_list::default(&t, PickStatus::Active),
            "{}: the resting style is the stock one",
            p.name
        );
        let resting = pick_list::default(&t, PickStatus::Active).border;
        for status in pick_list_statuses().into_iter().skip(1) {
            let seen = cycler_pick_list_style(&t, status).border;
            assert_eq!(
                seen.color, resting.color,
                "{} {status:?}: resting colour",
                p.name
            );
            assert_eq!(
                seen.width,
                resting.width + 1.0,
                "{} {status:?}: +1 px",
                p.name
            );
        }
    }
}

// ── D-68 (task 075): text on a filled control ─────────────────────────────
//
// §7.1's `muted_surfaces` is five *container* styles, so it could not see the
// one place muted text had been put on a saturated fill: the shortcut on the
// Undo and Redo buttons, `theme::muted` on the primary fill, 1.36:1. A button
// fill is not a container. This is the sibling fixture: each entry is a piece
// of text drawn on a filled control, and the control's own style supplies the
// fill, in every state it can be seen in.

use iced::widget::button::{self, Status as ButtonStatus};

/// The states a filled button is drawn in while it can carry its text.
const BUTTON_STATES: [(&str, ButtonStatus); 3] = [
    ("active", ButtonStatus::Active),
    ("hovered", ButtonStatus::Hovered),
    ("pressed", ButtonStatus::Pressed),
];

/// Every colour of text drawn on a filled control, with the control's style.
/// Add a line here when text is put on a filled button or chip.
fn filled_control_text(
    t: &Theme,
) -> Vec<(
    &'static str,
    Color,
    &'static str,
    ButtonStatus,
    button::Style,
)> {
    let mut rows = Vec::new();
    for (state, status) in BUTTON_STATES {
        // The Undo button and the Redo button share the pairing: the shortcut
        // beside the label, on the default (primary) button.
        for name in ["undo button shortcut", "redo button shortcut"] {
            rows.push((
                name,
                on_primary(t),
                state,
                status,
                button::primary(t, status),
            ));
        }
    }
    rows
}

fn button_fill(style: &button::Style) -> Color {
    match style.background {
        Some(Background::Color(c)) => c,
        other => panic!("expected a solid button fill, got {other:?}"),
    }
}

#[test]
fn text_on_a_filled_control_meets_aa_in_all_presets_and_states() {
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let page = page_of(&t);
        // An empty fixture would pass every assertion below, saying nothing.
        let rows = filled_control_text(&t);
        assert!(
            rows.len() >= 6,
            "the fixture lists the Undo and Redo shortcuts in three states"
        );
        for (name, text, state, _, style) in rows {
            let r = ratio(text, over(button_fill(&style), page));
            println!("{} {name} ({state}): {r:.2}:1", p.name);
            if r < 4.5 {
                failures.push(format!("{} {name} {state} {r:.2}:1", p.name));
            }
        }
    }
    assert!(failures.is_empty(), "below AA 4.5:1: {failures:?}");
}

#[test]
fn the_shortcut_is_the_colour_the_buttons_label_is_drawn_in() {
    // Task 036's rule: one guaranteed colour, reused, never dimmed.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        assert_eq!(
            on_primary(&t),
            button::primary(&t, ButtonStatus::Active).text_color,
            "{}: the shortcut and the label share a colour",
            p.name
        );
    }
}

#[test]
fn the_fixture_would_have_seen_the_old_pairing() {
    // The defect, pinned as a number so the fixture is known to be able to
    // fail: muted text on the primary fill is nowhere near AA in any preset.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let page = page_of(&t);
        let fill = over(
            button_fill(&button::primary(&t, ButtonStatus::Active)),
            page,
        );
        let r = ratio(muted(&t), fill);
        println!(
            "{} muted on the primary fill: {r:.2}:1 (the D-68 defect)",
            p.name
        );
        assert!(
            r < 4.5,
            "{}: {r:.2}:1 — if muted now passes, this fixture's premise is gone",
            p.name
        );
    }
}

// ── D-74 (task 081): a control's edge against its page ────────────────────
//
// Two fixtures measure text (`muted_surfaces` on a container surface,
// `filled_control_text` on a control's fill). Neither measures the **edge of
// a control against the page it sits on**, which WCAG 1.4.11 asks 3:1 of. The
// unpinned pin toggle was the case: its fill `#F4F6F8` on the Dashboard's
// white page is 1.08:1, so only its emoji was visible. This is the third
// sibling: each entry is a control whose boundary is what makes it a control,
// with its own style supplying fill and border, in every state it is seen in.

/// The page a Dashboard row control sits on. The row cards beside the toggle
/// (`card_style`) stand on the same page, so they are listed as the standard
/// the toggle is held to: "take theirs rather than inventing".
fn control_edges(t: &Theme) -> Vec<(&'static str, ButtonStatus, Color, Color)> {
    // (name, state, edge colour, fill). A control is bounded if its edge OR
    // its fill clears 3:1 against the page; the test takes the larger.
    let mut rows = Vec::new();
    for (_, status) in BUTTON_STATES {
        let s = pin_toggle_style(false)(t, status);
        rows.push((
            "unpinned pin toggle",
            status,
            s.border.color,
            button_fill(&s),
        ));
    }
    rows
}

#[test]
fn a_control_edge_meets_3_to_1_against_its_page_in_all_presets_and_states() {
    let mut failures = Vec::new();
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let page = page_of(&t);
        let rows = control_edges(&t);
        assert!(
            rows.len() >= 3,
            "the fixture lists the toggle in three states"
        );
        for (name, status, edge, fill) in rows {
            let r_edge = ratio(edge, page);
            let r_fill = ratio(over(fill, page), page);
            let seen = r_edge.max(r_fill);
            println!(
                "{} {name} ({status:?}): edge {r_edge:.2}:1, fill {r_fill:.2}:1",
                p.name
            );
            if seen < 3.0 {
                failures.push(format!("{} {name} {status:?} {seen:.2}:1", p.name));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "below 3:1 against the page: {failures:?}"
    );
}

#[test]
fn the_unpinned_edge_is_the_row_cards_own_border() {
    // "No new colour": the toggle's edge is `card_style`'s border, token for
    // token and width for width, in every preset.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let card = card_style(&t).border;
        let toggle = pin_toggle_style(false)(&t, ButtonStatus::Active).border;
        assert_eq!(toggle.color, card.color, "{} colour", p.name);
        if !p.high_contrast {
            assert_eq!(toggle.width, card.width, "{} width", p.name);
        }
    }
}

#[test]
fn the_fixture_would_have_seen_the_old_unpinned_button() {
    // The defect pinned as a number: the secondary fill alone, no border, is
    // nowhere near 3:1 against the page in the Light preset.
    let p = &presets()[0];
    let t = snora_theme(&p.tokens);
    let page = page_of(&t);
    let old = button::secondary(&t, ButtonStatus::Active);
    let r = ratio(over(button_fill(&old), page), page);
    println!(
        "{} the secondary fill on the page: {r:.2}:1 (the D-74 defect)",
        p.name
    );
    assert!(
        r < 3.0 && old.border.width == 0.0,
        "{r:.2}:1 — if the bare secondary button now passes, the premise is gone"
    );
}

#[test]
fn the_pinned_and_unpinned_toggles_differ_in_fill_and_edge_in_every_state() {
    // Y1 (task 080 review): both states drawn `button::secondary`. Each state
    // of each preset must tell the two apart in both what fills and what
    // bounds the button, not just one of them.
    for p in presets() {
        let t = snora_theme(&p.tokens);
        for (state, status) in BUTTON_STATES {
            let on = pin_toggle_style(true)(&t, status);
            let off = pin_toggle_style(false)(&t, status);
            assert_ne!(on.background, off.background, "{} {state}: fill", p.name);
            assert_ne!(on.border, off.border, "{} {state}: edge", p.name);
        }
    }
}

// ── The note strip takes the cards' radius (task 077, D-70) ─────────────────

#[test]
fn the_note_strip_is_the_chips_colours_in_the_cards_corners() {
    for p in presets() {
        let t = snora_theme(&p.tokens);
        let (strip, chip, card) = (strip_style(&t), chip_style(&t), card_style(&t));
        // The radius is the card's, in every preset, and not the pill's.
        assert_eq!(
            strip.border.radius, card.border.radius,
            "{}: the strip's corners are the cards'",
            p.name
        );
        assert_ne!(
            strip.border.radius, chip.border.radius,
            "{}: not the chip's pill",
            p.name
        );
        // Nothing else changed: fill, text, border colour and width, shadow.
        assert_eq!(strip.background, chip.background, "{}: fill", p.name);
        assert_eq!(strip.text_color, chip.text_color, "{}: text", p.name);
        assert_eq!(strip.border.color, chip.border.color, "{}: edge", p.name);
        assert_eq!(strip.border.width, chip.border.width, "{}: width", p.name);
        assert_eq!(strip.shadow, chip.shadow, "{}: shadow", p.name);
    }
}
