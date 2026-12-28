//! Boundary decision: single-responsibility — tests that drive the application
//! through the keyboard path (`global_key_message` → `update`) and the invariant
//! that an overlay belongs to the screen it was opened over (D-75, D-84); they
//! share one set of key helpers and cannot be split without copying them.
//!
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
fn one_press_of_return_is_one_message_and_a_repeat_of_it_is_none() {
    // The count task 087 took live, as a test: an Enter event yields exactly
    // one `EnterPressed`. And (task 089, D-84) only the first event of a
    // press: an auto-repeat of a held Return is no message at all.
    let fresh = global_key_message(
        &key_event(Named::Enter, false),
        iced::event::Status::Ignored,
    );
    let repeat = global_key_message(&key_event(Named::Enter, true), iced::event::Status::Ignored);
    assert!(matches!(fresh, Some(Message::EnterPressed)));
    assert!(
        repeat.is_none(),
        "a held Return must not be a stream of activations"
    );
}

#[test]
fn an_activation_key_ignores_repeat_and_a_navigation_key_keeps_it() {
    // The rule, both halves (task 089): Enter is activation and takes the
    // first event only; moving keys keep repeating, or holding Down in a list
    // would stop working. Space is not mapped globally today: it yields
    // nothing either way, so it cannot become an activation without this test
    // being edited next to the new arm.
    for repeat in [false, true] {
        for moving in [
            Named::ArrowUp,
            Named::ArrowDown,
            Named::ArrowLeft,
            Named::ArrowRight,
            Named::Tab,
        ] {
            assert!(
                global_key_message(&key_event(moving, repeat), iced::event::Status::Ignored)
                    .is_some(),
                "{moving:?} (repeat: {repeat}) must keep working: repeat is for moving"
            );
        }
        assert!(
            global_key_message(
                &key_event(Named::Space, repeat),
                iced::event::Status::Ignored
            )
            .is_none(),
            "Space is not an activation key today; map it and the rule applies (repeat: {repeat})"
        );
    }
    assert!(
        global_key_message(&key_event(Named::Enter, true), iced::event::Status::Ignored).is_none()
    );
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
    // Before task 089 every repeat was a full `EnterPressed`, and the dialog
    // (which opens on Cancel) only ever cancelled and re-asked: the
    // destructive action needed a deliberate Down. Now repeats are nothing at
    // all; this stays as the safety property, whichever way the rule moves.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::GoWizard);
    a.update(Message::WizardSetName("Shop".into()));
    tab_to(&mut a, Region::Wizard(WizardField::Create));
    press(&mut a, Named::Enter);
    for _ in 0..200 {
        press_with(&mut a, Named::Enter, true);
        assert_eq!(
            a.view,
            AppView::Wizard,
            "a repeat proceeded: the wizard was left"
        );
    }
}

#[test]
fn a_held_return_raises_the_confirm_dialog_once_and_leaves_it_up() {
    // D-84, the blink: a hold used to open and cancel the dialog on every
    // repeat, ending open or shut by the parity of the count. Held on Create:
    // one dialog, still up after any number of repeats.
    for repeats in [0, 1, 2, 3, 22, 23, 24] {
        let mut a = expert_in_a_dirty_workspace();
        a.update(Message::GoWizard);
        a.update(Message::WizardSetName("Shop".into()));
        tab_to(&mut a, Region::Wizard(WizardField::Create));
        press(&mut a, Named::Enter);
        assert!(
            a.confirm_dialog.is_some(),
            "the first Return raises the dialog"
        );
        for _ in 0..repeats {
            press_with(&mut a, Named::Enter, true);
        }
        assert!(
            a.confirm_dialog.is_some(),
            "after {repeats} repeats the dialog must still be up, not blinked away"
        );
        assert_eq!(a.view, AppView::Wizard);
    }
}

// ── Task 089: an overlay belongs to its screen ──────────────────────────

/// Every overlay the application has. The match has no wildcard: a new
/// `Overlay` variant does not compile until it is named here, and naming it
/// here puts it under the invariant test below.
fn every_overlay() -> Vec<Overlay> {
    let all = vec![
        Overlay::ModePicker,
        Overlay::ConfirmDialog,
        Overlay::CommandPalette,
        Overlay::TestRule,
        Overlay::PathAssistant,
        Overlay::WorkspaceMenu,
        Overlay::Drawer,
    ];
    for overlay in &all {
        match overlay {
            Overlay::ModePicker
            | Overlay::ConfirmDialog
            | Overlay::CommandPalette
            | Overlay::TestRule
            | Overlay::PathAssistant
            | Overlay::WorkspaceMenu
            | Overlay::Drawer => {}
        }
    }
    all
}

