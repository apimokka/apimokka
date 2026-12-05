//! D-28: every kind of undo-history entry announces the edit it will undo.
//!
//! Each case makes the edit through the application's own messages and reads
//! the label from the entry that edit produced.

use std::collections::BTreeSet;

use apimokka_i18n::Key;
use apimokka_model::{AudienceMode, NodeId, RuleSetId, Strategy};

use super::{App, HistoryEntry};
use crate::message::{ConfirmAction, Message};

/// No wildcard arm: a new variant stops this compiling until it is named
/// here, and `every_variant_names_its_own_edit` then demands a case for it.
fn variant(entry: &HistoryEntry) -> &'static str {
    match entry {
        HistoryEntry::MoveRule { .. } => "MoveRule",
        HistoryEntry::RuleMatch { .. } => "RuleMatch",
        HistoryEntry::Respond { .. } => "Respond",
        HistoryEntry::RootSetting { .. } => "RootSetting",
        HistoryEntry::RulePrototype { .. } => "RulePrototype",
        HistoryEntry::TracePrototype { .. } => "TracePrototype",
        HistoryEntry::HeaderAdd { .. } => "HeaderAdd",
        HistoryEntry::HeaderUpdate { .. } => "HeaderUpdate",
        HistoryEntry::HeaderRemove { .. } => "HeaderRemove",
        HistoryEntry::HeadersClear { .. } => "HeadersClear",
        HistoryEntry::BodyAdd { .. } => "BodyAdd",
        HistoryEntry::BodyUpdate { .. } => "BodyUpdate",
        HistoryEntry::BodyRemove { .. } => "BodyRemove",
        HistoryEntry::BodiesClear { .. } => "BodiesClear",
        HistoryEntry::AddedSubtree { .. } => "AddedSubtree",
        HistoryEntry::RemovedSubtree { .. } => "RemovedSubtree",
        HistoryEntry::FallbackSave { .. } => "FallbackSave",
    }
}

const VARIANTS: usize = 17;

struct Fixture {
    set: RuleSetId,
    /// Rule 3 of the first set: one header condition, two body conditions.
    rule: NodeId,
    first_rule: NodeId,
}

fn open() -> (App, Fixture) {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(AudienceMode::Expert));
    a.update(Message::OpenWorkspace("test".into()));
    let set = &a.snapshot.as_ref().unwrap().rule_sets[0];
    let fixture = Fixture {
        set: set.id,
        rule: set.rules[2].id,
        first_rule: set.rules[0].id,
    };
    a.update(Message::SelectRule(fixture.rule));
    (a, fixture)
}

