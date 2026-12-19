//! Task 070 (D-24's scope half): Discard discards what the drawer lists.
//!
//! The case the register was opened on is the first test: a dirty rule set
//! listed in the drawer, which Discard used to leave exactly where it was.

use super::*;
use crate::message::Message;
use crate::shell::bottom_drawer::save_diff_total;
use iced::widget::text_editor::Content;

fn expert() -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    assert_eq!(a.view, AppView::Workspace, "test setup sanity");
    a
}

type RuleShape = (NodeId, String, String);
type SetShape = (apimokka_model::RuleSetId, String, Vec<RuleShape>);

/// Every rule set and rule, with ids and the text a user would see.
fn shape(a: &App) -> Vec<SetShape> {
    a.snapshot
        .as_ref()
        .unwrap()
        .rule_sets
        .iter()
        .map(|set| {
            (
                set.id,
                set.file.path.clone(),
                set.rules
                    .iter()
                    .map(|rule| {
                        (
                            rule.id,
                            rule.payload.url_path.clone(),
                            rule.payload.respond.text.clone(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

fn discard(a: &mut App) {
    a.update(Message::ConfirmRequest(
        crate::message::ConfirmAction::DiscardChanges,
    ));
    a.update(Message::ConfirmProceed);
}

#[test]
fn a_dirty_rule_set_the_drawer_lists_is_gone_after_discard() {
    // The register's case: the mock opens with `main.toml` listed as unsaved.
    let mut a = expert();
    assert!(save_diff_total(&a) > 0, "setup sanity: the drawer lists it");
    assert!(a.dirty_count > 0);
    discard(&mut a);
    assert_eq!(save_diff_total(&a), 0, "nothing left to list");
    assert_eq!(a.dirty_count, 0);
    assert!(
        a.snapshot
            .as_ref()
            .unwrap()
            .latest()
            .dirty_files()
            .is_empty()
    );
}

#[test]
fn discard_returns_the_workspace_to_the_last_save_with_every_id() {
    let mut a = expert();
    // Establish a saved baseline, then make the three kinds of change.
    a.update(Message::Save);
    assert_eq!(save_diff_total(&a), 0, "setup sanity");
    let saved = shape(&a);
    let set = saved[0].0;
    let edited = saved[0].2[0].0;

    a.update(Message::SelectRule(edited));
    a.update(Message::RuleSetUrlPath("/edited-since-the-save".into()));
    a.update(Message::AddRule(set));
    let added = a.snapshot.as_ref().unwrap().rule_sets[0]
        .rules
        .iter()
        .map(|rule| rule.id)
        .find(|id| !saved[0].2.iter().any(|(saved_id, ..)| saved_id == id))
        .expect("a rule was added");
    let deleted = saved[0].2.last().unwrap().0;
    assert_ne!(deleted, edited, "setup sanity: two distinct saved rules");
    a.update(Message::DeleteRule(deleted));
    assert_ne!(shape(&a), saved, "setup sanity: it is dirty");
    assert!(save_diff_total(&a) > 0);

    discard(&mut a);

    assert_eq!(shape(&a), saved, "content and every id, as at the save");
    let live = shape(&a);
    assert!(
        live[0].2.iter().all(|(id, ..)| *id != added),
        "the added rule is gone"
    );
    assert!(
        live[0].2.iter().any(|(id, ..)| *id == deleted),
        "the deleted rule is back as the same rule"
    );
    assert_eq!(save_diff_total(&a), 0);
}

#[test]
fn undo_after_a_discard_does_nothing_rather_than_resurrecting_a_ghost() {
    let mut a = expert();
    a.update(Message::Save);
    let rule = shape(&a)[0].2[0].0;
    a.update(Message::SelectRule(rule));
    a.update(Message::RuleSetUrlPath("/typed".into()));
    a.update(Message::DeleteRule(rule));
    assert!(!a.undo_stack().is_empty(), "setup sanity: there is history");

    discard(&mut a);
    let after = shape(&a);
    assert!(
        a.undo_stack().is_empty(),
        "the history describes nothing now"
    );
    assert!(a.redo_stack().is_empty());

    a.update(Message::Undo);
    a.update(Message::UndoLast);
    a.update(Message::Redo);
    assert_eq!(shape(&a), after, "Undo and Redo have nothing to re-apply");
    assert_eq!(save_diff_total(&a), 0, "and nothing became unsaved again");
}

#[test]
fn the_selection_clears_when_the_selected_rule_no_longer_exists() {
    let mut a = expert();
    a.update(Message::Save);
    let set = shape(&a)[0].0;
    a.update(Message::AddRule(set));
    let added = a.snapshot.as_ref().unwrap().rule_sets[0]
        .rules
        .last()
        .unwrap()
        .id;
    a.update(Message::SelectRule(added));
    assert_eq!(a.selection.rule, Some(added), "setup sanity");

    discard(&mut a);
    assert_eq!(a.selection.rule, None, "cleared, not moved to a neighbour");
    assert_eq!(a.selection.rule_set, Some(set), "its rule set still exists");
}

#[test]
fn one_action_reverts_the_workspace_files_and_the_fallback_drafts() {
    let mut a = expert();
    a.update(Message::Save);
    let saved = shape(&a);
    let path = a.snapshot.as_ref().unwrap().fallback_files[0].path.clone();
    let before = a.fallback_saved.get(&path).cloned().unwrap_or_default();
    a.fallback_drafts
        .insert(path.clone(), Content::with_text("{\"x\":1}"));
    a.recompute_dirty();
    let rule = saved[0].2[0].0;
    a.update(Message::SelectRule(rule));
    a.update(Message::RuleSetUrlPath("/also-edited".into()));
    assert!(a.is_fallback_dirty(&path), "setup sanity");
    assert_eq!(a.dirty_count, 2, "one rule set file and one fallback file");

    discard(&mut a);
    assert_eq!(shape(&a), saved);
    assert_eq!(a.fallback_drafts[&path].text(), before);
    assert!(!a.is_fallback_dirty(&path));
    assert_eq!(a.dirty_count, 0);
}

#[test]
fn the_rule_editor_shows_the_saved_text_not_the_discarded_draft() {
    let mut a = expert();
    a.update(Message::Save);
    let rule = shape(&a)[0].2[0].0;
    let saved_path = shape(&a)[0].2[0].1.clone();
    a.update(Message::SelectRule(rule));
    a.update(Message::RuleSetUrlPath("/typed-and-discarded".into()));
    discard(&mut a);
    let session = a.snapshot.as_ref().unwrap();
    assert!(
        session.rule_drafts.is_empty(),
        "no draft outlives the work it described"
    );
    assert_eq!(shape(&a)[0].2[0].1, saved_path);
}