/// Whether the overlay is open, whatever else is above it. No wildcard.
fn is_open(a: &App, overlay: Overlay) -> bool {
    match overlay {
        Overlay::ModePicker => a.audience_mode.is_none(),
        Overlay::ConfirmDialog => a.confirm_dialog.is_some(),
        Overlay::CommandPalette => a.command_palette.open,
        Overlay::TestRule => a.test_rule.open,
        Overlay::PathAssistant => a.path_assistant.open,
        Overlay::WorkspaceMenu => a.workspace_menu_open,
        Overlay::Drawer => a.drawer.is_some(),
    }
}

/// Opens one overlay over the workspace the way the application does. No
/// wildcard. `ModePicker` cannot be opened over a workspace (it is the state
/// before any screen) and says so by returning false.
fn open_over_workspace(a: &mut App, overlay: Overlay) -> bool {
    match overlay {
        Overlay::ModePicker => return false,
        Overlay::ConfirmDialog => a.update(Message::ConfirmRequest(ConfirmAction::LeaveWorkspace)),
        Overlay::CommandPalette => a.update(Message::ToggleCommandPalette),
        Overlay::TestRule => a.update(Message::TestRuleOpen),
        Overlay::PathAssistant => a.update(Message::PathAssistantOpen(0)),
        Overlay::WorkspaceMenu => a.update(Message::ToggleWorkspaceMenu),
        Overlay::Drawer => a.update(Message::OpenSaveDiffDrawer),
    }
    is_open(a, overlay)
}

#[test]
fn every_overlay_is_either_scoped_to_the_workspace_or_named_as_not_belonging_to_a_screen() {
    // The classification the invariant rests on. A new overlay has to be put
    // in one of the two lists, by name, to pass.
    for overlay in every_overlay() {
        let scoped = Overlay::WORKSPACE_SCOPED.contains(&overlay);
        let belongs_to_no_screen = matches!(overlay, Overlay::ModePicker | Overlay::ConfirmDialog);
        assert!(
            scoped ^ belongs_to_no_screen,
            "{overlay:?} must be exactly one of: workspace-scoped (closed when the view leaves \
             the workspace) or named as belonging to no one screen"
        );
    }
}

#[test]
fn no_workspace_scoped_overlay_is_left_open_when_the_view_leaves_the_workspace() {
    // The invariant, over every overlay and every way out, read from the rule
    // (`Overlay::WORKSPACE_SCOPED`) rather than from a list of flags here.
    // "Every way out" includes forcing `view` directly: the invariant is about
    // the state after ANY message, so a leaving message that does not exist yet
    // is covered too.
    type Leave = (&'static str, fn(&mut App));
    let leaves: [Leave; 4] = [
        ("GoDashboard", |a| a.update(Message::GoDashboard)),
        ("GoWizard", |a| a.update(Message::GoWizard)),
        ("Leave + Proceed", |a| {
            a.update(Message::ConfirmRequest(ConfirmAction::LeaveWorkspace));
            a.update(Message::ConfirmProceed);
        }),
        ("a view set by some future message", |a| {
            a.view = AppView::Dashboard;
            a.update(Message::DashSearch(String::new()));
        }),
    ];
    for overlay in every_overlay() {
        for (how, leave) in leaves {
            let mut a = expert_in_a_dirty_workspace();
            if !open_over_workspace(&mut a, overlay) {
                continue; // cannot be open over a workspace at all (the mode picker)
            }
            leave(&mut a);
            assert_ne!(
                a.view,
                AppView::Workspace,
                "setup: {how} left the workspace"
            );
            if Overlay::WORKSPACE_SCOPED.contains(&overlay) {
                assert!(
                    !is_open(&a, overlay),
                    "{overlay:?} is still open after {how} left the workspace"
                );
            }
        }
    }
}

#[test]
fn the_confirm_dialog_is_not_closed_by_the_screen_it_is_raised_over_changing() {
    // The one overlay that deliberately outlives a screen change: Create asks
    // on the wizard, and Proceed's own message is what closes it.
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::GoWizard);
    a.update(Message::ConfirmRequest(ConfirmAction::CreateWorkspace));
    assert!(a.confirm_dialog.is_some());
    a.update(Message::DashSearch(String::new()));
    assert!(
        a.confirm_dialog.is_some(),
        "a dialog raised over the wizard stays"
    );
}

// ── Task 089 item 1: which overlays can a person have open while leaving? ──

/// The event the keyboard sends for the K key with `modifiers` held.
fn palette_key(modifiers: Modifiers) -> iced::Event {
    iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key: Key::Character("k".into()),
        modified_key: Key::Character("k".into()),
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    })
}

/// The modifier a person on `platform` holds for an accelerator.
fn primary_for(platform: crate::accelerator::Platform) -> Modifiers {
    match platform {
        crate::accelerator::Platform::MacOs => Modifiers::LOGO,
        crate::accelerator::Platform::Other => Modifiers::CTRL,
    }
}

