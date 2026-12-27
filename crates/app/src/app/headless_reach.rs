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

use super::tests_headless::{Item, Tree, contains, inspect};
use super::*;
use crate::message::{ConfirmAction, Message};
use crate::regions::{DrawerField, PathAssistantField, Region, TestRuleField, WorkspaceMenuField};
use apimokka_i18n::{Key, Locale};
use apimokka_model::AudienceMode;
use iced::{Rectangle, Size};

/// The window floor (`main.rs`'s `MIN_SIZE`) and the launch size.
const SIZES: [(f32, f32); 2] = [(1040.0, 700.0), (1280.0, 720.0)];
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

/// D-87, found: the Test Rule dialog is a column of fixed width and
/// unbounded height — one result line per condition the rule has — in a window
/// of bounded height. Past a handful of conditions its footer (Close, Run) is
/// squeezed out while `Region::TestRule(Close | Run)` stay in the order, and
/// the dialog opens with the cursor on Run.
///
/// Red until the dialog bounds its own height (task 091 proposes how; the fix
/// is the architect's decision, not this test's).
#[test]
#[ignore = "D-87 is open: the Test Rule dialog loses Close and Run once the rule has seven conditions (the mock rule has three). Run with --ignored to see it fail; task 091 reports it."]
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

/// The threshold, so the report can say it: how many conditions a Test Rule
/// dialog holds before it loses a control, per window size. Not an assertion
/// of a number — a measurement, printed with `--nocapture`, and pinned only in
/// that it is finite (the dialog does lose controls) so the ignored test above
/// is not vacuous.
#[test]
fn the_test_rule_dialog_does_lose_controls_when_the_rule_grows_so_the_ignored_test_is_not_vacuous()
{
    for (w, h) in SIZES {
        let lose_at = (0..30).find(|&n| {
            !unseen(
                &test_rule_with(n, 0, AudienceMode::Expert, Locale::En),
                Size::new(w, h),
            )
            .is_empty()
        });
        eprintln!(
            "TASK091 Test Rule loses a control at {w}x{h} with {lose_at:?} extra header conditions (the mock rule has 3 conditions)"
        );
        assert!(
            lose_at.is_some(),
            "{w}x{h}: the dialog no longer loses a control — this test and the ignored one need revisiting"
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
    let win = Size::new(1040.0, 700.0);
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
