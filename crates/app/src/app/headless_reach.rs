//! Task 091 (D-87): can a control be in the keyboard order and not on screen?
//!
//! `Region::order_for` is a pure function of the model (`regions.rs`): it takes
//! no bounds, no window size, no layout, and **should stay that way** (a Tab
//! order that depended on a per-platform measurement would differ per
//! platform). So if a control is ever not drawn while its region is in the
//! order, nothing in the order will notice. This file is the thing that
//! notices: it lays each overlay out at the window floor and asks, for every
//! region the order lists, whether its label is on screen at the size it has
//! when there is room.
//!
//! **What it measures.** A label is *lost* if, at the floor, it is
//! (a) **outside the window**, (b) **clipped** (its visible rectangle is smaller
//! than its box, or is `None`), or (c) **squeezed** (its box is smaller than
//! the same label's box in a window of the same width and 2400 px of height).
//! (c) matters because the simulator reports a squeezed label as fully visible
//! inside its own shrunken box: the Test Rule dialog's Run button, squeezed to
//! 2 of its 20 px, passes every "is it clipped?" rule that `headless_matrix`
//! has. Only (a) and (b)-with-(c) are the defect; a control that is merely
//! squeezed but still whole is not reported — there is none today, the check
//! compares sizes exactly.
//!
//! **What it cannot see.** The simulator draws bundled Fira Sans, not the
//! system sans, so absolute sizes differ from the real window (this is a
//! relative check: floor against roomy, same fonts). Japanese needs a CJK font
//! on the runner. Controls without a text label (none in these overlays) and
//! list rows (inside a scrollable, *meant* to be partly out of view; they have
//! no label in `region_labels`) are not checked here. A **button** inside a
//! scrollable *is* checked: scrolled out of view at the top of its scroll, it is
//! lost the same way. D-76's per-platform metrics are therefore not covered:
//! that is what the live frames in task 091's evidence are for.
//!
//! Boundary decision: single-responsibility — what the keyboard order promises versus what a person can reach: on screen at the floor (task 091), and, since task 098, scrollable by the keys. Splitting the two would separate the tests that share `workspace`, `test_rule_with` and the size table.

use super::tests_headless::{Item, Tree, contains, inspect};
use super::*;
use crate::message::{ConfirmAction, Message};
use crate::regions::{DrawerField, PathAssistantField, Region, TestRuleField, WorkspaceMenuField};
use apimokka_i18n::{Key, Locale};
use apimokka_model::AudienceMode;
use iced::{Rectangle, Size};

/// The window floor (`main.rs`'s `MIN_SIZE`) and the launch size (`LAUNCH_SIZE`), derived and
/// never retyped (task 119, D-77: a retyped literal went stale when the floor rose).
const SIZES: [(f32, f32); 2] = [
    (crate::MIN_SIZE.width, crate::MIN_SIZE.height),
    (crate::LAUNCH_SIZE.width, crate::LAUNCH_SIZE.height),
];
const EPS: f32 = 0.6;

// ── The rule: floor against roomy, pure over two trees ─────────────────────

#[derive(Debug, PartialEq)]
enum Lost {
    Outside,
    Clipped,
    Squeezed,
}

