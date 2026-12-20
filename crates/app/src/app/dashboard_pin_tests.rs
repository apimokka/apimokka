//! Task 080 (D-72): the Dashboard's pin is the user's own state. It is seeded
//! from the fixture, shown on every row as a control, flipped by
//! `DashPinToggle`, reachable by keyboard, and named by `Key::DashPinToggle`.

use apimokka_i18n::{Key, Locale};
use apimokka_model::AudienceMode;
use iced::Size;
use iced_test::Simulator;
use iced_test::selector::Candidate;

use super::{App, AppView};
use crate::message::Message;
use crate::regions::{Cursor, Region, dashboard_filtered_workspaces};

fn dashboard() -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(AudienceMode::Expert));
    a.update(Message::GoDashboard);
    assert_eq!(a.view, AppView::Dashboard, "test setup sanity");
    a
}

fn pinned_names(a: &App) -> Vec<String> {
    dashboard_filtered_workspaces(a)
        .into_iter()
        .filter(|ws| ws.pinned)
        .map(|ws| ws.name)
        .collect()
}

fn tab_to(a: &mut App, region: Region) {
    for _ in 0..8 {
        if a.focused_region == Some(region) {
            return;
        }
        a.update(Message::TabPressed);
    }
    panic!("never reached {region:?}");
}

#[test]
fn the_fixtures_pin_is_the_initial_state_and_nothing_else_is() {
    let a = dashboard();
    let fixture: Vec<String> = apimokka_model::mock::recent_workspaces()
        .into_iter()
        .filter(|ws| ws.pinned)
        .map(|ws| ws.name)
        .collect();
    assert_eq!(
        fixture,
        ["shop-api-mock"],
        "the fixture itself is untouched"
    );
    assert_eq!(pinned_names(&a), fixture);
}

#[test]
fn pressing_the_toggle_pins_and_unpins_and_touches_no_other_row() {
    let mut a = dashboard();
    a.update(Message::DashPinToggle("billing-sandbox".into()));
    assert_eq!(pinned_names(&a), ["shop-api-mock", "billing-sandbox"]);
    a.update(Message::DashPinToggle("shop-api-mock".into()));
    assert_eq!(pinned_names(&a), ["billing-sandbox"]);
    a.update(Message::DashPinToggle("billing-sandbox".into()));
    assert!(pinned_names(&a).is_empty());
    a.update(Message::DashPinToggle("shop-api-mock".into()));
    assert_eq!(pinned_names(&a), ["shop-api-mock"], "back to the seed");
}

#[test]
fn the_rows_keep_their_order_when_pinned() {
    let mut a = dashboard();
    let before: Vec<String> = dashboard_filtered_workspaces(&a)
        .into_iter()
        .map(|ws| ws.name)
        .collect();
    a.update(Message::DashPinToggle("qa-edge-cases".into()));
    let after: Vec<String> = dashboard_filtered_workspaces(&a)
        .into_iter()
        .map(|ws| ws.name)
        .collect();
    assert_eq!(before, after, "no grouping, no re-sorting");
}

#[test]
fn a_pin_survives_a_search_that_hides_the_row() {
    let mut a = dashboard();
    a.update(Message::DashPinToggle("qa-edge-cases".into()));
    a.update(Message::DashSearch("shop".into()));
    a.update(Message::DashSearch(String::new()));
    assert!(pinned_names(&a).contains(&"qa-edge-cases".to_owned()));
}

#[test]
fn the_keyboard_reaches_the_toggle_after_the_open_stop_and_enter_presses_it() {
    let mut a = dashboard();
    tab_to(&mut a, Region::DashboardWorkspaces);
    a.update(Message::TabPressed);
    assert_eq!(a.focused_region, Some(Region::DashboardPins));
    assert_eq!(
        a.region_cursor,
        Some(Cursor::WorkspacePin("shop-api-mock".into())),
        "the first row's pin"
    );
    a.update(Message::ArrowDown);
    assert_eq!(
        a.region_cursor,
        Some(Cursor::WorkspacePin("billing-sandbox".into()))
    );
    a.update(Message::EnterPressed);
    assert_eq!(pinned_names(&a), ["shop-api-mock", "billing-sandbox"]);
    // Pressing Enter on a pin never opens the workspace.
    assert_eq!(a.view, AppView::Dashboard);
}

#[test]
fn the_handler_is_not_empty_and_enter_on_the_open_stop_still_opens() {
    let mut a = dashboard();
    let before = a.pinned_workspaces.clone();
    a.update(Message::DashPinToggle("qa-edge-cases".into()));
    assert_ne!(a.pinned_workspaces, before);
    tab_to(&mut a, Region::DashboardWorkspaces);
    a.update(Message::EnterPressed);
    assert_ne!(a.view, AppView::Dashboard, "Open is still Open");
}

