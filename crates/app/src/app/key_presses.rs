//! Task 087 (D-75): tests that PRESS a key, not tests that send the message a
//! key would produce.
//!
//! `Message::EnterPressed` arrives from `global_key_message`, the function the
//! subscription's `listen_with` closure calls with every keyboard event. These
//! tests build the `iced::Event` a keyboard delivers, run it through that same
//! function, and hand whatever it returns to `update`, so the chain
//! key → message → effect is exercised as one thing. (The closure itself, and
//! the OS delivering the event to it, cannot be called from a test; that part
//! is the rig's, and the instrumented count in task 087's evidence shows it is
//! one message per physical press.)
//!
//! A test that calls `update(Message::EnterPressed)` is not one of these: it
//! starts after the step where a key can be counted twice, mapped to the wrong
//! message, or gated away.

use super::*;
use crate::message::{ConfirmAction, Message};
use crate::regions::{Region, WizardField, WorkspaceMenuField};
use iced::keyboard::{Key, Modifiers, key::Named};

fn key_event(named: Named, repeat: bool) -> iced::Event {
    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key: Key::Named(named),
        modified_key: Key::Named(named),
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
        text: None,
        repeat,
    })
}

/// One physical press (or one auto-repeat of a held key): the event goes
/// through `global_key_message` with the status an unfocused widget tree
/// reports, and the message it yields, if any, goes to `update`. Returns how
/// many messages the key produced.
fn press_with(a: &mut App, named: Named, repeat: bool) -> usize {
    match global_key_message(&key_event(named, repeat), iced::event::Status::Ignored) {
        Some(message) => {
            a.update(message);
            1
        }
        None => 0,
    }
}

fn press(a: &mut App, named: Named) {
    assert_eq!(
        press_with(a, named, false),
        1,
        "{named:?} must be one message"
    );
}

/// Tab until the region cursor is on `want`, asserting every step moved it:
/// a press that goes nowhere must fail here, not three presses later.
fn tab_to(a: &mut App, want: Region) {
    for _ in 0..16 {
        if a.focused_region == Some(want) {
            return;
        }
        let before = a.focused_region;
        press(a, Named::Tab);
        assert_ne!(
            (a.focused_region, a.view),
            (before, AppView::Welcome),
            "Tab did not move the region cursor (stayed on {before:?})"
        );
    }
    assert_eq!(a.focused_region, Some(want), "Tab never reached {want:?}");
}

fn expert_in_a_dirty_workspace() -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    assert_eq!(a.view, AppView::Workspace, "setup");
    // The mock's open workspace carries unsaved edits from the start (the top
    // bar says "Unsaved (1)"); the rig relies on it too: Create asks first.
    assert!(
        a.requires_workspace_confirmation(),
        "setup: the workspace must be dirty"
    );
    a
}

// ── The input layer: one press is one message ────────────────────────────

#[test]
fn one_press_of_return_is_one_message_and_a_held_return_is_the_same_message_again() {
    // The count the task asked for, as a test: an Enter event yields exactly
    // one `EnterPressed`, whether it is a first press or an auto-repeat. The
    // application cannot tell them apart — `global_key_message` ignores
    // `repeat` — which is what makes a held Return a stream of full
    // activations (see the held-key tests below).
    let fresh = global_key_message(
        &key_event(Named::Enter, false),
        iced::event::Status::Ignored,
    );
    let repeat = global_key_message(&key_event(Named::Enter, true), iced::event::Status::Ignored);
    assert!(matches!(fresh, Some(Message::EnterPressed)));
    assert!(matches!(repeat, Some(Message::EnterPressed)));
}

// ── D-75: the workspace menu left open ───────────────────────────────────

/// Return and Tab all the way: workspace → switcher menu → "Open another
/// workspace" → Dashboard → "Create new workspace" → wizard → Create →
/// "unsaved edits will be lost" → Proceed. The rig drove exactly this; so does
/// a person with a mouse.
fn walk_to_a_created_workspace_by_keys(a: &mut App) {
    // The switcher, then its menu.
    tab_to(a, Region::TopBar(crate::regions::TopBarField::Switcher));
    press(a, Named::Enter);
    assert!(
        a.workspace_menu_open,
        "Return on the switcher opens the menu"
    );
    // "Open another workspace" is a stop of the menu's own region.
    tab_to(a, Region::WorkspaceMenu(WorkspaceMenuField::Open));
    press(a, Named::Enter);
    assert_eq!(
        a.view,
        AppView::Dashboard,
        "Return on Open goes to the Dashboard"
    );
    // The Dashboard's Create button, then the wizard.
    tab_to(a, Region::DashboardCreate);
    press(a, Named::Enter);
    assert_eq!(
        a.view,
        AppView::Wizard,
        "Return on Create goes to the wizard"
    );
    a.update(Message::WizardSetName("Shop".into()));
    tab_to(a, Region::Wizard(WizardField::Create));
    press(a, Named::Enter);
    assert!(
        a.confirm_dialog.is_some(),
        "Create asks first, the open workspace has unsaved edits"
    );
    // The dialog opens on Cancel; Down reaches Proceed.
    press(a, Named::ArrowDown);
    press(a, Named::Enter);
    assert!(
        a.confirm_dialog.is_none(),
        "Return on Proceed closes the dialog"
    );
    assert_eq!(a.view, AppView::Workspace, "the new workspace is open");
}