#[test]
fn the_palette_key_is_ctrl_k_off_macos_and_command_k_on_it_and_not_the_other_way_round() {
    // Task 093 (D-89). Both branches from ONE host, through the same function
    // a key press travels (`global_key_message_on`), not the table alone:
    // a test that sends whichever modifier its own platform wants proves the
    // platform it runs on and nothing else.
    use crate::accelerator::Platform::{MacOs, Other};
    let ignored = iced::event::Status::Ignored;
    let opens = |modifiers, platform| {
        matches!(
            global_key_message_on(&palette_key(modifiers), ignored, platform),
            Some(Message::ToggleCommandPalette)
        )
    };
    assert!(opens(Modifiers::CTRL, Other), "Ctrl+K opens it off macOS");
    assert!(opens(Modifiers::LOGO, MacOs), "⌘K opens it on macOS");
    assert!(
        !opens(Modifiers::LOGO, Other),
        "⌘K (the Windows/Super key) is not the palette off macOS"
    );
    assert!(
        !opens(Modifiers::CTRL, MacOs),
        "Ctrl+K is not the palette on macOS: that is what the old test sent"
    );
    // And the runtime wrapper is the host's own platform, nothing else.
    let host = crate::accelerator::Platform::current();
    assert!(
        matches!(
            global_key_message(&palette_key(primary_for(host)), ignored),
            Some(Message::ToggleCommandPalette)
        ),
        "the app's own entry point takes this host's primary modifier"
    );
}

#[test]
fn the_drawer_can_be_open_while_leaving_so_the_fix_is_user_facing_for_it() {
    // YES, by keys only: the drawer ranks BELOW the workspace menu, and the
    // palette's own "Switch workspace" row opens the menu over it. Path:
    // drawer open -> Ctrl+K -> "switch workspace" -> Return (menu over drawer)
    // -> Tab to "Open another workspace" -> Return (the Dashboard).
    let mut a = expert_in_a_dirty_workspace();
    a.update(Message::OpenSaveDiffDrawer);
    assert!(a.drawer.is_some());
    // The palette key, as THIS host's keyboard sends it. The primary modifier
    // is Ctrl everywhere but macOS, where it is ⌘ (`accelerator.rs`), so the
    // test asks the same question the app does instead of hard-coding one
    // platform's answer (task 093, D-89: a hard-coded Ctrl made the macOS leg
    // red since `918d18d`).
    let platform = crate::accelerator::Platform::current();
    let m = global_key_message_on(
        &palette_key(primary_for(platform)),
        iced::event::Status::Ignored,
        platform,
    )
    .expect("the primary modifier + K is the palette");
    a.update(m);
    assert!(a.command_palette.open, "the palette opens over the drawer");
    a.update(Message::PaletteQuery("switch workspace".into()));
    a.command_palette.selected = Some(0);
    press(&mut a, Named::Enter);
    assert_eq!(
        a.topmost_overlay(),
        Some(Overlay::WorkspaceMenu),
        "the menu is now over the drawer"
    );
    assert!(
        a.drawer.is_some(),
        "…and the drawer is still open under it: reachable"
    );
    tab_to(&mut a, Region::WorkspaceMenu(WorkspaceMenuField::Open));
    press(&mut a, Named::Enter);
    assert_eq!(a.view, AppView::Dashboard);
    assert!(
        a.drawer.is_none(),
        "the drawer does not follow the user off the workspace"
    );
}

#[test]
fn the_palette_test_rule_and_path_assistant_cannot_be_open_while_leaving_today() {
    // NO, and here is why: every way out of the workspace is an item of the
    // workspace menu (`GoDashboard` / `GoWizard`; `GoWelcome` has no sender in
    // production code), and the menu is drawn and reachable only when it is
    // the topmost overlay. These three outrank it: while one is open the menu's
    // items are neither drawn (`shell::view::view` attaches one overlay per
    // frame) nor in the keyboard order. UNREACHABLE TODAY; the invariant
    // clears them anyway, and this test is not a claim of a user-facing fix.
    for overlay in [
        Overlay::CommandPalette,
        Overlay::TestRule,
        Overlay::PathAssistant,
    ] {
        let mut a = expert_in_a_dirty_workspace();
        a.update(Message::ToggleWorkspaceMenu);
        assert!(
            open_over_workspace(&mut a, overlay),
            "setup: {overlay:?} opens"
        );
        assert_ne!(
            a.topmost_overlay(),
            Some(Overlay::WorkspaceMenu),
            "{overlay:?} outranks the menu, so the menu is not what is on top"
        );
        let order = Region::order_for(&a);
        assert!(
            !order.iter().any(|r| matches!(
                r,
                Region::WorkspaceMenu(WorkspaceMenuField::Open | WorkspaceMenuField::Create)
            )),
            "with {overlay:?} on top the menu's exits are not in the keyboard order: {order:?}"
        );
    }
}