/// Every row has a pin control, pinned or not: a pressable thing at each row's
/// right edge, found by clicking it in the live tree.
#[test]
fn every_row_has_a_toggle_and_clicking_it_flips_that_row() {
    let a = dashboard();
    let size = Size::new(1280.0, 720.0);
    let mut ui = Simulator::with_size(iced::Settings::default(), size, a.view());
    let mut glyphs = Vec::new();
    let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            content, bounds, ..
        } = c
            && content == "📌"
        {
            glyphs.push(bounds.center());
        }
        None
    });
    assert_eq!(
        glyphs.len(),
        dashboard_filtered_workspaces(&a).len(),
        "one toggle per row, pinned or not"
    );
    drop(ui);

    let mut live = a;
    for (i, at) in glyphs.iter().enumerate() {
        let name = dashboard_filtered_workspaces(&live)[i].name.clone();
        let was = live.pinned_workspaces.contains(&name);
        let mut ui = Simulator::with_size(iced::Settings::default(), size, live.view());
        ui.point_at(*at);
        let _ = ui.simulate(iced_test::simulator::click());
        let messages: Vec<Message> = ui.into_messages().collect();
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, Message::DashPinToggle(n) if *n == name)),
            "row {i} ({name}): {messages:?}"
        );
        for m in messages {
            live.update(m);
        }
        assert_eq!(live.pinned_workspaces.contains(&name), !was, "row {i}");
    }
}

/// The texts a widget tree draws, in order.
fn texts_of(element: iced::Element<'static, Message>) -> Vec<String> {
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(400.0, 200.0), element);
    let mut texts = Vec::new();
    let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
        if let Candidate::Text { content, .. } = c {
            texts.push(content.to_owned());
        }
        None
    });
    texts
}

#[test]
fn the_label_is_the_keys_text_in_both_locales() {
    // D-73: the label names what *pressing* will do, so it depends on the
    // row's state: an unpinned row says "Pin", a pinned row says "Unpin".
    let table = [
        (Locale::En, "Pin workspace", "Unpin workspace"),
        (Locale::Ja, "ピン留めする", "ピン留めを外す"),
    ];
    for (locale, pin, unpin) in table {
        let mut a = dashboard();
        a.update(Message::ChangeLocale(locale));
        assert_eq!(a.t(Key::DashPinToggle), pin);
        assert_eq!(a.t(Key::DashUnpinToggle), unpin);
        for (pinned, label) in [(false, pin), (true, unpin)] {
            assert_eq!(
                texts_of(crate::screens::dashboard::pin_bubble(&a, pinned)),
                [label],
                "{locale:?} pinned={pinned}: the bubble says the key's text"
            );
        }
    }
}

/// The test Y1 (both states drawn with `button::secondary`) was missing: a
/// pinned row and an unpinned row must differ in something the harness can see
/// — the wording. (Fill and edge are asserted per preset in `theme/tests.rs`.)
#[test]
fn a_pinned_row_and_an_unpinned_row_differ_in_what_the_tests_can_see() {
    for locale in [Locale::En, Locale::Ja] {
        let mut a = dashboard();
        a.update(Message::ChangeLocale(locale));
        let on = texts_of(crate::screens::dashboard::pin_bubble(&a, true));
        let off = texts_of(crate::screens::dashboard::pin_bubble(&a, false));
        assert_ne!(on, off, "{locale:?}: the bubble must say which way it is");
    }
}

#[test]
fn the_label_never_contradicts_the_press() {
    // Pressing a pinned row's toggle unpins it and vice versa (the handler is
    // a flip); the words must be the matching verb in both locales, and
    // neither may promise anything the press does not do (it does not persist
    // or reorder, so "keep", "always", "top", "save" must not appear).
    for locale in [Locale::En, Locale::Ja] {
        let mut a = dashboard();
        a.update(Message::ChangeLocale(locale));
        let name = "shop-api-mock".to_string();
        for _ in 0..2 {
            let pinned = a.pinned_workspaces.contains(&name);
            let label = crate::screens::dashboard::pin_label(&a, pinned);
            let (expect, forbidden): (&[&str], &[&str]) = match (locale, pinned) {
                (Locale::En, false) => (&["Pin"], &["Unpin"]),
                (Locale::En, true) => (&["Unpin"], &[]),
                (Locale::Ja, false) => (&["ピン留めする"], &["外す"]),
                (Locale::Ja, true) => (&["ピン留めを外す"], &[]),
            };
            assert!(expect.iter().all(|w| label.contains(w)), "{label}");
            assert!(forbidden.iter().all(|w| !label.contains(w)), "{label}");
            for promise in ["keep", "always", "top", "save", "常に", "保存", "先頭"] {
                assert!(!label.contains(promise), "{label} promises {promise}");
            }
            a.update(Message::DashPinToggle(name.clone()));
            assert_ne!(
                a.pinned_workspaces.contains(&name),
                pinned,
                "the press flips"
            );
        }
    }
}

