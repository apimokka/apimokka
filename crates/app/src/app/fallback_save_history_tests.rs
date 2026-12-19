//! Task 053 (MK-063): a fallback save is one history entry, and undo reverses
//! the commit and nothing else.
//!
//! The cases drive the application's own messages and read what the user can
//! see: the history, the banner, the files' dirtiness and the leave prompt.

use super::*;
use crate::message::Message;
use crate::shell::view::{ActiveBanner, active_banner};
use iced::widget::text_editor::Content;

fn workspace() -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a
}

/// Every fallback file's saved text and status, by path.
fn saved(a: &App) -> Vec<(String, String, String)> {
    let mut all: Vec<_> = a
        .fallback_saved
        .iter()
        .map(|(path, text)| {
            (
                path.clone(),
                text.clone(),
                a.fallback_status_saved
                    .get(path)
                    .cloned()
                    .unwrap_or_default(),
            )
        })
        .collect();
    all.sort_by(|l, r| l.0.as_bytes().cmp(r.0.as_bytes()));
    all
}

fn keys(a: &App) -> Vec<String> {
    saved(a).into_iter().map(|(path, ..)| path).collect()
}

/// Type into a file's draft the way the editor leaves it: draft only.
fn type_into(a: &mut App, path: &str, text: &str, status: &str) {
    a.fallback_drafts
        .insert(path.to_owned(), Content::with_text(text));
    a.fallback_status_draft
        .insert(path.to_owned(), status.to_owned());
    a.recompute_dirty();
}

fn draft_of(a: &App, path: &str) -> (String, String) {
    (
        a.fallback_drafts[path].text(),
        a.fallback_status_draft[path].clone(),
    )
}

fn dirty_three(a: &mut App) -> Vec<String> {
    let keys = keys(a);
    assert!(keys.len() >= 3, "the fixture holds three fallback files");
    for (n, key) in keys.iter().take(3).enumerate() {
        type_into(
            a,
            key,
            &format!("{{\"typed\":{n}}}"),
            &format!("40{n} Typed"),
        );
    }
    keys.into_iter().take(3).collect()
}

fn banner_is_undo(a: &App) -> bool {
    matches!(active_banner(a), Some(ActiveBanner::Undo))
}

// ── One entry per save ────────────────────────────────────────────────────

#[test]
fn a_per_file_save_pushes_one_entry() {
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{\"typed\":1}", "202 Typed");
    a.update(Message::SelectFileRoute(key.clone()));
    assert!(a.undo_stack().is_empty());
    a.update(Message::FallbackFileSave);
    assert_eq!(a.undo_stack().len(), 1, "one save, one step back");
    assert!(!a.is_fallback_dirty(&key));
}

#[test]
fn a_global_save_over_three_files_pushes_one_entry() {
    let mut a = workspace();
    dirty_three(&mut a);
    assert!(a.undo_stack().is_empty());
    a.update(Message::SaveAll);
    assert_eq!(a.undo_stack().len(), 1, "one save, one step back");
}

#[test]
fn a_partial_failure_records_only_what_was_written() {
    let mut a = workspace();
    let three = dirty_three(&mut a);
    let completion = a.save_workspace_and_fallbacks_with(|key, _, _| {
        if key == three[1] {
            Err(FallbackSaveError::new("injected"))
        } else {
            Ok(())
        }
    });
    assert_eq!(completion, Some(GlobalSaveCompletion::Partial));
    assert_eq!(a.undo_stack().len(), 1, "still one entry");
    // Undo restores the one file that was written and touches no other.
    let before_undo = saved(&a);
    a.update(Message::Undo);
    let after_undo = saved(&a);
    let changed: Vec<_> = before_undo
        .iter()
        .zip(&after_undo)
        .filter(|(l, r)| l != r)
        .map(|(l, _)| l.0.clone())
        .collect();
    assert_eq!(changed, vec![three[0].clone()]);
    // Redo must not write over a file this save never touched.
    a.update(Message::Redo);
    assert_eq!(saved(&a), before_undo);
}

#[test]
fn a_save_that_wrote_no_fallback_pushes_nothing() {
    let mut a = workspace();
    a.update(Message::SaveAll);
    assert!(a.undo_stack().is_empty());
}

// ── Undo ──────────────────────────────────────────────────────────────────