type Case = (&'static str, fn(&mut App, &Fixture), Key);

const CASES: &[Case] = &[
    (
        "move a rule",
        |a, f| a.update(Message::MoveRuleDown(f.first_rule)),
        Key::UndoRuleMoved,
    ),
    (
        "type a URL path",
        |a, _| a.update(Message::RuleSetUrlPath("/x".into())),
        Key::UndoUrlPathEdited,
    ),
    (
        "change the method",
        |a, _| a.update(Message::RuleSetMethod("PUT".into())),
        Key::UndoMethodChanged,
    ),
    (
        "change the response",
        |a, _| a.update(Message::RespondSetStatus("202".into())),
        Key::UndoResponseChanged,
    ),
    (
        "change the host",
        |a, _| a.update(Message::SettingsSetHost("127.0.0.2".into())),
        Key::UndoSettingChanged,
    ),
    (
        "change the strategy",
        |a, _| a.update(Message::RuleSetSetStrategy(Strategy::Priority)),
        Key::UndoSettingChanged,
    ),
    (
        "change the weight",
        |a, _| a.update(Message::RuleSetWeight("9".into())),
        Key::UndoWeightChanged,
    ),
    (
        "change the priority",
        |a, _| a.update(Message::RuleSetPriority("7".into())),
        Key::UndoPriorityChanged,
    ),
    (
        "toggle tracing",
        |a, _| a.update(Message::SettingsSetTraceEnabled(false)),
        Key::UndoSettingChanged,
    ),
    (
        "add a header",
        |a, _| {
            a.update(Message::HeaderAdd);
            a.update(Message::HeaderSetName {
                index: 1,
                value: "x-env".into(),
            });
        },
        Key::UndoHeaderAdded,
    ),
    (
        "change a header",
        |a, _| {
            a.update(Message::HeaderSetName {
                index: 0,
                value: "x-env".into(),
            })
        },
        Key::UndoHeaderChanged,
    ),
    (
        "delete a header",
        |a, _| a.update(Message::HeaderRemove(0)),
        Key::UndoHeaderDeleted,
    ),
    (
        "clear headers",
        |a, _| a.update(Message::HeaderClearAll),
        Key::UndoHeadersCleared,
    ),
    (
        "add a body condition",
        |a, _| {
            a.update(Message::BodyAdd);
            a.update(Message::BodySetPath {
                index: 2,
                value: "user.id".into(),
            });
        },
        Key::UndoBodyAdded,
    ),
    (
        "change a body condition",
        |a, _| {
            a.update(Message::BodySetPath {
                index: 0,
                value: "kind".into(),
            })
        },
        Key::UndoBodyChanged,
    ),
    (
        "delete a body condition",
        |a, _| a.update(Message::BodyRemove(0)),
        Key::UndoBodyDeleted,
    ),
    (
        "clear body conditions",
        |a, _| a.update(Message::BodyClearAll),
        Key::UndoBodiesCleared,
    ),
    (
        "add a rule",
        |a, f| a.update(Message::AddRule(f.set)),
        Key::UndoRuleAdded,
    ),
    (
        "duplicate a rule",
        |a, f| a.update(Message::DuplicateRule(f.rule)),
        Key::UndoRuleAdded,
    ),
    (
        "add a rule set",
        |a, _| a.update(Message::AddRuleSet),
        Key::UndoRuleSetAdded,
    ),
    (
        "delete a rule",
        |a, f| a.update(Message::DeleteRule(f.rule)),
        Key::UndoRuleDeleted,
    ),
    (
        "save one fallback file",
        |a, _| {
            let path = a.fallback_saved.keys().min().unwrap().clone();
            a.fallback_drafts.insert(
                path.clone(),
                iced::widget::text_editor::Content::with_text("{}"),
            );
            a.fallback_status_draft.insert(path.clone(), "202 X".into());
            a.update(Message::SelectFileRoute(path));
            a.update(Message::FallbackFileSave);
        },
        Key::UndoFallbackSavedOne,
    ),
    (
        "save several fallback files",
        |a, _| {
            for path in a.fallback_saved.keys().cloned().collect::<Vec<_>>() {
                a.fallback_drafts.insert(
                    path.clone(),
                    iced::widget::text_editor::Content::with_text("{}"),
                );
                a.fallback_status_draft.insert(path, "202 X".into());
            }
            a.update(Message::SaveAll);
        },
        Key::UndoFallbackSavedMany,
    ),
    (
        "delete a rule set",
        |a, f| {
            a.update(Message::ConfirmRequest(ConfirmAction::DeleteRuleSet(f.set)));
            a.update(Message::ConfirmProceed);
        },
        Key::UndoRuleSetDeleted,
    ),
];

#[test]
fn every_variant_names_its_own_edit() {
    let mut seen = BTreeSet::new();
    let mut wrong = Vec::new();
    for &(what, edit, expected) in CASES {
        let (mut a, fixture) = open();
        assert!(a.undo_stack().is_empty(), "{what}: setup sanity");
        edit(&mut a, &fixture);
        let Some(entry) = a.undo_stack().last() else {
            wrong.push(format!("{what}: produced no history entry"));
            continue;
        };
        seen.insert(variant(entry));
        if entry.banner_key() != expected {
            wrong.push(format!(
                "{what} ({}): {:?}, expected {expected:?}",
                variant(entry),
                entry.banner_key()
            ));
        }
    }
    assert!(wrong.is_empty(), "wrong labels:\n  {}", wrong.join("\n  "));
    assert_eq!(seen.len(), VARIANTS, "a variant has no case: {seen:?}");
}
