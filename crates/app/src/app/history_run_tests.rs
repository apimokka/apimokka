//! Task 071 (D-48): a run of typing is one undo entry, by field identity.
//!
//! A new entry merges into the one on top when both describe the same field of
//! the same node and nothing else has touched the history in between. There
//! is no timer and no focus hook, so every test here is deterministic.

use super::*;
use crate::message::Message;
use apimokka_model::{BodyOp, RuleSetId};

fn expert() -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    assert_eq!(a.view, AppView::Workspace, "test setup sanity");
    a
}

fn with_selected_rule() -> (App, NodeId) {
    let mut a = expert();
    let rule = a.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    a.update(Message::SelectRule(rule));
    (a, rule)
}

fn depth(a: &App) -> usize {
    a.undo_stack().len()
}

fn payload(a: &App, rule: NodeId) -> apimokka_model::RulePayload {
    a.snapshot
        .as_ref()
        .unwrap()
        .rule_sets
        .iter()
        .flat_map(|set| set.rules.iter())
        .find(|candidate| candidate.id == rule)
        .map(|rule| rule.payload.clone())
        .unwrap()
}

/// Weight and priority live in the session's prototype state, not the port.
fn extras(a: &App, rule: NodeId) -> workspace_session::RulePrototype {
    a.snapshot
        .as_ref()
        .unwrap()
        .prototype
        .rule_extras
        .get(&rule)
        .cloned()
        .unwrap_or_default()
}

/// Type `text` one character at a time, the way a field commits: the whole
/// text so far, each time.
fn type_through(a: &mut App, text: &str, message: impl Fn(String) -> Message) {
    let mut so_far = String::new();
    for character in text.chars() {
        so_far.push(character);
        a.update(message(so_far.clone()));
    }
}

// ── One entry per run, per field family ────────────────────────────────────

#[test]
fn a_run_in_the_url_path_is_one_entry_and_undo_restores_the_start() {
    let (mut a, rule) = with_selected_rule();
    let start = payload(&a, rule).url_path;
    let before = depth(&a);
    type_through(&mut a, "/orders/17", Message::RuleSetUrlPath);
    assert_eq!(depth(&a), before + 1, "ten keystrokes, one entry");
    assert_eq!(payload(&a, rule).url_path, "/orders/17");

    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).url_path, start, "as before the run began");
    assert_eq!(depth(&a), before);
    a.update(Message::Redo);
    assert_eq!(payload(&a, rule).url_path, "/orders/17", "redo is the end");
}

#[test]
fn a_run_in_the_delay_is_one_entry() {
    let (mut a, rule) = with_selected_rule();
    let start = payload(&a, rule).respond.delay_milliseconds;
    let before = depth(&a);
    type_through(&mut a, "1500", Message::RespondSetDelay);
    assert_eq!(depth(&a), before + 1);
    assert_eq!(payload(&a, rule).respond.delay_milliseconds, 1500);
    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).respond.delay_milliseconds, start);
}

#[test]
fn a_run_in_the_response_body_is_one_entry() {
    let (mut a, rule) = with_selected_rule();
    let start = payload(&a, rule).respond.text.clone();
    let before = depth(&a);
    type_through(&mut a, "{\"ok\":true}", Message::RespondSetText);
    assert_eq!(depth(&a), before + 1);
    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).respond.text, start);
}

#[test]
fn a_run_in_the_weight_is_one_entry() {
    let (mut a, rule) = with_selected_rule();
    let before = depth(&a);
    type_through(&mut a, "123", Message::RuleWeightChanged);
    assert_eq!(depth(&a), before + 1);
    assert_eq!(extras(&a, rule).weight, Some(123));
    a.update(Message::Undo);
    assert_ne!(extras(&a, rule).weight, Some(123));
    assert_eq!(depth(&a), before);
}

#[test]
fn a_run_in_the_priority_is_one_entry() {
    let (mut a, rule) = with_selected_rule();
    let before = depth(&a);
    type_through(&mut a, "42", Message::RulePriorityChanged);
    assert_eq!(depth(&a), before + 1);
    assert_eq!(extras(&a, rule).priority, Some(42));
    a.update(Message::Undo);
    assert_ne!(extras(&a, rule).priority, Some(42));
}

// ── The loss the register describes ────────────────────────────────────────

