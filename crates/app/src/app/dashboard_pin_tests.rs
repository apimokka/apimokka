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

#[test]
fn the_label_is_the_keys_text_in_both_locales() {
    for (locale, label) in [(Locale::En, "Pin workspace"), (Locale::Ja, "ピン留め")] {
        let mut a = dashboard();
        a.update(Message::ChangeLocale(locale));
        assert_eq!(a.t(Key::DashPinToggle), label);

        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            Size::new(400.0, 200.0),
            crate::screens::dashboard::pin_bubble(&a),
        );
        let mut texts = Vec::new();
        let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
            if let Candidate::Text { content, .. } = c {
                texts.push(content.to_owned());
            }
            None
        });
        assert_eq!(texts, [label], "{locale:?}: the bubble says the key's text");
    }
}