fn lost(floor: &Tree, roomy: &Tree, window: Size, text: &str) -> Vec<(Lost, String)> {
    let nth = |tree: &Tree| -> Vec<Item> {
        tree.items
            .iter()
            .filter(|i| i.text == text)
            .cloned()
            .collect()
    };
    let (here, there) = (nth(floor), nth(roomy));
    let mut out = Vec::new();
    if here.is_empty() {
        out.push((Lost::Outside, format!("{text:?} is not drawn at all")));
    }
    for (n, it) in here.iter().enumerate() {
        let Some(full) = there.get(n) else { continue };
        let inside = contains(Rectangle::new(iced::Point::ORIGIN, window), it.bounds);
        // No exemption for a label inside a scrollable: the labels mapped here are
        // controls (buttons, fields), not list rows, and a control that is only
        // reachable by scrolling is one a keyboard cursor can stand on without
        // it being on screen. (Rows of lists have no label in `region_labels`.)
        let detail = format!(
            "{text:?} box {:.0}x{:.0} at y={:.0}, visible {:?}, with room {:.0}x{:.0}",
            it.bounds.width,
            it.bounds.height,
            it.bounds.y,
            it.visible.map(|v| (v.width.round(), v.height.round())),
            full.bounds.width,
            full.bounds.height
        );
        if !inside {
            out.push((Lost::Outside, detail));
        } else if it
            .visible
            .is_none_or(|v| v.height < it.bounds.height - EPS || v.width < it.bounds.width - EPS)
        {
            out.push((Lost::Clipped, detail));
        } else if it.bounds.height < full.bounds.height - EPS
            || it.bounds.width < full.bounds.width - EPS
        {
            out.push((Lost::Squeezed, detail));
        }
    }
    // A label that is drawn more than once (the page behind the scrim has its own
    // "Close", say) is lost only if EVERY occurrence is: a lookup by text cannot
    // say which one is the dialog's, and calling the dialog lost because of a
    // clipped duplicate behind it would be wrong. (Unique labels — every button
    // mapped in `region_labels` — are judged exactly.)
    if there.len() > 1 && here.len() > 1 && out.len() < here.len() {
        return Vec::new();
    }
    out
}

/// The labels a region is drawn with. No wildcard: a new region of any overlay
/// does not compile until it is given labels (or an explicit "none to map").
fn region_labels(app: &App, region: Region) -> Vec<String> {
    let t = |k: Key| app.t(k).to_owned();
    match region {
        Region::ConfirmDialog => vec![t(Key::BtnCancel), t(Key::ConfirmProceed)],
        Region::TestRule(f) => match f {
            // "✕" is also the editor's remove-condition glyph, drawn behind the scrim:
            // a lookup by text cannot tell them apart, so the dialog's own ✕ is not mapped.
            TestRuleField::Dismiss => vec![],
            TestRuleField::Method => crate::regions::HTTP_METHODS
                .iter()
                .map(|m| (*m).to_owned())
                .collect(),
            TestRuleField::Path => vec![t(Key::TestRulePath)],
            TestRuleField::Headers => vec![t(Key::TestRuleHeaders)],
            TestRuleField::Body => vec![t(Key::TestRuleBody)],
            // Inside the scrollable body: meant to scroll, like the path assistant's
            // leaf rows. Its reachability is the keys' (task 098), tested below.
            TestRuleField::Results => vec![],
            TestRuleField::Close => vec![t(Key::BtnClose)],
            TestRuleField::Run => vec![t(Key::BtnRunTest)],
        },
        Region::PathAssistant(f) => match f {
            PathAssistantField::Close => vec![], // "✕", see TestRuleField::Dismiss
            PathAssistantField::Json => vec![t(Key::DottedPathPasteLabel)],
            PathAssistantField::UseLeaf(_) => vec![], // rows of a scrollable: meant to scroll
            PathAssistantField::Cancel => vec![t(Key::BtnCancel)],
            PathAssistantField::Insert => vec![t(Key::BtnInsertPath)],
        },
        Region::WorkspaceMenu(f) => match f {
            WorkspaceMenuField::Recent => vec![], // rows of a scrollable
            WorkspaceMenuField::Open => vec![t(Key::WorkspaceMenuOpen)],
            WorkspaceMenuField::Create => vec![t(Key::WorkspaceMenuCreate)],
        },
        Region::Drawer(f) => match f {
            DrawerField::Close => vec![], // the drawer's own ✕ shares its glyph with others
            DrawerField::JumpToDiagnostic(_) => vec![], // rows of the drawer's scrollable
            DrawerField::Discard => vec![t(Key::BtnDiscard)],
            DrawerField::SaveAll => vec![t(Key::BtnSaveAll)],
        },
        // Not an overlay's region: the screens' own are covered by headless_matrix.
        _ => vec![],
    }
}

