//! Task 083 (D-35): the workspace name in the top bar gives way, so that at the
//! enforced floor (`MIN_SIZE`'s width, `FLOOR` below) no control leaves the bar.
//!
//! Everything here is measured in the headless renderer, the same way
//! `headless_matrix.rs` does and with the same caveat: it draws bundled Fira
//! Sans where the window draws the system font, so these are structural
//! guarantees and the *capture* is the check of the real font.
//!
//! "Nothing else shrinks" is tested literally: every text in the bar must be
//! the same width and height at the floor as in a 3000 px bar, and none may end
//! past the bar's padding.

use apimokka_i18n::{Key, Locale};
use apimokka_model::AudienceMode;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;

use super::{App, Message};
use crate::shell::name_fit::ELLIPSIS;
use crate::shell::top_bar::{NAME_BUDGET_EM, ServerState, view};

/// The enforced floor's width, read from the one constant that sets it.
const FLOOR: f32 = crate::MIN_SIZE.width;

const SERVERS: [ServerState; 4] = [
    ServerState::Stopped,
    ServerState::Starting,
    ServerState::Running,
    ServerState::Error,
];

/// How the bar got to its state: a recorded sequence of the user's own
/// actions, so every cell is reachable. 0 idle; 1–2 unsaved edits; 3–4 a saved
/// Reload / Restart; 5–6 one of those plus another unsaved edit; 7 a saved
/// Restart plus 999 unsaved (the widest count text).
const SEQUENCES: std::ops::Range<u8> = 0..8;

/// Built the way a user builds one: through the wizard, with the name typed.
fn bar(locale: Locale, name: &str, server: ServerState, seq: u8) -> App {
    let mut a = App::new().0;
    a.update(Message::ChangeLocale(locale));
    a.update(Message::ChooseAudienceMode(AudienceMode::Expert));
    a.update(Message::GoWizard);
    a.update(Message::WizardSetName(name.into()));
    a.update(Message::WizardCreate);
    // A change is only a *runtime* effect while the server is up.
    a.server_state = ServerState::Running;
    let log = || Message::SettingsSetLogLevel("debug".into());
    let port = || Message::SettingsSetPort("9000".into());
    match seq {
        0 => {}
        1 => a.update(log()),
        2 => a.update(port()),
        3 => {
            a.update(log());
            a.update(Message::Save);
        }
        4 => {
            a.update(port());
            a.update(Message::Save);
        }
        5 => {
            a.update(port());
            a.update(Message::Save);
            a.update(log());
        }
        6 => {
            a.update(log());
            a.update(Message::Save);
            a.update(port());
        }
        7 => {
            a.update(port());
            a.update(Message::Save);
            a.update(log());
            a.dirty_count = 999;
        }
        _ => unreachable!(),
    }
    a.server_state = server;
    a
}

fn texts(element: iced::Element<'_, Message>, width: f32) -> Vec<(String, Rectangle)> {
    let mut ui = Simulator::with_size(iced::Settings::default(), Size::new(width, 90.0), element);
    let mut items = Vec::new();
    let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
        if let Candidate::Text {
            content, bounds, ..
        } = c
        {
            items.push((content.to_owned(), bounds));
        }
        None
    });
    items
}

/// The texts of the bar **as production draws it** (`top_bar::view`), so a
/// budget that is wrong in the view is a budget that is wrong here.
fn bar_texts(a: &App, width: f32) -> Vec<(String, Rectangle)> {
    texts(view(a), width)
}

/// What is wrong with the bar at the floor, if anything: a text past the
/// padding, or a text that is narrower or taller than it is with room.
fn violations(a: &App) -> Vec<String> {
    let tight = bar_texts(a, FLOOR);
    let roomy = bar_texts(a, 3000.0);
    assert_eq!(tight.len(), roomy.len(), "the same texts are drawn");
    let mut found = Vec::new();
    for ((text, b), (_, r)) in tight.iter().zip(&roomy) {
        if b.x + b.width > FLOOR - 20.0 + 0.5 {
            found.push(format!("{text:?} ends at {:.1}", b.x + b.width));
        }
        if (b.width - r.width).abs() > 0.5 || (b.height - r.height).abs() > 0.5 {
            found.push(format!(
                "{text:?} squeezed from {:.0}x{:.0} to {:.0}x{:.0}",
                r.width, r.height, b.width, b.height
            ));
        }
    }
    found
}