#[test]
fn sixty_keystrokes_no_longer_evict_a_structural_entry() {
    let (mut a, rule) = with_selected_rule();
    // A structural entry first: add a rule set, then delete it.
    a.update(Message::AddRuleSet);
    let added: RuleSetId = a
        .snapshot
        .as_ref()
        .unwrap()
        .rule_sets
        .last()
        .map(|set| set.id)
        .unwrap();
    let sets = a.snapshot.as_ref().unwrap().rule_sets.len();
    a.update(Message::DeleteRuleSet(added));
    a.update(Message::ConfirmProceed);
    assert_eq!(
        a.snapshot.as_ref().unwrap().rule_sets.len(),
        sets - 1,
        "setup sanity: the rule set is deleted"
    );
    assert!(matches!(
        a.undo_stack().last(),
        Some(HistoryEntry::RemovedSubtree { .. })
    ));
    a.update(Message::SelectRule(rule));

    // Sixty characters into a response body: sixty stored values.
    let body = "x".repeat(60);
    type_through(&mut a, &body, Message::RespondSetText);
    assert_eq!(payload(&a, rule).respond.text, body);

    a.update(Message::Undo); // the whole run
    assert_ne!(payload(&a, rule).respond.text, body, "the typing is undone");
    a.update(Message::Undo); // the deletion, still reachable
    assert_eq!(
        a.snapshot.as_ref().unwrap().rule_sets.len(),
        sets,
        "the deleted rule set is back: it was not pushed off the end"
    );
}

// ── What ends a run ────────────────────────────────────────────────────────

#[test]
fn another_field_ends_the_run_and_coming_back_starts_a_new_one() {
    let (mut a, _) = with_selected_rule();
    let before = depth(&a);
    type_through(&mut a, "/a", Message::RuleSetUrlPath);
    type_through(&mut a, "12", Message::RespondSetDelay);
    type_through(&mut a, "/ab", Message::RuleSetUrlPath);
    assert_eq!(depth(&a), before + 3, "path, delay, path: three runs");
}

#[test]
fn a_different_node_ends_the_run() {
    let (mut a, rule) = with_selected_rule();
    let other = a.snapshot.as_ref().unwrap().rule_sets[0]
        .rules
        .iter()
        .map(|rule| rule.id)
        .find(|id| *id != rule)
        .expect("the seed has a second rule");
    let before = depth(&a);
    type_through(&mut a, "/one", Message::RuleSetUrlPath);
    a.update(Message::SelectRule(other));
    type_through(&mut a, "/two", Message::RuleSetUrlPath);
    assert_eq!(depth(&a), before + 2, "same field, different rule");
}

#[test]
fn a_delete_between_two_runs_of_the_same_field_keeps_them_apart() {
    let (mut a, rule) = with_selected_rule();
    let doomed = a.snapshot.as_ref().unwrap().rule_sets[0]
        .rules
        .iter()
        .map(|rule| rule.id)
        .find(|id| *id != rule)
        .unwrap();
    let before = depth(&a);
    type_through(&mut a, "12", Message::RuleWeightChanged);
    a.update(Message::DeleteRule(doomed));
    type_through(&mut a, "123", Message::RuleWeightChanged);
    assert_eq!(depth(&a), before + 3, "weight, delete, weight");
}

#[test]
fn a_save_ends_the_run() {
    let (mut a, rule) = with_selected_rule();
    let before = depth(&a);
    type_through(&mut a, "/one", Message::RuleSetUrlPath);
    a.update(Message::Save);
    a.update(Message::RuleSetUrlPath("/one-and-more".into()));
    assert_eq!(depth(&a), before + 2, "the save was between them");
    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).url_path, "/one", "back to the saved text");
}

#[test]
fn an_undo_ends_the_run() {
    // Without this, typing after an Undo would merge into an older entry of
    // the same field that merely happens to be on top again.
    let (mut a, rule) = with_selected_rule();
    let before = depth(&a);
    a.update(Message::RuleSetUrlPath("/one".into())); // entry 1
    a.update(Message::Save); // ends the run
    a.update(Message::RuleSetUrlPath("/two".into())); // entry 2
    a.update(Message::Undo); // entry 2 gone; /one is on top again
    assert_eq!(depth(&a), before + 1);
    a.update(Message::RuleSetUrlPath("/three".into()));
    assert_eq!(depth(&a), before + 2, "its own entry, not entry 1 widened");
    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).url_path, "/one");
}