/// Every region the order lists that is not on screen, named, for one app at
/// one window size.
fn unseen(app: &App, size: Size) -> Vec<String> {
    let floor = inspect(app, size);
    let roomy = inspect(app, Size::new(size.width, 2400.0));
    let mut out = Vec::new();
    for region in Region::order_for(app) {
        for label in region_labels(app, region) {
            for (how, detail) in lost(&floor, &roomy, size, &label) {
                out.push(format!("{region:?} is in the order but {how:?}: {detail}"));
            }
        }
    }
    out
}

// ── The states ─────────────────────────────────────────────────────────────

fn workspace(mode: AudienceMode, locale: Locale) -> App {
    let mut a = App::new().0;
    a.update(Message::ChangeLocale(locale));
    a.update(Message::ChooseAudienceMode(mode));
    a.update(Message::OpenWorkspace("test".into()));
    let id = a.snapshot.as_ref().unwrap().rule_sets[0].rules[2].id;
    a.update(Message::SelectRule(id));
    a
}

fn test_rule_with(
    extra_headers: usize,
    extra_bodies: usize,
    mode: AudienceMode,
    locale: Locale,
) -> App {
    let mut a = workspace(mode, locale);
    for _ in 0..extra_headers {
        a.update(Message::HeaderAdd);
    }
    for _ in 0..extra_bodies {
        a.update(Message::BodyAdd);
    }
    a.update(Message::TestRuleOpen);
    a.update(Message::TestRuleRun);
    a
}