#[test]
#[ignore = "D-75 is open: red until the fix. Task 087 investigates and stops; run with --ignored to see it fail"]
fn a_workspace_made_through_the_menu_and_the_wizard_opens_with_no_menu_over_it() {
    let mut a = expert_in_a_dirty_workspace();
    walk_to_a_created_workspace_by_keys(&mut a);
    assert_eq!(
        a.topmost_overlay(),
        None,
        "nothing was asked to open the menu in the new workspace"
    );
    assert!(!a.workspace_menu_open);
}

#[test]
#[ignore = "D-75 is open: red until the fix. The same defect as above, found at the message instead of the key"]
fn leaving_the_workspace_through_its_menu_closes_the_menu() {
    // Where the stale flag comes from: the menu's own "Open another workspace"
    // and "Create new workspace" leave the workspace view without closing the
    // menu, so the flag outlives the screen it belonged to.
    for leave in [Message::GoDashboard, Message::GoWizard] {
        let mut a = expert_in_a_dirty_workspace();
        a.update(Message::ToggleWorkspaceMenu);
        assert!(a.workspace_menu_open, "setup");
        a.update(leave.clone());
        assert!(
            !a.workspace_menu_open,
            "{leave:?} left the workspace and left its menu open behind it"
        );
    }
}

// ── What does pass today: the path without the menu ──────────────────────

#[test]
fn a_workspace_made_through_the_wizard_without_the_menu_has_no_menu_over_it() {
    // Same wizard, same dialog, same Return on Proceed, but reached from the
    // Dashboard that follows a first launch, not through the workspace menu.
    // This is what task 083's reducer check established and it is true; the
    // defect is only on the path through the menu.
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::GoDashboard);
    tab_to(&mut a, Region::DashboardCreate);
    press(&mut a, Named::Enter);
    assert_eq!(a.view, AppView::Wizard);
    a.update(Message::WizardSetName("Shop".into()));
    tab_to(&mut a, Region::Wizard(WizardField::Create));
    press(&mut a, Named::Enter);
    // Nothing open, so no confirmation: Create goes straight through.
    assert!(a.confirm_dialog.is_none());
    assert_eq!(a.view, AppView::Workspace);
    assert_eq!(a.topmost_overlay(), None);
}

#[test]
fn a_confirm_request_is_still_raised_by_the_same_action_so_the_walk_above_is_the_dialog_path() {
    // Guard on the walk, not on the application: the dirty workspace really
    // does ask, so the dialog step in the walk is the one the rig takes.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::ConfirmRequest(ConfirmAction::CreateWorkspace));
    assert!(a.confirm_dialog.is_some());
}

// ── The same sweep task 087 ran live, as presses ─────────────────────────
// (Task 087 item 3: the confirm dialog is one dismissal among several. These
// are the others, with the answer recorded: one Return, one effect.)

#[test]
fn a_return_in_the_palette_runs_the_selected_command_exactly_once() {
    // The theme cycles through four states, so "twice" lands two steps on, not
    // back where it started: the test names the exact state one run gives.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::ToggleCommandPalette);
    a.update(Message::PaletteQuery("toggle theme".into()));
    a.command_palette.selected = Some(0);
    let once = a.theme_choice.toggle();
    press(&mut a, Named::Enter);
    assert_eq!(
        a.theme_choice, once,
        "one Return must run the command once: one step round the theme cycle"
    );
}

#[test]
fn a_return_on_test_rules_default_runs_the_test_once_and_the_dialog_stays_for_the_result() {
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::TestRuleOpen);
    assert!(a.test_rule.open, "setup");
    let before = a.test_rule.result.clone();
    press(&mut a, Named::Enter);
    assert_ne!(a.test_rule.result, before, "Return ran the test");
    assert!(
        a.test_rule.open,
        "the dialog stays: the result is what it is for"
    );
}

#[test]
fn a_return_after_escape_activates_nothing_behind_the_dismissed_overlay() {
    // Escape closes Test Rule; the Return that follows must not reach the
    // stale region cursor (it still names Test Rule's Run) or anything under it.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::TestRuleOpen);
    press(&mut a, Named::Escape);
    assert!(!a.test_rule.open, "Escape closed Test Rule");
    let (view, tab, menu, result) = (
        a.view,
        a.tab,
        a.workspace_menu_open,
        a.test_rule.result.clone(),
    );
    press(&mut a, Named::Enter);
    assert_eq!(
        (
            a.view,
            a.tab,
            a.workspace_menu_open,
            a.test_rule.result.clone()
        ),
        (view, tab, menu, result),
        "the Return found nothing to activate"
    );
    assert!(!a.test_rule.open && a.topmost_overlay().is_none());
}

// ── Held keys (task 087 item 2) ──────────────────────────────────────────

#[test]
fn no_number_of_repeated_returns_ever_proceeds_a_confirm_dialog() {
    // A held Return arrives as `repeat: true` events, each a full
    // `EnterPressed`. The dialog opens on Cancel, so however long the key is
    // held, the repeats only ever cancel and re-ask: the destructive action
    // needs a deliberate Down. That is the safety property; what a hold DOES
    // do (the dialog blinking open and shut) is recorded in the task's report,
    // not pinned here as if it were wanted.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::GoWizard);
    a.update(Message::WizardSetName("Shop".into()));
    tab_to(&mut a, Region::Wizard(WizardField::Create));
    press(&mut a, Named::Enter);
    for _ in 0..200 {
        assert_eq!(press_with(&mut a, Named::Enter, true), 1);
        assert_eq!(
            a.view,
            AppView::Wizard,
            "a repeat proceeded: the wizard was left"
        );
    }
}