#[test]
fn a_discard_ends_the_run_and_leaves_no_history() {
    let (mut a, _) = with_selected_rule();
    type_through(&mut a, "/abc", Message::RuleSetUrlPath);
    a.update(Message::ConfirmRequest(
        crate::message::ConfirmAction::DiscardChanges,
    ));
    a.update(Message::ConfirmProceed);
    assert_eq!(depth(&a), 0);
    let rule = a.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    a.update(Message::SelectRule(rule));
    a.update(Message::RuleSetUrlPath("/fresh".into()));
    assert_eq!(depth(&a), 1);
}

// ── The fiddly case: a run that ends where it began ───────────────────────

#[test]
fn a_run_that_ends_where_it_began_is_not_kept() {
    // Implemented as: the entry is dropped when the merge returns the field to
    // its starting value, so an Undo never "undoes" nothing.
    let (mut a, rule) = with_selected_rule();
    let start = payload(&a, rule).url_path;
    let before = depth(&a);
    a.update(Message::RuleSetUrlPath(format!("{start}x")));
    assert_eq!(depth(&a), before + 1, "setup sanity: the first keystroke");
    a.update(Message::RuleSetUrlPath(start.clone()));
    assert_eq!(depth(&a), before, "back at the start: nothing to undo");
    assert_eq!(payload(&a, rule).url_path, start);

    // And the next run starts clean rather than extending a ghost.
    a.update(Message::RuleSetUrlPath("/next".into()));
    assert_eq!(depth(&a), before + 1);
    a.update(Message::Undo);
    assert_eq!(payload(&a, rule).url_path, start);
}

// ── The merged entry's shape ───────────────────────────────────────────────

#[test]
fn the_merged_entry_keeps_the_first_before_and_the_last_after() {
    let (mut a, rule) = with_selected_rule();
    let start = payload(&a, rule).url_path;
    type_through(&mut a, "/abc", Message::RuleSetUrlPath);
    let Some(HistoryEntry::RuleMatch {
        rule_id,
        before,
        after,
        ..
    }) = a.undo_stack().last().cloned()
    else {
        panic!("a URL path edit is a RuleMatch entry");
    };
    assert_eq!(rule_id, rule);
    assert_eq!(before.url_path(), Some(start.as_str()), "the original");
    assert_eq!(after.url_path(), Some("/abc"), "the latest");
}

#[test]
fn the_label_is_the_fields_own() {
    let (mut a, _) = with_selected_rule();
    type_through(&mut a, "/abc", Message::RuleSetUrlPath);
    assert_eq!(
        a.undo_stack().last().unwrap().banner_key(),
        apimokka_i18n::Key::UndoUrlPathEdited
    );
}

#[test]
fn a_condition_value_run_is_one_entry_and_a_different_part_is_not_merged() {
    // Body condition: the value field and the operator are different fields.
    let mut a = expert();
    let rule = a.snapshot.as_ref().unwrap().rule_sets[0].rules[2].id;
    a.update(Message::SelectRule(rule));
    let before = depth(&a);
    type_through(&mut a, "abc", |value| Message::BodySetValue {
        index: 0,
        value,
    });
    assert_eq!(depth(&a), before + 1, "one run in the value");
    a.update(Message::BodySetOp {
        index: 0,
        op: BodyOp::Contains,
    });
    assert_eq!(depth(&a), before + 2, "the operator is another field");
}

#[test]
fn an_entry_that_does_not_start_where_the_run_ended_is_not_merged() {
    // Continuity: the merged entry's before-value must be the value the field
    // had when the run began, so the next entry has to begin at the run's end.
    let (mut a, rule) = with_selected_rule();
    let respond = |text: &str| {
        apimokka_model::workspace_port::map_response(
            apimokka_model::ResponseMode::Inline,
            text,
            "",
            "200 OK",
            "",
        )
        .unwrap()
    };
    let before = depth(&a);
    a.push_undo(HistoryEntry::Respond {
        rule_id: rule,
        before: respond("a"),
        after: respond("ab"),
    });
    a.push_undo(HistoryEntry::Respond {
        rule_id: rule,
        before: respond("zz"), // not where the first one ended
        after: respond("zzz"),
    });
    assert_eq!(depth(&a), before + 2);
    a.push_undo(HistoryEntry::Respond {
        rule_id: rule,
        before: respond("zzz"),
        after: respond("zzzz"),
    });
    assert_eq!(depth(&a), before + 2, "this one does continue the run");
}