#[test]
fn undo_restores_content_and_status_and_leaves_the_draft_alone() {
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    let (text_before, status_before) = {
        let s = saved(&a).into_iter().find(|s| s.0 == key).unwrap();
        (s.1, s.2)
    };
    type_into(&mut a, &key, "{\"typed\":1}", "202 Typed");
    a.update(Message::SelectFileRoute(key.clone()));
    let dirty_before = a.dirty_count;
    a.update(Message::FallbackFileSave);
    assert_eq!(a.dirty_count, dirty_before - 1, "the top-bar count fell");
    a.update(Message::Undo);
    let now = saved(&a).into_iter().find(|s| s.0 == key).unwrap();
    assert_eq!((now.1, now.2), (text_before, status_before));
    assert_eq!(
        draft_of(&a, &key),
        ("{\"typed\":1}".to_owned(), "202 Typed".to_owned()),
        "the user's typing is kept"
    );
    assert!(a.is_fallback_dirty(&key), "the sidebar dot is back");
    assert_eq!(a.dirty_count, dirty_before, "and so is the count");
}

#[test]
fn undoing_a_global_save_restores_every_file_it_wrote_and_no_rule_change() {
    let mut a = workspace();
    let three = dirty_three(&mut a);
    let originals = saved(&a);
    a.update(Message::SettingsSetPort("9001".into()));
    let stack = a.undo_stack().len();
    a.update(Message::SaveAll);
    assert_eq!(a.undo_stack().len(), stack + 1);
    assert_eq!(a.dirty_count, 0);
    a.update(Message::Undo);
    assert_eq!(saved(&a), originals, "every fallback file is back");
    assert_eq!(a.dirty_count, three.len(), "each is dirty again");
    assert_eq!(
        a.snapshot.as_ref().unwrap().root_settings.listener_port,
        9001,
        "the workspace half stays saved"
    );
}

#[test]
fn redo_recommits_what_the_entry_recorded_not_the_draft() {
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{\"saved\":1}", "202 Saved");
    a.update(Message::SelectFileRoute(key.clone()));
    let original = saved(&a).into_iter().find(|s| s.0 == key).unwrap();
    a.update(Message::FallbackFileSave);
    a.update(Message::Undo);
    let undone = saved(&a).into_iter().find(|s| s.0 == key).unwrap();
    assert_eq!(undone, original, "setup: the undo restored the old content");
    type_into(&mut a, &key, "{\"never saved\":2}", "500 Never");
    a.update(Message::Redo);
    let now = saved(&a).into_iter().find(|s| s.0 == key).unwrap();
    assert_eq!(
        (now.1.as_str(), now.2.as_str()),
        ("{\"saved\":1}", "202 Saved")
    );
    assert_eq!(
        draft_of(&a, &key),
        ("{\"never saved\":2}".to_owned(), "500 Never".to_owned()),
        "and the draft is still what was typed"
    );
    assert!(a.is_fallback_dirty(&key));
}

// ── What the user is told ─────────────────────────────────────────────────

#[test]
fn a_just_saved_file_offers_undo_and_not_revert() {
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{\"typed\":1}", "202 Typed");
    a.update(Message::SelectFileRoute(key.clone()));
    assert!(a.is_fallback_dirty(&key), "Revert is live while dirty");
    a.update(Message::FallbackFileSave);
    assert!(!a.is_fallback_dirty(&key), "Revert is disabled when clean");
    assert!(banner_is_undo(&a), "and the banner offers the way back");
}

#[test]
fn one_statement_for_each_kind_of_save() {
    // A per-file save: the undo banner, and no notice behind it.
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{\"typed\":1}", "202 Typed");
    a.update(Message::SelectFileRoute(key));
    a.update(Message::FallbackFileSave);
    assert!(banner_is_undo(&a));
    assert!(a.notice.is_none());

    // A global save that wrote fallbacks, after a rule edit that left its own
    // entry: the same, the save's entry on top.
    let mut a = workspace();
    a.update(Message::SettingsSetPort("9001".into()));
    dirty_three(&mut a);
    a.update(Message::SaveAll);
    assert!(banner_is_undo(&a));
    assert!(a.notice.is_none(), "the notice would be a second statement");

    // A save that wrote none keeps the notice: it is the only confirmation.
    let mut a = workspace();
    a.update(Message::SaveAll);
    assert!(a.undo_stack().is_empty());
    assert!(matches!(active_banner(&a), Some(ActiveBanner::Notice)));
}

#[test]
fn leaving_asks_after_a_save_is_undone() {
    let mut a = workspace();
    a.update(Message::SaveAll);
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{\"typed\":1}", "202 Typed");
    assert!(a.requires_workspace_confirmation(), "a dirty file asks");
    a.update(Message::SelectFileRoute(key));
    a.update(Message::FallbackFileSave);
    assert!(!a.requires_workspace_confirmation());
    a.update(Message::Undo);
    assert!(a.requires_workspace_confirmation());
    a.update(Message::GoWelcome);
    assert!(a.confirm_dialog.is_some(), "leaving asks");
}

// ── The banner's words, both locales ──────────────────────────────────────

