//! Boundary decision: single-responsibility — task 070's revert
//! (`WorkspacePort::revert_unsaved`) and nothing else: one scenario per
//! identity case the task names, plus scope, runtime-pending and the
//! interaction with restored archives. Kept apart from `memory_tests.rs`,
//! which is already the largest file in the repository.

use super::*;
use crate::mock::minimal_workspace;
use crate::rule::{BodyOp, HeaderOp, UrlPathOp};

fn workspace() -> MemoryWorkspace {
    MemoryWorkspace::new(minimal_workspace("test", "127.0.0.1", 3000, false)).unwrap()
}

fn transaction(intent: EditIntent) -> EditTransaction {
    EditTransaction::new(vec![intent]).unwrap()
}

fn key(name: &str) -> SemanticCreationKey {
    SemanticCreationKey::new(name).unwrap()
}

fn rule_payload(path: &str, method: &str) -> RuleEditPayload {
    RuleEditPayload {
        rule_match: map_rule_match(path, Some(UrlPathOp::Equal), method).unwrap(),
        headers: CollectionEdit::Preserve,
        body: CollectionEdit::Preserve,
        respond: map_response(ResponseMode::Inline, "ok", "", "200 OK", "").unwrap(),
    }
}

fn respond(text: &str) -> RespondDefinition {
    map_response(ResponseMode::Inline, text, "", "200 OK", "").unwrap()
}