/// Names whose drawn width per em is the widest of each class the budget
/// model has, 60 characters long so every one is cut.
const WORST_NAMES: [&str; 12] = [
    "W", "M", "m", "あ", "漢", "ｗ", "&", "#", "0", "a", "A", "é",
];

fn cell(locale: Locale, server: ServerState, seq: u8) -> String {
    format!("{locale:?}/{server:?}/seq{seq}")
}

/// The width of the bar's own content with the name text taken out, when the
/// bar has room for all of it: what the name has to be added to. The room the
/// name has at a window `w` px wide is `w - 40 - rest`, `40` being the bar's
/// padding, and so linear in the width: the Fill filler absorbs the rest.
fn rest_of_bar(a: &App) -> f32 {
    let name = a.snapshot.as_ref().unwrap().identity.name.clone();
    let t = bar_texts(a, 3000.0);
    let save_all = t.iter().find(|(s, _)| s == a.t(Key::BtnSaveAll)).unwrap().1;
    let right_end = t.iter().map(|(_, b)| b.x + b.width).fold(0.0, f32::max);
    let chips_end = t
        .iter()
        .filter(|(_, b)| b.x + b.width <= save_all.x - 100.0)
        .map(|(_, b)| b.x + b.width)
        .fold(0.0, f32::max);
    let name_w = t.iter().find(|(s, _)| *s == name).unwrap().1.width;
    // Left group to the chip's padded edge; the right group from the Save
    // button's outer edge to the last button's; two S2 gaps round the filler.
    let left = chips_end + 10.0 - 20.0;
    let right = right_end + 18.0 - (save_all.x - 18.0);
    left + 16.0 + right - name_w
}

/// Every cell the bar can be in, as `(locale, server, sequence)`.
fn cells() -> Vec<(Locale, ServerState, u8)> {
    let mut all = Vec::new();
    for locale in [Locale::En, Locale::Ja] {
        for server in SERVERS {
            for seq in SEQUENCES {
                all.push((locale, server, seq));
            }
        }
    }
    all
}

// ── The bound ─────────────────────────────────────────────────────────────

/// Task 084's assertion, replacing task 083's recorded list of over-full
/// cells: at the floor **no cell is over-full**, in either locale, in any
/// server state, after any of the recorded sequences, with the widest name
/// each class of character can draw. The property is not a measurement of one
/// platform's fonts but a margin: the floor is raised until the worst bar
/// leaves the name its whole budget, with room over for the font differences
/// D-76 is about.
#[test]
fn at_the_floor_no_cell_is_over_full() {
    let mut violating = Vec::new();
    for (locale, server, seq) in cells() {
        for name in WORST_NAMES {
            let a = bar(locale, &name.repeat(60), server, seq);
            let found = violations(&a);
            if !found.is_empty() {
                violating.push(format!("{}  {name}: {found:?}", cell(locale, server, seq)));
            }
        }
    }
    assert!(
        violating.is_empty(),
        "over-full at the floor: {violating:#?}"
    );
}

/// The floor's constant is what the measurement returns: the smallest
/// multiple of 16 at which the worst cell's bar leaves the name its budget.
/// Printed with its headroom so a reviewer can see how much margin there is.
#[test]
fn the_floor_is_the_smallest_multiple_of_16_that_leaves_the_name_its_budget() {
    let budget_px = NAME_BUDGET_EM * crate::theme::size::SECTION;
    let (mut worst, mut worst_cell) = (0.0f32, String::new());
    for (locale, server, seq) in cells() {
        let a = bar(locale, "x", server, seq);
        let needed = rest_of_bar(&a) + budget_px + 40.0;
        if needed > worst {
            worst = needed;
            worst_cell = cell(locale, server, seq);
        }
    }
    let smallest = (worst / 16.0).ceil() * 16.0;
    println!(
        "worst cell {worst_cell} needs {worst:.1} px; floor {smallest} px; headroom {:.1} px",
        smallest - worst
    );
    assert_eq!(
        FLOOR, smallest,
        "MIN_SIZE's width is {FLOOR} but the measurement says {smallest} ({worst_cell} needs {worst:.1})"
    );
}