#[test]
fn the_banner_names_one_file_or_counts_several_in_both_locales() {
    use apimokka_i18n::Locale;
    let mut a = workspace();
    let key = keys(&a)[0].clone();
    type_into(&mut a, &key, "{}", "202 X");
    a.update(Message::SelectFileRoute(key.clone()));
    a.update(Message::FallbackFileSave);
    let one = a.undo_stack().last().unwrap().clone();
    let name = key.rsplit('/').next().unwrap();
    let say = |entry: &HistoryEntry, locale: Locale| entry.banner_text(|k| locale.t(k).to_owned());
    assert_eq!(say(&one, Locale::En), format!("Saved {name}"));
    assert_eq!(say(&one, Locale::Ja), format!("{name} を保存しました"));

    let mut a = workspace();
    dirty_three(&mut a);
    a.update(Message::SaveAll);
    let many = a.undo_stack().last().unwrap().clone();
    assert_eq!(say(&many, Locale::En), "Saved 3 files");
    assert_eq!(say(&many, Locale::Ja), "3 件のファイルを保存しました");
    for locale in [Locale::En, Locale::Ja] {
        for entry in [&one, &many] {
            let text = say(entry, locale);
            assert!(!text.contains('{'), "an unfilled placeholder: {text}");
        }
    }
}

// ── Task 054 §6: the save says whether it pushed an entry ─────────────────
//
// `push_undo` drops the front entry at `UNDO_STACK_DEPTH`, so at the cap the
// stack's length does not grow. A save that *inferred* its entry from the
// length set the success notice beside the entry, the banner hid it, and ✕
// revealed it (D-44's second half). The save path now reports it.

fn fill_history_to_the_cap(a: &mut App) {
    let rule_id = a.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    for n in 0..UNDO_STACK_DEPTH {
        a.push_undo(HistoryEntry::RulePrototype {
            rule_id,
            before: Default::default(),
            after: workspace_session::RulePrototype {
                weight: Some(n as u32),
                priority: None,
            },
        });
    }
    assert_eq!(a.undo_stack().len(), UNDO_STACK_DEPTH);
}

#[test]
fn a_save_at_the_undo_cap_sets_no_notice_and_reveals_nothing_on_dismiss() {
    let mut a = workspace();
    fill_history_to_the_cap(&mut a);
    dirty_three(&mut a);
    a.update(Message::SaveAll);

    assert_eq!(a.undo_stack().len(), UNDO_STACK_DEPTH, "the cap holds");
    assert!(
        matches!(
            a.undo_stack().last(),
            Some(HistoryEntry::FallbackSave { files }) if files.len() == 3
        ),
        "the save pushed its entry, and the cap dropped the oldest"
    );
    assert!(a.last_save_report.as_ref().unwrap().entry_pushed);
    assert!(banner_is_undo(&a), "the entry is the statement");
    assert!(
        a.notice.is_none(),
        "no second statement is parked behind it"
    );
    a.update(Message::DismissNotice);
    assert!(
        active_banner(&a).is_none(),
        "one dismiss, and nothing is revealed"
    );
}

#[test]
fn a_save_that_wrote_no_fallback_says_it_did_not_push_an_entry() {
    let mut a = workspace();
    fill_history_to_the_cap(&mut a);
    a.update(Message::SaveAll);
    assert!(!a.last_save_report.as_ref().unwrap().entry_pushed);
    assert!(a.notice.is_some(), "it confirms itself through the notice");
}

// ── Task 066 (D-66): Format JSON keeps the user's keys in the order typed ─

/// A decision, not an accident. Formatting a user's JSON must not edit their
/// data: an object whose keys are out of alphabetical order comes back with
/// the same order. This holds because the workspace manifest declares
/// `serde_json`'s `preserve_order` itself; before 6.4.0 of the engine arrived
/// with that feature enabled, the same button sorted the keys.
#[test]
fn format_json_keeps_the_keys_in_the_order_they_were_typed_decision_d66() {
    let mut a = workspace();
    let path = a.fallback_saved.keys().min().unwrap().clone();
    a.update(Message::SelectFileRoute(path.clone()));
    a.fallback_drafts.insert(
        path.clone(),
        Content::with_text(r#"{"zebra":1,"apple":{"y":0,"b":[{"q":1,"a":2}]},"mango":3}"#),
    );
    a.update(Message::FallbackFileFormat);
    let text = a.fallback_drafts.get(&path).unwrap().text();
    let at = |needle: &str| {
        text.find(needle)
            .unwrap_or_else(|| panic!("{needle:?} missing from {text:?}"))
    };
    assert!(
        at("\"zebra\"") < at("\"apple\"") && at("\"apple\"") < at("\"mango\""),
        "top-level keys reordered: {text}"
    );
    assert!(at("\"y\"") < at("\"b\""), "nested keys reordered: {text}");
    assert!(
        at("\"q\"") < at("\"a\""),
        "keys inside an array reordered: {text}"
    );
}