/// Overlay states whose size does not depend on how much the user has typed.
fn fixed_states() -> Vec<(String, App)> {
    let mut v = Vec::new();
    for locale in [Locale::En, Locale::Ja] {
        for mode in [AudienceMode::Guided, AudienceMode::Expert] {
            let tag = format!("{locale:?}/{mode:?}");
            for (name, action) in [
                ("discard", ConfirmAction::DiscardChanges),
                (
                    "switch (long name)",
                    ConfirmAction::SwitchWorkspace(
                        "a-workspace-with-a-very-long-name-that-goes-on-and-on-and-on".into(),
                    ),
                ),
                ("leave", ConfirmAction::LeaveWorkspace),
                ("create", ConfirmAction::CreateWorkspace),
                (
                    "revert (long path)",
                    ConfirmAction::RevertFile(
                        "some/long/path/to/a/fallback/file/that/is/rather/long.json".into(),
                    ),
                ),
            ] {
                let mut a = workspace(mode, locale);
                a.update(Message::ConfirmRequest(action));
                v.push((format!("confirm {name} {tag}"), a));
            }
            // A confirm dialog raised over the other two screens.
            for (name, go) in [
                ("dashboard", Message::GoDashboard),
                ("wizard", Message::GoWizard),
            ] {
                let mut a = workspace(mode, locale);
                a.update(go);
                a.update(Message::ConfirmRequest(ConfirmAction::CreateWorkspace));
                v.push((format!("confirm over the {name} {tag}"), a));
            }
            let mut a = workspace(mode, locale);
            a.update(Message::PathAssistantOpen(0));
            let json = format!(
                "{{{}}}",
                (0..40)
                    .map(|i| format!("\"k{i}\":{i}"))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            a.update(Message::PathAssistantSetJson(json));
            v.push((format!("path assistant, 40 leaves {tag}"), a));
            let mut a = workspace(mode, locale);
            a.update(Message::ToggleWorkspaceMenu);
            v.push((format!("workspace menu {tag}"), a));
            let mut a = workspace(mode, locale);
            a.update(Message::OpenSaveDiffDrawer);
            v.push((format!("save-diff drawer {tag}"), a));
            let mut a = workspace(mode, locale);
            a.update(Message::OpenValidationDrawer);
            v.push((format!("validation drawer {tag}"), a));
            // Test Rule as the mock's own rule has it, before and after a run.
            let mut a = workspace(mode, locale);
            a.update(Message::TestRuleOpen);
            v.push((format!("test rule, not run {tag}"), a));
            v.push((
                format!("test rule, mock rule, run {tag}"),
                test_rule_with(0, 0, mode, locale),
            ));
        }
    }
    v
}

// ── The tests ──────────────────────────────────────────────────────────────

#[test]
fn every_region_of_every_fixed_size_overlay_is_on_screen_at_the_floor_and_at_launch() {
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for (name, app) in fixed_states() {
        // Non-vacuity: the overlay the name promises is the one on top.
        assert!(
            app.topmost_overlay().is_some(),
            "{name}: no overlay is open"
        );
        for (w, h) in SIZES {
            let regions = Region::order_for(&app).len();
            assert!(
                regions > 0 || name.contains("validation") || name.contains("save-diff"),
                "{name}: the order is empty"
            );
            checked += 1;
            for f in unseen(&app, Size::new(w, h)) {
                failures.push(format!("{name} @ {w}x{h}: {f}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} cells lose a control:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// D-87 (fixed, task 094): the Test Rule dialog used to be a column of fixed
/// width and unbounded height — one result line per condition the rule has — in
/// a window of bounded height; past a handful of conditions its footer (Close,
/// Run) was squeezed out while `Region::TestRule(Close | Run)` stayed in the
/// keyboard order and the dialog opened with the cursor on Run. Its body now
/// scrolls inside a bounded container and the header and footer sit outside it.
///
/// What keeps this green meaningful is
/// `the_rule_flags_outside_clipped_and_squeezed_and_passes_a_whole_control`
/// below: the detector is shown to flag each shape of loss on synthetic trees.
#[test]
fn the_test_rule_dialog_keeps_its_buttons_however_many_conditions_the_rule_has() {
    let mut failures = Vec::new();
    for locale in [Locale::En, Locale::Ja] {
        for mode in [AudienceMode::Guided, AudienceMode::Expert] {
            for extra in [0, 2, 4, 6, 8, 12, 20] {
                for (headers, bodies) in [(extra, 0), (0, extra), (extra / 2, extra - extra / 2)] {
                    let app = test_rule_with(headers, bodies, mode, locale);
                    for (w, h) in SIZES {
                        for f in unseen(&app, Size::new(w, h)) {
                            failures.push(format!("{locale:?}/{mode:?} +{headers} headers +{bodies} bodies @ {w}x{h}: {f}"));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} cells lose a control (first 12):\n{}",
        failures.len(),
        failures
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// (Task 094 retired `the_test_rule_dialog_does_lose_controls_when_the_rule_grows_
// so_the_ignored_test_is_not_vacuous` here: its job was to show the dialog DID lose
// controls, so the then-ignored test above was not vacuous, and it ended with the
// defect it existed to prove. The detector's own power is still tested below.)

/// Task 098 (D-92): the result of a Test Rule is reachable from the keyboard.
/// Task 094 bounded the dialog's body in a `scrollable`, so a long result is
/// below the fold and only a mouse wheel could reach it. The fix is a region
/// that exists exactly when there is a result: `order_for` stays a pure
/// function of the model (no measured size is consulted).
///
/// Written against today's code first — it names the stop by its `Debug` text
/// so it compiles before the variant exists, and it was red then (the order had
/// no stop for the result) — see task 098's evidence.
#[test]
fn a_test_rule_result_is_a_stop_in_the_keyboard_order_and_only_then() {
    let names = |app: &App| {
        Region::order_for(app)
            .iter()
            .map(|r| format!("{r:?}"))
            .collect::<Vec<_>>()
    };
    for locale in [Locale::En, Locale::Ja] {
        for mode in [AudienceMode::Guided, AudienceMode::Expert] {
            let mut opened = workspace(mode, locale);
            opened.update(Message::TestRuleOpen);
            assert!(
                !names(&opened).iter().any(|n| n.contains("Results")),
                "{locale:?}/{mode:?}: no result yet, so no stop for one: {:?}",
                names(&opened)
            );
            for extra in [0, 4, 12] {
                let ran = test_rule_with(extra, 0, mode, locale);
                let order = names(&ran);
                let at = order.iter().position(|n| n.contains("Results"));
                assert!(
                    at.is_some(),
                    "{locale:?}/{mode:?} +{extra}: a result is on screen but the keyboard cannot stop on it: {order:?}"
                );
                // Between the request fields and the footer, in reading order.
                let body = order.iter().position(|n| n.contains("Body")).unwrap();
                let close = order.iter().position(|n| n.contains("Close")).unwrap();
                assert!(body < at.unwrap() && at.unwrap() < close, "{order:?}");
            }
        }
    }
}

/// Put the keyboard cursor on the result, the way a person does: the dialog
/// opens on Run, and Shift+Tab goes Run -> Close -> Results.
fn on_the_result(app: &mut App) {
    for _ in 0..2 {
        app.update(Message::ShiftTabPressed);
    }
    assert_eq!(
        app.focused_region,
        Some(Region::TestRule(TestRuleField::Results)),
        "setup: two Shift+Tabs from Run reach the result"
    );
}

/// Task 098 (D-92): the keys that scroll the body are the cursor-on-the-result
/// keys and nothing else — decided by a pure method, because an `iced::Task`
/// cannot be inspected.
#[test]
fn the_result_stop_scrolls_the_body_on_arrow_and_page_keys_and_nothing_else_does() {
    use crate::screens::test_rule::{BODY_SCROLLABLE_ID, LINE_SCROLL, PAGE_SCROLL};
    let mut a = test_rule_with(8, 0, AudienceMode::Expert, Locale::En);
    on_the_result(&mut a);
    let want = |m: Message| a.body_scroll_request(&m);
    assert_eq!(
        want(Message::ArrowDown),
        Some((BODY_SCROLLABLE_ID, LINE_SCROLL))
    );
    assert_eq!(
        want(Message::ArrowUp),
        Some((BODY_SCROLLABLE_ID, -LINE_SCROLL))
    );
    assert_eq!(
        want(Message::PageDown),
        Some((BODY_SCROLLABLE_ID, PAGE_SCROLL))
    );
    assert_eq!(
        want(Message::PageUp),
        Some((BODY_SCROLLABLE_ID, -PAGE_SCROLL))
    );
    assert_eq!(want(Message::TabPressed), None, "a Tab is not a scroll");
    assert_eq!(
        want(Message::EnterPressed),
        None,
        "the result is read, not pressed"
    );
    // A page is more than a line and less than the whole body, so the last line
    // read stays in view. Constants, so checked at compile time.
    const {
        assert!(PAGE_SCROLL > LINE_SCROLL && PAGE_SCROLL < 400.0);
    }

    // On every other stop of the same dialog the same keys scroll nothing.
    for field in [
        TestRuleField::Dismiss,
        TestRuleField::Method,
        TestRuleField::Path,
        TestRuleField::Headers,
        TestRuleField::Body,
        TestRuleField::Close,
        TestRuleField::Run,
    ] {
        let mut b = test_rule_with(8, 0, AudienceMode::Expert, Locale::En);
        b.focused_region = Some(Region::TestRule(field));
        for m in [
            Message::ArrowDown,
            Message::ArrowUp,
            Message::PageDown,
            Message::PageUp,
        ] {
            assert_eq!(
                b.body_scroll_request(&m),
                None,
                "{field:?} must not scroll the body on {m:?}"
            );
        }
    }

    // A result that no longer exists is no stop: editing a request field clears it.
    a.update(Message::TestRuleSetPath("/other".into()));
    assert_eq!(
        a.body_scroll_request(&Message::PageDown),
        None,
        "no result, no scrolling stop"
    );

    // Over a palette raised on top of the dialog, the keys are the palette's.
    let mut c = test_rule_with(8, 0, AudienceMode::Expert, Locale::En);
    on_the_result(&mut c);
    c.update(Message::ToggleCommandPalette);
    assert_eq!(c.body_scroll_request(&Message::ArrowDown), None);
}

/// The keyboard path itself: Tab goes Body -> Results -> Close, and Return on
/// the result does not run (or close) anything.
#[test]
fn tab_walks_body_then_result_then_the_footer_and_return_on_the_result_does_nothing() {
    let mut a = test_rule_with(8, 0, AudienceMode::Expert, Locale::En);
    a.focused_region = Some(Region::TestRule(TestRuleField::Body));
    let mut seen = Vec::new();
    for _ in 0..3 {
        a.update(Message::TabPressed);
        seen.push(a.focused_region);
    }
    assert_eq!(
        seen,
        vec![
            Some(Region::TestRule(TestRuleField::Results)),
            Some(Region::TestRule(TestRuleField::Close)),
            Some(Region::TestRule(TestRuleField::Run)),
        ]
    );
    on_the_result(&mut a);
    let before = (a.test_rule.open, a.test_rule.result.is_some());
    a.update(Message::EnterPressed);
    assert_eq!(
        (a.test_rule.open, a.test_rule.result.is_some()),
        before,
        "Return on the result neither closes the dialog nor re-runs the test"
    );
}

/// Entering the body's stops snaps it by position among the body's own stops
/// (the D-5 approximation every other scrollable here uses); the header and the
/// footer, which are outside the scrollable, snap nothing.
#[test]
fn the_body_snaps_to_its_stops_and_the_header_and_footer_snap_nothing() {
    use crate::screens::test_rule::BODY_SCROLLABLE_ID;
    let mut a = test_rule_with(8, 0, AudienceMode::Expert, Locale::En);
    let at = |a: &mut App, f: TestRuleField| {
        a.focused_region = Some(Region::TestRule(f));
        a.scroll_snap_target(true)
    };
    assert_eq!(
        at(&mut a, TestRuleField::Method),
        Some((BODY_SCROLLABLE_ID, 0.0))
    );
    assert_eq!(
        at(&mut a, TestRuleField::Results),
        Some((BODY_SCROLLABLE_ID, 1.0))
    );
    let (id, y) = at(&mut a, TestRuleField::Headers).expect("a body stop snaps");
    assert_eq!(id, BODY_SCROLLABLE_ID);
    assert!(
        0.0 < y && y < 1.0,
        "a middle stop snaps to a middle offset, got {y}"
    );
    for f in [
        TestRuleField::Dismiss,
        TestRuleField::Close,
        TestRuleField::Run,
    ] {
        assert_eq!(at(&mut a, f), None, "{f:?} is outside the scrollable");
    }
}

/// The keys exist at the keyboard, and a focused text field keeps its own.
#[test]
fn page_up_and_page_down_reach_the_app_unless_a_widget_took_them() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let press = |named: Named| {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: Key::Named(named),
            modified_key: Key::Named(named),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        })
    };
    let ignored = iced::event::Status::Ignored;
    assert!(matches!(
        global_key_message(&press(Named::PageUp), ignored),
        Some(Message::PageUp)
    ));
    assert!(matches!(
        global_key_message(&press(Named::PageDown), ignored),
        Some(Message::PageDown)
    ));
    assert!(global_key_message(&press(Named::PageDown), iced::event::Status::Captured).is_none());
}

/// The scroll viewports that overflow at the floor, in every state the matrix
/// builds plus the ones it does not (the script viewer, the rule-set pane, the
/// path assistant, the Test Rule dialog with a long result), and the way a
/// keyboard reaches each one. **A viewport that overflows and has no keyboard
/// way to it is task 094's hole again** (D-92). Every id listed has a case in
/// `App::scroll_snap_target` (the cursor's stop scrolls it into view) or, for
/// the Test Rule body, `App::body_scroll_request` (its result stop scrolls it).
///
/// A new overflowing scrollable fails this test until it has an id, an arm, and
/// a line here: the test does not tell you the arm is right, only that someone
/// had to decide.
const KEYBOARD_REACHED: &[&str] = &[
    "mk023-drawer",
    "mk023-editor-respond",
    "mk023-editor-when",
    "mk023-settings",
    "mk023-wizard",
    "mk033-palette-results",
    "mk098-test-rule-body",
];

#[test]
fn every_scroll_viewport_that_overflows_at_the_floor_has_a_keyboard_way_to_it() {
    use super::tests_headless::{SURFACES, setup, viewports};
    let mut states: Vec<(String, App)> = Vec::new();
    for &(surface, modes) in SURFACES {
        for &mode in modes {
            for locale in [Locale::En, Locale::Ja] {
                states.push((
                    format!("{surface:?}/{mode:?}/{locale:?}"),
                    setup(surface, mode, locale, ThemeChoice::Light),
                ));
            }
        }
    }
    for mode in [AudienceMode::Guided, AudienceMode::Expert] {
        for locale in [Locale::En, Locale::Ja] {
            let tag = format!("{mode:?}/{locale:?}");
            let mut script = workspace(mode, locale);
            let path = script.snapshot.as_ref().unwrap().middleware_scripts[0]
                .path
                .clone();
            script.update(Message::SelectScript(path));
            states.push((format!("ScriptViewer/{tag}"), script));
            let mut set = workspace(mode, locale);
            let id = set.snapshot.as_ref().unwrap().rule_sets[0].id;
            set.update(Message::SelectRuleSet(id));
            states.push((format!("RuleSetConfig/{tag}"), set));
            let mut assistant = workspace(mode, locale);
            assistant.update(Message::BodyAdd);
            assistant.update(Message::PathAssistantOpen(0));
            states.push((format!("PathAssistant/{tag}"), assistant));
            for extra in [8, 20] {
                states.push((
                    format!("TestRule+{extra}/{tag}"),
                    test_rule_with(extra, 0, mode, locale),
                ));
            }
        }
    }
    let mut problems = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (name, app) in &states {
        for (w, h) in SIZES {
            for v in viewports(app, Size::new(w, h)) {
                if v.overflow() <= EPS {
                    continue;
                }
                match v.id.as_deref() {
                    None => problems.push(format!(
                        "{name} @ {w}x{h}: a scrollable with no id overflows by {:.0}px: nothing can scroll it from the keyboard",
                        v.overflow()
                    )),
                    Some(id) => {
                        let listed = KEYBOARD_REACHED.iter().find(|k| id.contains(**k));
                        match listed {
                            Some(k) => {
                                seen.insert(*k);
                            }
                            None => problems.push(format!(
                                "{name} @ {w}x{h}: {id} overflows by {:.0}px and no keyboard way to it is listed",
                                v.overflow()
                            )),
                        }
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} unreachable viewports:\n{}",
        problems.len(),
        problems.join("\n")
    );
    // Non-vacuity: the sweep did see each listed viewport overflow somewhere, so
    // an empty or stale list cannot pass.
    for k in KEYBOARD_REACHED {
        assert!(
            seen.contains(k),
            "{k} never overflowed in any state: the list is stale or the sweep is blind to it"
        );
    }
}

/// Task 098 (D-93): the scrollbar had been drawn over the right border of the
/// Path, Headers and Body fields. `.spacing` gives it a gutter of its own, and
/// only while the body overflows — so the dialog that fits (`05-testrule`) is
/// laid out as it always was. Measured on the Path field's own bounds.
#[test]
fn the_scrollbar_gets_a_gutter_only_while_the_body_overflows() {
    let path_width = |app: &App, size: Size| {
        let tree = inspect(app, size);
        // The editor behind the dialog has a field with the same text; the
        // dialog's own is the wider of the two.
        tree.items
            .iter()
            .filter(|i| i.is_input && i.text == "/api/orders")
            .map(|i| i.bounds.width)
            .fold(None, |m: Option<f32>, w| Some(m.map_or(w, |m| m.max(w))))
            .expect("the Path field is drawn")
    };
    for (w, h) in SIZES {
        let size = Size::new(w, h);
        // The dialog as `05-testrule` shows it: opened, nothing run, no overflow.
        let mut fits = workspace(AudienceMode::Expert, Locale::En);
        fits.update(Message::TestRuleOpen);
        let w_fits = path_width(&fits, size);
        // The same dialog after a run over a long rule: the body overflows.
        let overflows = test_rule_with(12, 0, AudienceMode::Expert, Locale::En);
        let w_over = path_width(&overflows, size);
        let gutter = w_fits - w_over;
        assert!(
            gutter >= crate::theme::space::S1,
            "{w}x{h}: with the body overflowing the Path field is {w_over}px against {w_fits}px when it fits; the scrollbar has no gutter ({gutter}px) and is drawn over the field's border"
        );
        // And the gutter is the scrollbar's, not a padding that is always there:
        // a short result that still fits leaves the field its full width.
        let ran = test_rule_with(0, 0, AudienceMode::Expert, Locale::En);
        let w_ran = path_width(&ran, size);
        assert!(
            (w_ran - w_fits).abs() < EPS || w_ran < w_fits,
            "{w}x{h}: a short result ({w_ran}px) must not be wider than the dialog without one ({w_fits}px)"
        );
    }
}

/// The rule itself, on synthetic trees: it must flag each shape of loss and
/// pass a whole control, or a green sweep means nothing.
#[test]
fn the_rule_flags_outside_clipped_and_squeezed_and_passes_a_whole_control() {
    let r = |x, y, w, h| Rectangle {
        x,
        y,
        width: w,
        height: h,
    };
    let item = |bounds, visible| Item {
        text: "Run".into(),
        is_input: false,
        bounds,
        visible,
    };
    let tree = |it: Item| Tree {
        items: vec![it],
        scroll_content: vec![],
    };
    let win = crate::MIN_SIZE;
    let roomy = tree(item(
        r(10.0, 100.0, 60.0, 20.0),
        Some(r(10.0, 100.0, 60.0, 20.0)),
    ));
    let whole = tree(item(
        r(10.0, 600.0, 60.0, 20.0),
        Some(r(10.0, 600.0, 60.0, 20.0)),
    ));
    assert!(
        lost(&whole, &roomy, win, "Run").is_empty(),
        "a whole control passes"
    );
    let outside = tree(item(
        r(10.0, 900.0, 60.0, 20.0),
        Some(r(10.0, 900.0, 60.0, 20.0)),
    ));
    assert_eq!(lost(&outside, &roomy, win, "Run")[0].0, Lost::Outside);
    let clipped = tree(item(
        r(10.0, 670.0, 60.0, 20.0),
        Some(r(10.0, 670.0, 60.0, 10.0)),
    ));
    assert_eq!(lost(&clipped, &roomy, win, "Run")[0].0, Lost::Clipped);
    let none = tree(item(r(10.0, 660.0, 60.0, 0.0), None));
    assert_eq!(
        lost(&none, &roomy, win, "Run")[0].0,
        Lost::Clipped,
        "collapsed to nothing and invisible"
    );
    let squeezed = tree(item(
        r(10.0, 648.0, 60.0, 2.0),
        Some(r(10.0, 648.0, 60.0, 2.0)),
    ));
    assert_eq!(
        lost(&squeezed, &roomy, win, "Run")[0].0,
        Lost::Squeezed,
        "2 of 20 px, 'visible' inside its own shrunken box"
    );
    assert_eq!(
        lost(&Tree::default(), &roomy, win, "Run")[0].0,
        Lost::Outside,
        "not drawn at all"
    );
}