// ── What is drawn ─────────────────────────────────────────────────────────

fn drawn_name(a: &App) -> String {
    let t = bar_texts(a, FLOOR);
    // The name is the text between the "·" and the chevron.
    let dot = t.iter().position(|(s, _)| s == "·").unwrap();
    t[dot + 1].0.clone()
}

/// The point of one budget (task 084): the name's drawn text is the same in
/// every state the bar can be in, so its cut length no longer changes as a
/// chip or the Reload/Restart button comes and goes.
#[test]
fn the_name_is_cut_the_same_in_every_bar_state() {
    for (locale, name) in [
        (
            Locale::En,
            "customer-onboarding-sandbox-eu-west-staging-mock",
        ),
        (
            Locale::Ja,
            "顧客オンボーディング検証用サンドボックス環境の模擬サーバー",
        ),
    ] {
        let mut drawn = std::collections::BTreeSet::new();
        for server in SERVERS {
            for seq in SEQUENCES {
                drawn.insert(drawn_name(&bar(locale, name, server, seq)));
            }
        }
        assert_eq!(drawn.len(), 1, "{locale:?}: {drawn:?}");
    }
}

#[test]
fn a_name_under_the_bound_is_drawn_whole() {
    for (locale, name) in [(Locale::En, "shop-api"), (Locale::Ja, "ショップ")] {
        let a = bar(locale, name, ServerState::Stopped, 0);
        assert_eq!(drawn_name(&a), name, "{locale:?}");
    }
}

#[test]
fn a_name_over_the_bound_is_cut_and_ends_with_the_ellipsis() {
    for (locale, name) in [
        (
            Locale::En,
            "customer-onboarding-sandbox-eu-west-staging-mock",
        ),
        (
            Locale::Ja,
            "顧客オンボーディング検証用サンドボックス環境の模擬サーバー",
        ),
    ] {
        let a = bar(locale, name, ServerState::Stopped, 0);
        let drawn = drawn_name(&a);
        assert!(drawn.ends_with(ELLIPSIS), "{locale:?}: {drawn}");
        assert!(drawn.chars().count() < name.chars().count());
        assert!(name.starts_with(drawn.trim_end_matches(ELLIPSIS)));
    }
}

#[test]
fn the_cut_is_the_same_drawn_width_in_both_scripts() {
    // The same budget, applied by drawn width: a Japanese name and an English
    // one, both far over, end up drawn within a fifth of each other's width,
    // where a character count would have made one twice the other.
    let width_of = |locale, name: &str| {
        let a = bar(locale, name, ServerState::Stopped, 0);
        let t = bar_texts(&a, FLOOR);
        let dot = t.iter().position(|(s, _)| s == "·").unwrap();
        t[dot + 1].1.width
    };
    let en = width_of(Locale::En, &"e".repeat(60));
    let ja = width_of(Locale::Ja, &"あ".repeat(60));
    println!("cut name drawn: en {en:.1} px, ja {ja:.1} px");
    let (lo, hi) = if en < ja { (en, ja) } else { (ja, en) };
    assert!(lo >= hi * 0.8, "en {en:.1} px vs ja {ja:.1} px");
    // And neither is more than the budget (the model's costs are upper bounds).
    let budget_px = NAME_BUDGET_EM * crate::theme::size::SECTION;
    assert!(
        hi <= budget_px,
        "{hi:.1} px against a budget of {budget_px}"
    );
    // A character count would not have: the same count drawn in each script.
    let en_same_count = width_of(Locale::En, &"e".repeat(7));
    let ja_same_count = width_of(Locale::Ja, &"あ".repeat(7));
    assert!(
        ja_same_count > en_same_count * 1.5,
        "the premise: wide is wider"
    );
}

#[test]
fn the_full_name_is_still_in_the_workspace_menu() {
    let name = "customer-onboarding-sandbox-eu-west-staging-mock";
    let mut a = bar(Locale::En, name, ServerState::Stopped, 0);
    assert_ne!(drawn_name(&a), name, "the bar cut it");
    a.update(Message::ToggleWorkspaceMenu);
    let t = texts(a.view(), FLOOR);
    assert!(
        t.iter().any(|(s, _)| s == name),
        "the menu names the workspace in full"
    );
}