/// A hash of what an element renders to, in the app's own theme. The
/// snapshot's pixels are private to `iced_test`; its only exports are "compare
/// with a file" and "write a hash file", so the hash is written under the
/// system temp dir (never the worktree) and read back.
fn render_hash(a: &App, element: iced::Element<'static, Message>) -> String {
    render_hash_with(a, element, false)
}

/// As `render_hash`, with the pointer resting on the middle of the element so
/// a tooltip, if there is one, is open in the snapshot.
fn render_hash_with(a: &App, element: iced::Element<'static, Message>, hover: bool) -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "apimokka-pin-render-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(120.0, 80.0), element);
    if hover {
        let at = iced::Point::new(20.0, 20.0);
        ui.point_at(at);
        let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position: at,
        })]);
    }
    let snap = ui.snapshot(&a.theme()).expect("the element draws");
    assert!(snap.matches_hash(dir.join("r")).expect("hash file written"));
    let file = std::fs::read_dir(&dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let hash = std::fs::read_to_string(file).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    hash
}

/// The toggle exactly as `workspace_row` places it, drawn with `style` — the
/// reference the view is compared against.
fn reference_toggle(
    style: impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'static,
) -> iced::Element<'static, Message> {
    use iced::widget::{button, container, text};
    let glyph = text("📌")
        .size(crate::theme::size::BODY)
        .shaping(iced::widget::text::Shaping::Advanced);
    container(
        button(glyph)
            .on_press(Message::DashPinToggle("shop-api-mock".into()))
            .padding(iced::Padding::from([
                crate::theme::space::S2,
                crate::theme::space::S3,
            ]))
            .style(style),
    )
    .padding(crate::theme::space::S1)
    .into()
}

/// What the *view* draws, not what the style function returns. Y1 (both
/// states drawn `button::secondary` inside `pin_toggle`) leaves
/// `pin_toggle_style` untouched, so a test of that function alone cannot see
/// it. These render the view and compare it with the same button drawn by the
/// style function directly — and with the state flipped, which must differ.
#[test]
fn the_view_draws_the_toggle_in_the_style_for_its_state() {
    let a = dashboard();
    let view = |pinned| {
        render_hash(
            &a,
            crate::screens::dashboard::pin_toggle(&a, "shop-api-mock".into(), pinned, false),
        )
    };
    let reference =
        |pinned| render_hash(&a, reference_toggle(crate::theme::pin_toggle_style(pinned)));
    for pinned in [false, true] {
        assert_eq!(
            view(pinned),
            reference(pinned),
            "pinned={pinned}: the view must draw `pin_toggle_style(pinned)`"
        );
    }
    assert_ne!(
        view(true),
        view(false),
        "pinned and unpinned render alike (Y1)"
    );
    // The reference is able to tell a missing edge from the real one.
    assert_ne!(
        reference(false),
        render_hash(&a, reference_toggle(iced::widget::button::secondary)),
        "the unpinned button without its edge renders differently (D-74)"
    );
}

/// Hovered, the view's own bubble is open in the snapshot: compare it with the
/// same button wrapped in a tooltip built from `pin_bubble` directly. This is
/// the wiring `pin_bubble`'s own test cannot see (the tooltip overlay cannot be
/// read by `find`, but it is drawn): the view is answerable for handing the
/// bubble the row's state (task 081, M5).
#[test]
fn the_view_hands_the_bubble_the_rows_state() {
    use iced::widget::{button, container, text, tooltip};
    let a = dashboard();
    let view = |pinned| {
        render_hash_with(
            &a,
            crate::screens::dashboard::pin_toggle(&a, "shop-api-mock".into(), pinned, false),
            true,
        )
    };
    let reference = |pinned: bool, bubble_for: bool| {
        let glyph = text("📌")
            .size(crate::theme::size::BODY)
            .shaping(iced::widget::text::Shaping::Advanced);
        let btn = button(glyph)
            .on_press(Message::DashPinToggle("shop-api-mock".into()))
            .padding(iced::Padding::from([
                crate::theme::space::S2,
                crate::theme::space::S3,
            ]))
            .style(crate::theme::pin_toggle_style(pinned));
        let tip = tooltip(
            btn,
            crate::screens::dashboard::pin_bubble(&a, bubble_for),
            tooltip::Position::Top,
        )
        .gap(crate::theme::space::S1);
        render_hash_with(
            &a,
            container(tip).padding(crate::theme::space::S1).into(),
            true,
        )
    };
    for pinned in [false, true] {
        assert_eq!(
            view(pinned),
            reference(pinned, pinned),
            "pinned={pinned}: the view's bubble is `pin_bubble(app, pinned)`"
        );
    }
    // The reference can tell the right bubble from the wrong one.
    assert_ne!(reference(true, true), reference(true, false));
    assert_ne!(reference(false, false), reference(false, true));
}