/// Everything about the rule sets that a revert must reproduce, ids included.
fn shape(snapshot: &PortSnapshot) -> Vec<String> {
    snapshot
        .workspace()
        .rule_sets
        .iter()
        .map(|set| {
            let rules = set
                .rules
                .iter()
                .map(|rule| {
                    let port = snapshot.rule(rule.id).unwrap();
                    format!(
                        "{} {:?} {:?} {:?} {:?}",
                        rule.id,
                        port.rule_match(),
                        port.respond(),
                        port.conditions()
                            .headers
                            .iter()
                            .map(|c| (c.id, c.condition.clone()))
                            .collect::<Vec<_>>(),
                        port.conditions()
                            .body
                            .iter()
                            .map(|c| (c.id, c.condition.clone()))
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>();
            format!("{} {} {:?}", set.id.0, set.file.path, rules)
        })
        .collect()
}

/// A saved workspace with one rule that has a header and a body condition, so
/// condition identities are in play. Saved, so it is the baseline.
fn saved_with_conditions() -> (MemoryWorkspace, NodeId, NodeId, NodeId) {
    let mut port = workspace();
    let rule = port.snapshot().rules()[0].rule_id();
    let header = port
        .apply(transaction(EditIntent::AddHeaderCondition {
            rule_id: rule,
            condition: map_header_condition("x-a", HeaderOp::Equal, "one").unwrap(),
            key: key("h"),
        }))
        .unwrap()
        .creations[0]
        .new_id;
    let body = port
        .apply(transaction(EditIntent::AddBodyCondition {
            rule_id: rule,
            condition: map_body_condition("a", BodyOp::Equal, "one").unwrap(),
            key: key("b"),
        }))
        .unwrap()
        .creations[0]
        .new_id;
    port.save().unwrap();
    assert!(port.snapshot().dirty_files().is_empty());
    (port, rule, header, body)
}

#[test]
fn a_rule_added_since_the_save_disappears() {
    let mut port = workspace();
    let before = shape(&port.snapshot());
    let parent = port.snapshot().workspace().rule_sets[0].id;
    port.apply(transaction(EditIntent::AddRule {
        parent,
        insertion_index: 1,
        rule: rule_payload("/new", "POST"),
        key: key("rule"),
    }))
    .unwrap();
    assert_eq!(port.snapshot().rules().len(), 2);
    let after = port.revert_unsaved();
    assert_eq!(after.rules().len(), 1);
    assert_eq!(shape(&after), before);
    assert!(after.dirty_files().is_empty());
}

#[test]
fn a_rule_deleted_since_the_save_returns_with_its_original_id_and_conditions() {
    let (mut port, rule, header, body) = saved_with_conditions();
    let before = shape(&port.snapshot());
    port.apply(transaction(EditIntent::DeleteRule { id: rule }))
        .unwrap();
    assert!(port.snapshot().rule(rule).is_none());
    let after = port.revert_unsaved();
    let back = after.rule(rule).expect("the same NodeId is live again");
    assert_eq!(back.conditions().headers[0].id, header);
    assert_eq!(back.conditions().body[0].id, body);
    assert_eq!(shape(&after), before);
    assert!(after.dirty_files().is_empty());
}

#[test]
fn a_rule_set_deleted_since_the_save_returns_with_its_original_id_and_rules() {
    let (mut port, rule, header, _) = saved_with_conditions();
    let before = shape(&port.snapshot());
    let set = port.snapshot().workspace().rule_sets[0].id;
    port.apply(transaction(EditIntent::RemoveRuleSet { id: set }))
        .unwrap();
    assert!(port.snapshot().workspace().rule_sets.is_empty());
    let after = port.revert_unsaved();
    assert_eq!(after.workspace().rule_sets[0].id, set);
    assert_eq!(after.rule(rule).unwrap().conditions().headers[0].id, header);
    assert_eq!(shape(&after), before);
}

#[test]
fn a_rule_set_added_since_the_save_disappears() {
    let mut port = workspace();
    port.apply(transaction(EditIntent::AddRuleSet {
        path: parse_rule_set_path("rules/extra.toml").unwrap(),
        key: key("set"),
    }))
    .unwrap();
    assert_eq!(port.snapshot().workspace().rule_sets.len(), 2);
    let after = port.revert_unsaved();
    assert_eq!(after.workspace().rule_sets.len(), 1);
    assert!(after.dirty_files().is_empty());
}

#[test]
fn an_edited_rule_keeps_its_id_and_takes_its_saved_content() {
    let (mut port, rule, header, body) = saved_with_conditions();
    let before = shape(&port.snapshot());
    port.apply(transaction(EditIntent::UpdateRespond {
        id: rule,
        respond: respond("changed"),
    }))
    .unwrap();
    port.apply(transaction(EditIntent::UpdateHeaderCondition {
        id: header,
        condition: map_header_condition("x-a", HeaderOp::Contains, "two").unwrap(),
    }))
    .unwrap();
    port.apply(transaction(EditIntent::RemoveBodyCondition { id: body }))
        .unwrap();
    assert_ne!(shape(&port.snapshot()), before);
    let after = port.revert_unsaved();
    assert_eq!(shape(&after), before, "content and every id, byte for byte");
    assert!(after.dirty_files().is_empty());
}

#[test]
fn root_settings_return() {
    let mut port = workspace();
    let saved = port.snapshot().workspace().root_settings.clone();
    port.apply(transaction(EditIntent::UpdateRootSetting(
        map_root_setting(
            WorkspaceRootKey::ListenerPort,
            WorkspaceEditValue::Integer(4000),
        )
        .unwrap(),
    )))
    .unwrap();
    assert_eq!(
        port.snapshot().dirty_files()[0].path.as_str(),
        "apimock.toml"
    );
    let after = port.revert_unsaved();
    assert_eq!(
        format!("{:?}", after.workspace().root_settings),
        format!("{saved:?}")
    );
    assert!(after.dirty_files().is_empty());
}

#[test]
fn a_file_flagged_dirty_at_import_is_listed_and_then_is_not() {
    // The case the register was opened on: the drawer lists `main.toml` from a
    // seed that arrives flagged dirty, and Discard used to leave it listed.
    let mut seed = minimal_workspace("test", "127.0.0.1", 3000, false);
    seed.rule_sets[0].file.dirty = true;
    let mut port = MemoryWorkspace::new(seed).unwrap();
    assert_eq!(port.snapshot().dirty_files().len(), 1);
    let after = port.revert_unsaved();
    assert!(after.dirty_files().is_empty());
    assert!(!after.workspace().rule_sets[0].file.dirty);
}

#[test]
fn only_the_dirty_files_are_touched_and_a_clean_revert_is_a_no_op() {
    let mut port = workspace();
    let clean = shape(&port.snapshot());
    assert_eq!(shape(&port.revert_unsaved()), clean);

    // Two files, one dirty: the other is left exactly as it is.
    port.apply(transaction(EditIntent::AddRuleSet {
        path: parse_rule_set_path("rules/other.toml").unwrap(),
        key: key("other"),
    }))
    .unwrap();
    let other = port
        .snapshot()
        .workspace()
        .rule_sets
        .iter()
        .find(|set| set.file.path.ends_with("other.toml"))
        .unwrap()
        .id;
    port.save().unwrap();
    let rule = port.snapshot().rules()[0].rule_id();
    port.apply(transaction(EditIntent::UpdateRespond {
        id: rule,
        respond: respond("changed"),
    }))
    .unwrap();
    let after = port.revert_unsaved();
    assert!(
        after
            .workspace()
            .rule_sets
            .iter()
            .any(|set| set.id == other)
    );
    assert_eq!(after.workspace().rule_sets.len(), 2);
    assert!(after.dirty_files().is_empty());
}

#[test]
fn a_revert_writes_nothing_and_leaves_what_was_saved_pending() {
    let mut port = workspace();
    let rule = port.snapshot().rules()[0].rule_id();
    port.apply(transaction(EditIntent::UpdateRespond {
        id: rule,
        respond: respond("saved"),
    }))
    .unwrap();
    port.save().unwrap();
    assert_eq!(port.snapshot().runtime_pending(), RuntimeEffect::Reload);
    port.apply(transaction(EditIntent::UpdateRespond {
        id: rule,
        respond: respond("unsaved"),
    }))
    .unwrap();
    let after = port.revert_unsaved();
    assert_eq!(
        after.runtime_pending(),
        RuntimeEffect::Reload,
        "what was saved is still waiting for a reload"
    );
    assert_eq!(
        after.rule(rule).unwrap().respond().text(),
        Some("saved"),
        "back to the last save, not to the import"
    );
    assert!(port.save().unwrap().written_files.is_empty());
}

#[test]
fn the_baseline_follows_ids_a_restored_archive_was_given() {
    // Delete a saved rule set and restore it through the archive: the restore
    // re-issues every id. A revert after a further edit must hand back the ids
    // the session now knows, not the ones from before the delete.
    let (mut port, rule, header, _) = saved_with_conditions();
    let set = port.snapshot().workspace().rule_sets[0].id;
    let archive = ArchivedSubtree::new(
        set.0,
        RestorePlacement::RuleSetRoot { insertion_index: 0 },
        vec![
            ArchivedNode {
                old_id: set.0,
                parent: None,
                key: key("set"),
                payload: ArchivedNodePayload::RuleSet {
                    path: parse_rule_set_path("rules/main.toml").unwrap(),
                },
            },
            ArchivedNode {
                old_id: rule,
                parent: Some(set.0),
                key: key("set/rule"),
                payload: ArchivedNodePayload::Rule(rule_payload("/health", "")),
            },
            ArchivedNode {
                old_id: header,
                parent: Some(rule),
                key: key("set/rule/h"),
                payload: ArchivedNodePayload::HeaderCondition(
                    map_header_condition("x-a", HeaderOp::Equal, "one").unwrap(),
                ),
            },
        ],
    )
    .unwrap();
    port.apply(transaction(EditIntent::RemoveRuleSet { id: set }))
        .unwrap();
    let outcome = port
        .apply(transaction(EditIntent::RestoreSubtree { archive }))
        .unwrap();
    let new_rule = outcome
        .rebound_nodes
        .iter()
        .find(|rebind| rebind.old_id == rule)
        .unwrap()
        .new_id;
    let new_set = outcome
        .rebound_nodes
        .iter()
        .find(|rebind| rebind.old_id == set.0)
        .unwrap()
        .new_id;
    assert_ne!(new_rule, rule);

    port.apply(transaction(EditIntent::UpdateRespond {
        id: new_rule,
        respond: respond("changed"),
    }))
    .unwrap();
    let after = port.revert_unsaved();
    assert_eq!(after.workspace().rule_sets[0].id.0, new_set);
    assert!(after.rule(new_rule).is_some(), "the id the session knows");
    assert!(after.rule(rule).is_none(), "not the id from before");
    assert_eq!(
        after.rule(new_rule).unwrap().respond().text(),
        Some(r#"{"status":"ok"}"#)
    );
    assert!(after.dirty_files().is_empty());
}
