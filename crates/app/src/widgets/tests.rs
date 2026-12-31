/// D-14: severity glyphs have one source, `apimokka_model::Severity::glyph`.
/// These fail if a second table is reintroduced in the widgets module or the
/// validation drawer calls one.
#[test]
fn no_second_severity_glyph_source() {
    let widgets = include_str!("mod.rs");
    let drawer = include_str!("../shell/bottom_drawer.rs");
    assert!(
        !widgets.contains("fn severity_glyph"),
        "widgets::severity_glyph returned; severity glyphs must come from Severity::glyph()"
    );
    assert!(
        !drawer.contains("severity_glyph("),
        "bottom_drawer calls a severity_glyph helper; use Severity::glyph()"
    );
}

/// D-90 (task 112): `widgets::cycler_pick_list` is the only place a `pick_list` is
/// built. A style test cannot see a call site that never calls the style (five sites,
/// zero styles was the defect), so this scans every source file for a `pick_list(`
/// call; a sixth picker built directly is a failure here, not a quiet stock border.
/// Kept as a test, not a lint: it needs no tooling, and runs wherever the tests do.
#[test]
fn no_pick_list_is_built_outside_the_constructor() {
    let mut offenders = Vec::new();
    for (path, contents) in crate::app::tests_mk023::all_source_files() {
        // The constructor itself, and this file (which holds the needle in quotes).
        if path == "widgets/mod.rs" || path == "widgets/tests.rs" {
            continue;
        }
        for (n, line) in contents.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            // `pick_list(` as a call, not as the tail of another name (`cycler_pick_list(`).
            let mut from = 0;
            while let Some(at) = line[from..].find("pick_list(") {
                let at = from + at;
                let before = line[..at].chars().last();
                if !before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    offenders.push(format!("{path}:{}", n + 1));
                }
                from = at + 1;
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "a pick_list is built outside widgets::cycler_pick_list (no D-90 border): {offenders:?}"
    );
}

#[test]
fn the_pick_list_scan_sees_the_five_constructor_calls() {
    // The control: the scan above would pass on an empty tree. The five call sites
    // are the ones D-90's row counts; they must still be found, by the constructor.
    let n: usize = crate::app::tests_mk023::all_source_files()
        .iter()
        .filter(|(path, _)| path != "widgets/mod.rs" && path != "widgets/tests.rs")
        .map(|(_, contents)| contents.matches("widgets::cycler_pick_list(").count())
        .sum();
    assert_eq!(
        n, 5,
        "settings, rule-set Strategy, and the editor's three operator pickers"
    );
}

#[test]
fn the_constructor_applies_the_border_style_and_the_handle() {
    // A textual pin, and labelled as one: no test can read a widget's style back out
    // of it, so this only checks the constructor's own body names both.
    let src = include_str!("mod.rs");
    let at = src
        .find("pub fn cycler_pick_list")
        .expect("the constructor exists");
    let body = &src[at..src[at..].find("\n}\n").map_or(src.len(), |e| at + e)];
    assert!(
        body.contains(".style(theme::cycler_pick_list_style)"),
        "{body}"
    );
    assert!(body.contains(".handle(theme::cycler_handle())"), "{body}");
}

/// D-100 (task 114): the sentences in `widgets::cycler_pick_list`'s doc comment about the
/// open menu are true of **this iced** because `iced::overlay::menu::Style` has exactly one
/// highlighted pair (`selected_text_color`, `selected_background`), so the list cannot mark
/// the current option apart from the one the pointer is over. The thing that would make them
/// false is upstream growing a way to do that. This destructures the style with **all six
/// fields and no `..`**: a seventh field stops the build and sends somebody back to that
/// comment (the no-`_`-arm device of `cycler_pick_list_style`, and the only kind of test that
/// can guard a sentence about an upstream limit). There is nothing to assert at run time.
#[test]
fn the_open_menu_style_still_has_one_highlight_and_six_fields() {
    use iced::overlay::menu::{Catalog as _, Style};
    let theme = iced::Theme::Light;
    let Style {
        background: _,
        border: _,
        text_color: _,
        selected_text_color: _,
        selected_background: _,
        shadow: _,
    } = theme.style(&<iced::Theme as iced::overlay::menu::Catalog>::default());
}

/// D-80 (task 120): `reserve_width` is as wide and as tall as the larger of its two
/// children whichever one is shown, and only the shown one is in the tree -- the
/// reserve is measured and then forgotten, so nothing that walks the tree (the
/// control census, a selector, a screen reader's walk) can find it.
#[test]
fn reserve_width_measures_both_and_exposes_one() {
    use iced::widget::{container, text};
    use iced::{Element, Length};
    use iced_test::Simulator;
    use iced_test::selector::Candidate;

    let measure = |shown: &'static str, reserve: &'static str| {
        let view: Element<'_, ()> = container(super::reserve_width(text(shown), text(reserve)))
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            iced::Size::new(400.0, 200.0),
            view,
        );
        let (mut texts, mut widths) = (Vec::new(), Vec::new());
        let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
            match c {
                Candidate::Text { content, .. } => texts.push(content.to_owned()),
                Candidate::Container { bounds, .. } => widths.push((bounds.width, bounds.height)),
                _ => {}
            }
            None
        });
        (texts, widths[0])
    };
    let (short_texts, alone) = measure("ab", "ab");
    let (a_texts, a) = measure("ab", "abcdefghij");
    let (b_texts, b) = measure("abcdefghij", "ab");
    assert_eq!(short_texts, ["ab"]);
    assert_eq!(a_texts, ["ab"], "the reserve is not in the tree");
    assert_eq!(
        b_texts,
        ["abcdefghij"],
        "and swapping them swaps what is shown"
    );
    assert!(a.0 > alone.0 + 1.0, "wider than its shown child alone");
    assert!(
        (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01,
        "the same size whichever is shown: {a:?} / {b:?}"
    );
}
