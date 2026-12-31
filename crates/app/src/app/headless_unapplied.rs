//! Task 054 (MK-064): a save reports the fields it did not apply, and the
//! field itself says what is stored.
//!
//! Boundary decision: single-responsibility — every case reads one thing: what
//! the user can see and do about a field whose draft disagrees with the
//! store. It is a child of `headless_typing` because the keystroke cases (§5b)
//! must run on the `Live` harness: `iced_test::Simulator` does not rebuild
//! the way the runtime does and cannot see D-37 or D-40.
//!
//! Harness per case: **`Live`** for everything that reads drawn text or types
//! (the standing line, its walk, its keystrokes); **`App::update`** alone for
//! what is a statement about state (the report, the banner's rank, the
//! predicate's list).

use super::*;
use crate::app::workspace_session::{RespondField, StoredValue, UnappliedField};
use crate::app::{PerRuleNumber, RuleMatchDraftField};
use crate::selection::WorkspaceTab;
use apimokka_i18n::Key;

fn rule_id(a: &App) -> apimokka_model::NodeId {
    a.selection.rule.expect("a rule is selected")
}

fn found(a: &App) -> Vec<crate::app::Unapplied> {
    a.snapshot.as_ref().unwrap().unapplied_fields()
}

fn port_rejected() -> Live {
    let mut live = settings_page();
    live.app.update(Message::SettingsSetPort("7000".into()));
    live.app.update(Message::SettingsSetPort("70000".into()));
    assert_eq!(problem(&live.app), Some("Workspace setting rejected"));
    live
}

/// The sentence a field's standing line says, from the locale table.
fn line(a: &App, name: Option<&str>, value: &str) -> String {
    let sentence = a.t(Key::UnappliedFieldLine).replace("{value}", value);
    match name {
        Some(name) => format!("{name}: {sentence}"),
        None => sentence,
    }
}

fn banner_is(a: &App, want: &str) -> bool {
    use crate::shell::view::{ActiveBanner, active_banner};
    matches!(
        (active_banner(a), want),
        (Some(ActiveBanner::Error(_)), "error")
            | (Some(ActiveBanner::Undo), "undo")
            | (Some(ActiveBanner::Notice), "notice")
            | (None, "none")
    )
}

// ── §7.1 The save still writes everything; completion is unchanged ────────

#[test]
fn a_save_with_an_unapplied_field_writes_what_a_save_without_one_writes() {
    let save = |with_unapplied: bool| {
        let mut live = editor_on_rule(2);
        live.app.update(Message::RespondSetDelay("130".into()));
        if with_unapplied {
            live.app.update(Message::RespondSetStatus("abc".into()));
        }
        live.app.update(Message::SaveAll);
        live.app.last_save_report.clone().expect("a save report")
    };
    let (plain, unapplied) = (save(false), save(true));
    assert_eq!(plain.completion(), unapplied.completion());
    assert_eq!(
        plain.workspace.progress.written_files(),
        unapplied.workspace.progress.written_files(),
        "every file it was asked to write is written"
    );
    assert!(!plain.workspace.progress.written_files().is_empty());
    assert!(plain.unapplied.is_empty());
    assert_eq!(unapplied.unapplied.len(), 1);
}

// ── §7.2 The drawer ───────────────────────────────────────────────────────

#[test]
fn the_drawer_names_each_unapplied_field_in_both_locales_and_is_silent_without() {
    use crate::shell::bottom_drawer::last_save_report_lines;
    for locale in [Locale::En, Locale::Ja] {
        let mut live = port_rejected();
        live.app.update(Message::ChangeLocale(locale));
        live.app.update(Message::SaveAll);
        let lines = last_save_report_lines(&live.app);
        let label = live.app.t(Key::UnappliedLabel);
        let ours: Vec<_> = lines.iter().filter(|l| l.starts_with(label)).collect();
        assert_eq!(ours.len(), 1, "{locale:?}: one line per field: {lines:?}");
        assert!(
            ours[0].contains(live.app.t(Key::SettingsPort)),
            "{locale:?}: named as the screen names it: {}",
            ours[0]
        );
        assert!(
            ours[0].contains(live.app.t(Key::ReasonPortRange)),
            "{locale:?}: the reason is the table's sentence: {}",
            ours[0]
        );
        assert!(
            !ours[0].contains("ValueOutOfRange") && !ours[0].contains("root_value"),
            "{locale:?}: no Rust identifier: {}",
            ours[0]
        );
    }
    // With none, the line is absent — not "none".
    let mut live = settings_page();
    live.app.update(Message::SettingsSetPort("7000".into()));
    live.app.update(Message::SaveAll);
    let label = live.app.t(Key::UnappliedLabel);
    assert!(
        last_save_report_lines(&live.app)
            .iter()
            .all(|l| !l.contains(label)),
        "no unapplied field, no line"
    );
}

// ── §7.3 / §7.4 The banner ───────────────────────────────────────────────

#[test]
fn the_banner_states_the_save_and_the_field_in_one_sentence_over_a_standing_rejection() {
    let mut live = port_rejected();
    assert!(banner_is(&live.app, "error"), "the rejection is up");
    live.app.update(Message::SaveAll);
    assert!(
        banner_is(&live.app, "notice"),
        "the save outcome took the rejection's place, so it is seen"
    );
    let a = &live.app;
    let text = a.notice.clone().expect("a notice");
    // Task 056: the expectation is built from the table, not from the
    // rejection's technical line — the old one *was* the defect (D-52).
    let expected = a
        .t(Key::UnappliedBannerOne)
        .replace("{field}", a.t(Key::SettingsPort))
        .replace("{reason}", a.t(Key::ReasonPortRange));
    assert_eq!(text, expected, "one sentence: the save, and the field");
    assert!(
        !text.contains("ValueOutOfRange") && !text.contains("root_value"),
        "no Rust identifier in the sentence: {text}"
    );
}

#[test]
fn the_rejection_returns_when_the_outcome_goes_and_is_then_dismissed_on_its_own() {
    let mut live = port_rejected();
    live.app.update(Message::SaveAll);
    assert!(banner_is(&live.app, "notice"));
    live.app.update(Message::DismissNotice);
    assert!(
        banner_is(&live.app, "error"),
        "the field still does not hold a number, so the rejection is back"
    );
    live.app.update(Message::DismissProblem);
    assert!(live.app.last_problem.is_none(), "now it is discarded");
    assert!(
        banner_is(&live.app, "undo"),
        "what stands under it is the undo of typing 7000"
    );
}

// ── §7.5 A standing undo banner is a different subject ───────────────────

#[test]
fn a_standing_undo_banner_is_not_replaced_by_the_outcome() {
    // (a) Rejection standing over an undo entry: the outcome takes the
    // rejection's place; the undo banner is where it was, behind both.
    let mut live = port_rejected();
    let depth = live.app.undo_stack().len();
    assert!(depth > 0, "typing 7000 left an undo entry");
    live.app.update(Message::SaveAll);
    assert_eq!(
        live.app.undo_stack().len(),
        depth,
        "the history is untouched"
    );
    assert!(!live.app.undo_banner_dismissed);
    live.app.update(Message::DismissNotice);
    live.app.update(Message::DismissProblem);
    assert!(
        banner_is(&live.app, "undo"),
        "the undo banner kept its place under both"
    );

    // (b) No rejection standing, an undo banner is: the outcome does not
    // outrank it, and is not parked behind it to appear on a later dismissal.
    let mut live = port_rejected();
    live.app.update(Message::DismissProblem);
    assert!(banner_is(&live.app, "undo"));
    live.app.update(Message::SaveAll);
    assert!(banner_is(&live.app, "undo"), "the undo banner stands");
    assert!(live.app.notice.is_none(), "nothing is queued behind it");
    live.app.update(Message::DismissNotice);
    assert!(banner_is(&live.app, "none"), "nothing is revealed by ✕");
}

// ── §7.6 One predicate, two consumers ────────────────────────────────────

#[test]
fn the_leave_prompt_and_the_report_read_one_list() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RespondSetStatus("abc".into()));
    a.update(Message::RuleWeightChanged("x".into()));
    a.update(Message::HeaderSetName {
        index: 0,
        value: "bad name".into(),
    });
    a.update(Message::SettingsSetPort("70000".into()));
    let list = found(a);
    let id = rule_id(a);
    let fields: Vec<_> = list.iter().map(|u| u.field).collect();
    assert_eq!(
        fields.len(),
        4,
        "exactly the four, no group named where a field can be: {fields:?}"
    );
    for want in [
        UnappliedField::Root(apimokka_model::WorkspaceRootKey::ListenerPort),
        UnappliedField::Respond {
            rule_id: id,
            field: RespondField::Status,
        },
        UnappliedField::PerRule {
            rule_id: id,
            field: PerRuleNumber::Weight,
        },
        UnappliedField::Header {
            rule_id: id,
            index: 0,
        },
    ] {
        assert!(fields.contains(&want), "{want:?} is in {fields:?}");
    }
    // The leave prompt asks whether this list is empty…
    assert!(a.snapshot.as_ref().unwrap().has_pending_drafts());
    assert!(a.requires_workspace_confirmation());
    // …and the report names what is in it: the same list, in the same order.
    a.update(Message::SaveAll);
    assert_eq!(a.last_save_report.as_ref().unwrap().unapplied, list);
    // Emptying it is what stops the prompt.
    for message in [
        Message::RespondSetStatus("201 Created".into()),
        Message::RuleWeightChanged("3".into()),
        Message::HeaderSetName {
            index: 0,
            value: "content-type".into(),
        },
        Message::SettingsSetPort("7000".into()),
    ] {
        a.update(message);
    }
    assert!(found(a).is_empty());
    assert!(!a.snapshot.as_ref().unwrap().has_pending_drafts());
}

#[test]
fn the_predicate_has_one_definition_and_no_operation_is_keyed_to_an_identity() {
    let session = include_str!("workspace_session.rs");
    let predicate = include_str!("workspace_session/unapplied.rs");
    assert!(!session.contains("fn has_pending_drafts"));
    assert!(!session.contains("fn rule_draft_is_pending"));
    assert!(!session.contains("fn root_draft_is_pending"));
    assert_eq!(predicate.matches("fn has_pending_drafts").count(), 1);
    // D-51: the operation key is as wide as the mapping that commits it.
    // Read through a normalisation: a Windows checkout may hold CRLF, and this
    // census must not depend on the repository's line-ending configuration.
    let app = include_str!("../app.rs").replace("\r\n", "\n");
    // A `&str`: on an owned `String` this module's `iced_test::Selector::find`
    // would shadow `str::find`.
    let app = app.as_str();
    let start = app.find("enum TransientOperation").expect("the enum");
    let end = app[start..]
        .find("\n}\n")
        .expect("the enum's closing brace on a line of its own");
    let enum_text = &app[start..start + end];
    for name in ["UnappliedField", "RespondField", "Unapplied"] {
        assert!(
            !enum_text.contains(name),
            "TransientOperation must not be keyed to {name}"
        );
    }
}

// ── Identity: as narrow as the field ─────────────────────────────────────

fn draft_mut(a: &mut App) -> &mut crate::app::workspace_session::RuleEditorDraft {
    let id = rule_id(a);
    a.snapshot.as_mut().unwrap().ensure_rule_draft(id).unwrap()
}

#[test]
fn a_shared_mapping_is_taken_apart_and_each_field_is_named_alone() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    let id = rule_id(a);

    // The respond group commits as one, so one bad delay blocks the status.
    // Each of the five is compared with its own stored value.
    draft_mut(a).payload.respond.status = "404 Not Found".into();
    let one = found(a);
    assert_eq!(one.len(), 1, "status alone: {one:?}");
    assert_eq!(
        one[0].field,
        UnappliedField::Respond {
            rule_id: id,
            field: RespondField::Status
        }
    );
    assert_eq!(one[0].stored, StoredValue::Text("201 Created".into()));
    assert_eq!(one[0].reason, None, "it maps; it only disagrees (D-51)");

    draft_mut(a).response_delay = "12x".into();
    let two = found(a);
    let names: Vec<_> = two.iter().map(|u| u.field).collect();
    assert_eq!(two.len(), 2, "status and delay, nothing else: {names:?}");
    let delay = two
        .iter()
        .find(|u| {
            matches!(
                u.field,
                UnappliedField::Respond {
                    field: RespondField::Delay,
                    ..
                }
            )
        })
        .expect("the delay");
    assert_eq!(delay.stored, StoredValue::Text("120".into()));
    assert_eq!(
        delay.reason.as_ref().map(|error| &error.kind),
        Some(&apimokka_model::workspace_port::FieldErrorKind::InvalidDelay)
    );

    // The match group: method alone.
    draft_mut(a).payload.respond.status = "201 Created".into();
    draft_mut(a).response_delay = "120".into();
    draft_mut(a).payload.method = "HEAD".into();
    let method = found(a);
    assert_eq!(method.len(), 1, "{method:?}");
    assert_eq!(
        method[0].field,
        UnappliedField::RuleMatch {
            rule_id: id,
            field: RuleMatchDraftField::Method
        }
    );
    assert!(matches!(method[0].stored, StoredValue::Text(_)));
}

#[test]
fn many_fields_are_counted_in_the_banner_and_named_in_the_drawer() {
    use crate::shell::bottom_drawer::last_save_report_lines;
    for locale in [Locale::En, Locale::Ja] {
        let mut live = editor_on_rule(2);
        live.app.update(Message::ChangeLocale(locale));
        draft_mut(&mut live.app).payload.respond.status = "404 Not Found".into();
        draft_mut(&mut live.app).response_delay = "12x".into();
        live.app.update(Message::SaveAll);
        let a = &live.app;
        assert_eq!(
            a.notice.as_deref(),
            Some(
                a.t(Key::UnappliedBannerMany)
                    .replace("{count}", "2")
                    .as_str()
            ),
            "{locale:?}: a count, not a list"
        );
        let label = a.t(Key::UnappliedLabel);
        let lines = last_save_report_lines(a);
        assert_eq!(lines.iter().filter(|l| l.starts_with(label)).count(), 2);
    }
}

// ── §4c The field says what is stored ────────────────────────────────────

#[test]
fn the_field_line_names_the_stored_value_and_leaves_when_the_field_agrees() {
    let mut live = port_rejected();
    let want = line(&live.app, Some("Port"), "7000");
    assert!(live.shows(&want), "line under the field: {want}");
    live.app.update(Message::SettingsSetPort("7001".into()));
    assert!(!live.shows(&want), "stale line gone");
    assert!(
        !live.shows(&line(&live.app, Some("Port"), "7001")),
        "and none while the field agrees"
    );
}

/// 5a's walk, as written: dismiss every banner twice, change screen, reselect;
/// the line is still there and still names the stored value. Each step prints
/// what it saw, so the walk can be read in full with `--nocapture`.
#[test]
fn the_field_line_survives_two_dismissals_a_screen_change_and_a_reselection() {
    fn still(live: &mut Live, want: &str, step: &str) {
        assert!(live.shows(want), "{step}: the line is gone");
        println!("5a walk — {step}: drawn: {want:?}");
    }
    fn dismiss_everything_twice(live: &mut Live, want: &str) {
        for round in 1..=2 {
            let mut pressed = 0;
            while live.banner_up() {
                live.press_banner_x();
                pressed += 1;
            }
            still(
                live,
                want,
                &format!("every banner dismissed, round {round} ({pressed} ✕)"),
            );
        }
    }

    // The Settings port.
    let mut live = port_rejected();
    let want = line(&live.app, Some("Port"), "7000");
    still(&mut live, &want, "port 70000 typed, rejection up");
    live.app.update(Message::SaveAll);
    still(&mut live, &want, "saved, the outcome up");
    dismiss_everything_twice(&mut live, &want);
    live.app.update(Message::SwitchTab(WorkspaceTab::Routes));
    live.app.update(Message::SwitchTab(WorkspaceTab::Settings));
    still(&mut live, &want, "left Settings and came back");

    // A rule field: reselection.
    let mut live = editor_on_rule(2);
    live.app.update(Message::RespondSetStatus("abc".into()));
    let want = line(&live.app, Some("Status"), "201 Created");
    still(&mut live, &want, "status abc typed, rejection up");
    live.app.update(Message::SaveAll);
    still(&mut live, &want, "saved, the outcome up");
    dismiss_everything_twice(&mut live, &want);
    let id = rule_id(&live.app);
    let other = live.app.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    live.app.update(Message::SelectRule(other));
    assert!(!live.shows(&want), "another rule is not this rule's field");
    live.app.update(Message::SelectRule(id));
    still(
        &mut live,
        &want,
        "another rule selected and this one reselected",
    );
    live.app.update(Message::SwitchTab(WorkspaceTab::Settings));
    live.app.update(Message::SwitchTab(WorkspaceTab::Routes));
    still(&mut live, &want, "left Routes and came back");
}

// ── §5b Typing into a field that carries its line, on `Live` ─────────────

type LineCase = (&'static str, fn() -> Live, &'static str, [char; 2]);

/// One field per place the line is drawn. The first character is refused and
/// raises the line (and the banner); the second is typed while it is there.
const LINE_CASES: &[LineCase] = &[
    (
        "respond status",
        || editor_on_rule(2),
        "201 Created",
        ['x', 'y'],
    ),
    ("respond delay", || editor_on_rule(2), "120", ['x', 'y']),
    ("per-rule weight", || editor_on_rule(2), "3", ['x', 'y']),
    (
        "header name",
        || editor_on_rule(2),
        "content-type",
        ['(', ')'],
    ),
    ("settings port", settings_page, "3000", ['x', 'y']),
];

/// Whether the one unapplied field's line is drawn, as its own sentence.
fn line_drawn(live: &mut Live) -> bool {
    let list = found(&live.app);
    if list.len() != 1 {
        return false;
    }
    let sentence = live.app.unapplied_field_line(&list[0]);
    live.texts().iter().any(|(t, _)| t.ends_with(&sentence))
}

#[test]
fn typing_into_a_field_with_its_line_present_loses_no_character() {
    let mut failures = Vec::new();
    for &(class, build, original, [first, second]) in LINE_CASES {
        let mut live = build();
        live.focus_start_of(original);
        live.type_char(first);
        if !line_drawn(&mut live) {
            failures.push(format!("{class}: no line after the first character"));
        }
        live.type_char(second);
        let want = format!("{first}{second}{original}");
        let values: Vec<_> = live.probe().0.iter().map(|i| i.value.clone()).collect();
        if !values.contains(&want) {
            failures.push(format!("{class}: expected {want:?}; inputs: {values:?}"));
        }
        if !line_drawn(&mut live) {
            failures.push(format!("{class}: the line is gone after the second"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

// ── Task 055 §5: the fail-loud branch reports, it is never silent ─────────
//
// `UnappliedField::Rule` is what a draft becomes when it cannot be lined up
// with the stored rule. No field exists to name, so the whole rule is
// reported. The state is built directly; each of the three ways in is one
// case, and each must make the leave prompt ask and the report speak.

#[test]
fn a_rule_draft_that_cannot_be_lined_up_makes_the_prompt_ask_and_the_report_speak() {
    use crate::shell::bottom_drawer::last_save_report_lines;

    type Break = fn(&mut App);
    let ways: [(&str, Break); 3] = [
        ("the rule is gone from the store", |a| {
            let id = rule_id(a);
            let session = a.snapshot.as_mut().unwrap();
            let draft = session.ensure_rule_draft(id).unwrap().clone();
            let ghost = apimokka_model::NodeId::new();
            session.rule_drafts.insert(ghost, draft);
            session.rule_drafts.remove(&id);
        }),
        ("the header rows no longer match their bindings", |a| {
            draft_mut(a).payload.headers.pop();
        }),
        ("the draft has fewer conditions than the store", |a| {
            let draft = draft_mut(a);
            draft.payload.headers.clear();
            draft.header_bindings.clear();
        }),
    ];
    for (way, broken) in ways {
        let mut live = editor_on_rule(2);
        let a = &mut live.app;
        assert!(found(a).is_empty(), "{way}: setup sanity — nothing pending");
        // The fixture opens with unsaved work, so the prompt asks for another
        // reason too; its pending half is what this case is about.
        let baseline_dirty = a.dirty_count;
        broken(a);

        let list = found(a);
        assert_eq!(list.len(), 1, "{way}: {list:?}");
        assert!(
            matches!(list[0].field, UnappliedField::Rule { .. }),
            "{way}: {list:?}"
        );
        assert!(
            a.snapshot.as_ref().unwrap().has_pending_drafts(),
            "{way}: silence is impossible"
        );
        assert!(
            a.requires_workspace_confirmation(),
            "{way}: the leave prompt asks"
        );
        a.dirty_count = 0;
        assert!(
            a.requires_workspace_confirmation(),
            "{way}: with nothing else unsaved ({baseline_dirty} before), the pending rule alone asks"
        );

        a.update(Message::SaveAll);
        let label = a.t(Key::UnappliedLabel);
        // Task 056 §7: the rule's own summary, as the sidebar shows it; the
        // generic words only for a rule the store no longer holds.
        let UnappliedField::Rule { rule_id: named } = list[0].field else {
            unreachable!("asserted above");
        };
        let name = a
            .snapshot
            .as_ref()
            .and_then(|session| session.rule_summary(named))
            .unwrap_or_else(|| a.t(Key::UnappliedFieldRule).to_owned());
        assert_eq!(
            name == a.t(Key::UnappliedFieldRule),
            way.contains("gone"),
            "{way}: the summary stands in for the generic words exactly when the rule exists"
        );
        let lines = last_save_report_lines(a);
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with(label) && l.contains(&name)),
            "{way}: the drawer names the rule {name:?}: {lines:?}"
        );
        assert_eq!(a.last_save_report.as_ref().unwrap().unapplied, list);
        // Task 057 §2: a rule is not a field, and it is saved. The banner and
        // the drawer row say so, from the one sentence.
        let reason = a.t(Key::ReasonRuleUnmatched);
        assert_eq!(
            a.unapplied_banner_text(&list).unwrap(),
            a.t(Key::UnappliedBannerRule)
                .replace("{rule}", &name)
                .replace("{reason}", reason),
            "{way}: the rule banner"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with(label) && l.ends_with(reason)),
            "{way}: the drawer row reads the same sentence: {lines:?}"
        );
    }
}

// ── Task 055 §0 / acceptance 7: the longest Japanese banner at the floor (`MIN_SIZE`) ──
//
// MK-036: no JA string truncates the banner. The pair is the longest title
// with the longest detail the reducer can compose (a post-commit contract
// fault: the unverified save-contract detail), plus the raw technical line
// Expert shows inline. It cannot be reached from the real UI without a faulty
// adapter, so it is staged here with the same keys the presenter uses; the
// real UI's reachable worst case is the one capture in the evidence.

#[test]
fn the_longest_japanese_banner_fits_the_smallest_window() {
    let mut a = setup(
        RoutesEmpty,
        Some(AudienceMode::Expert),
        Locale::Ja,
        ThemeChoice::Light,
    );
    let title = a.t(Key::ProblemTitleWorkspaceReload);
    let detail = a.t(Key::ProblemDetailSaveContractUnverified);
    a.last_problem = Some(
        apimokka_model::FriendlyProblem::new(title, detail, None)
            .with_technical("workspace commit status could not be verified"),
    );
    let mut live = Live::new(a, crate::MIN_SIZE);
    let texts = live.texts();
    let find = |needle: &str| {
        texts
            .iter()
            .find(|(t, _)| t == needle)
            .unwrap_or_else(|| panic!("{needle:?} is drawn; drawn: {texts:?}"))
            .1
    };
    let (t, d, x) = (find(title), find(detail), find("✕"));
    println!("title  {t:?}\ndetail {d:?}\n✕      {x:?}");
    let line = crate::theme::line_height::body_small();
    println!("detail height {:.1} px, line height {line:?}", d.height);
    for (name, r) in [("title", t), ("detail", d), ("✕", x)] {
        assert!(
            r.x >= 0.0 && r.x + r.width <= crate::MIN_SIZE.width,
            "{name} inside the width: {r:?}"
        );
        assert!(
            r.y >= 0.0 && r.y + r.height <= crate::MIN_SIZE.height,
            "{name} inside the height: {r:?}"
        );
    }
    assert!(d.x + d.width <= x.x, "the detail ends before the ✕ begins");
    // Whole-text check: the paragraph is laid out in full, so its height is
    // what wrapping needs; the banner must leave room for the workspace.
    let banner_bottom = live
        .texts()
        .iter()
        .filter(|(t, _)| t.starts_with("workspace commit") || t == "詳細を隠す")
        .map(|(_, r)| r.y + r.height)
        .fold(0.0_f32, f32::max);
    println!(
        "banner text ends at y = {banner_bottom:.1} of {}",
        crate::MIN_SIZE.height
    );
    assert!(
        banner_bottom < 350.0,
        "the banner takes under half the window"
    );
}

// ── Task 056 §4: the longest sentence, plus what was already there ────────
//
// The detail is now `{reason} {unchanged}`, longer than any line measured
// before. The worst pair is *found*, not assumed: every refusal a user can
// reach is composed in Japanese, and the widest rejection detail and the
// widest save sentence are the ones laid out at the floor (`MIN_SIZE`).

#[test]
fn the_longest_reason_banners_fit_the_smallest_window() {
    use crate::app::rejection_text_tests::{cases, unapplied};
    let japanese = || {
        setup(
            RoutesEmpty,
            Some(AudienceMode::Expert),
            Locale::Ja,
            ThemeChoice::Light,
        )
    };
    // Display width: a CJK character is two columns wide.
    let width = |s: &str| {
        s.chars()
            .map(|c| if c.is_ascii() { 1 } else { 2 })
            .sum::<usize>()
    };

    let mut probe = japanese();
    let mut worst_detail = (0, "", String::new());
    let mut worst_saved = (0, String::new());
    for case in cases() {
        probe.present_operation_problem(
            case.operation,
            Key::ProblemTitleResponseEdit,
            &case.error,
            case.error.to_string(),
        );
        let detail = probe.last_problem.as_ref().unwrap().detail.clone();
        if width(&detail) > worst_detail.0 {
            worst_detail = (width(&detail), case.what, detail);
        }
        let saved = probe
            .unapplied_banner_text(std::slice::from_ref(&unapplied(&case)))
            .unwrap();
        if width(&saved) > worst_saved.0 {
            worst_saved = (width(&saved), saved);
        }
    }
    println!(
        "widest rejection detail ({}): {}",
        worst_detail.1, worst_detail.2
    );
    println!("widest save sentence: {}", worst_saved.1);

    // Lay one staged app out at the floor (`MIN_SIZE`); assert and print where the banner's
    // text sits. `others` are the banner's other texts, for its bottom edge.
    let measure = |name: &str, app: App, text: &str, others: &[String]| {
        let mut live = Live::new(app, crate::MIN_SIZE);
        let texts = live.texts();
        let rect = |needle: &str| {
            texts
                .iter()
                .find(|(t, _)| t == needle)
                .unwrap_or_else(|| panic!("{name}: {needle:?} is drawn; drawn: {texts:?}"))
                .1
        };
        let d = rect(text);
        let bottom = others
            .iter()
            .map(|o| {
                let r = rect(o);
                r.y + r.height
            })
            .fold(d.y + d.height, f32::max);
        println!(
            "{name}: x {:.1}..{:.1} of {}, y {:.1}..{:.1}, height {:.1}, banner text ends at y {bottom:.1} of {}",
            d.x,
            d.x + d.width,
            crate::MIN_SIZE.width,
            d.y,
            d.y + d.height,
            d.height,
            crate::MIN_SIZE.height
        );
        assert!(
            d.x >= 0.0 && d.x + d.width <= crate::MIN_SIZE.width,
            "{name}: inside the width: {d:?}"
        );
        assert!(
            bottom < 350.0,
            "{name}: the banner takes under half the window: {bottom}"
        );
        if let Some((_, x)) = texts.iter().find(|(t, _)| t == "✕") {
            assert!(d.x + d.width <= x.x, "{name}: the detail ends before the ✕");
        }
    };

    // The rejection banner, with the widest real detail and its technical line.
    let mut a = japanese();
    let title = a.t(Key::ProblemTitleResponseEdit).to_owned();
    a.last_problem = Some(
        apimokka_model::FriendlyProblem::new(title.clone(), worst_detail.2.clone(), None)
            .with_technical("response_status: InvalidStatus"),
    );
    measure(
        "rejection banner",
        a,
        &worst_detail.2,
        &[
            title,
            "response_status: InvalidStatus".into(),
            "詳細を隠す".into(),
        ],
    );

    // The save banner, with the widest real sentence.
    let mut a = japanese();
    a.notice = Some(worst_saved.1.clone());
    measure("save banner", a, &worst_saved.1, &[]);

    // What was measured before this task, kept: the longest contract detail.
    let mut a = japanese();
    let (title, detail) = (
        a.t(Key::ProblemTitleWorkspaceReload).to_owned(),
        a.t(Key::ProblemDetailSaveContractUnverified).to_owned(),
    );
    a.last_problem = Some(
        apimokka_model::FriendlyProblem::new(title.clone(), detail.clone(), None)
            .with_technical("workspace commit status could not be verified"),
    );
    measure(
        "contract banner (task 055)",
        a,
        &detail,
        &[
            title,
            "workspace commit status could not be verified".into(),
            "詳細を隠す".into(),
        ],
    );

    // Task 057 §3: the rule banner, with the longest rule summary the
    // fixtures actually produce (the three workspaces a participant can open).
    let mut summaries: Vec<String> = Vec::new();
    for workspace in [
        apimokka_model::mock::shop_api_mock(),
        apimokka_model::mock::shop_api_canonical_seed(),
        apimokka_model::mock::minimal_workspace("w", "127.0.0.1", 3000, false),
    ] {
        summaries.extend(
            workspace
                .rule_sets
                .iter()
                .flat_map(|rule_set| &rule_set.rules)
                .map(|rule| rule.summary()),
        );
    }
    let longest = summaries
        .iter()
        .max_by_key(|summary| width(summary))
        .expect("the fixtures have rules")
        .clone();
    println!(
        "longest fixture rule summary ({} rules): {longest}",
        summaries.len()
    );
    let mut a = japanese();
    let text = a
        .t(Key::UnappliedBannerRule)
        .replace("{rule}", &longest)
        .replace("{reason}", a.t(Key::ReasonRuleUnmatched));
    println!("rule banner: {text}");
    a.notice = Some(text.clone());
    measure("rule banner", a, &text, &[]);
}

// ── Task 061 (D-47): the wizard does not substitute a port ───────────────

fn wizard_with_port(locale: apimokka_i18n::Locale, port: &str) -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.locale = locale;
    a.update(Message::GoWizard);
    a.update(Message::WizardSetPort(port.into()));
    a
}

#[test]
fn a_port_that_is_no_port_makes_no_workspace_and_says_the_ports_sentence() {
    use apimokka_i18n::Locale;
    use apimokka_model::{FieldError, WorkspaceRootKey, workspace_port::FieldErrorKind};
    for locale in [Locale::En, Locale::Ja] {
        for bad in ["80x", "70000", "0", "", "  ", "-1", "65536", "8080.5", "٨٠"] {
            let mut a = wizard_with_port(locale, bad);
            a.update(Message::WizardCreate);
            assert!(a.snapshot.is_none(), "{bad:?} created a workspace");
            assert_eq!(a.view, AppView::Wizard, "{bad:?} left the wizard");
            assert!(a.notice.is_none(), "{bad:?} said it succeeded");
            assert!(a.last_problem.is_none() && a.confirm_dialog.is_none());
            assert!(
                a.wizard.section_open[0],
                "{bad:?}: the Server section stays shut over its own error"
            );
            // The sentence is the one the save report speaks for this field.
            let want = a.rejection_sentence(
                crate::app::rejection_text::ReasonSubject::Root(WorkspaceRootKey::ListenerPort),
                &FieldError::new("root_value", FieldErrorKind::InvalidInteger),
            );
            assert_eq!(
                a.wizard.port_problem.map(|key| a.t(key).to_owned()),
                Some(want),
                "{bad:?} in {locale:?}"
            );
        }
    }
}

#[test]
fn a_valid_port_creates_the_workspace_on_that_port() {
    for good in ["1", "8080", " 9090 ", "65535"] {
        let mut a = wizard_with_port(apimokka_i18n::Locale::En, good);
        a.update(Message::WizardCreate);
        let session = a.snapshot.as_ref().expect(good);
        assert_eq!(
            session.root_settings.listener_port,
            good.trim().parse::<u16>().unwrap()
        );
        assert!(a.wizard.port_problem.is_none());
    }
}

#[test]
fn typing_in_the_port_takes_the_sentence_away() {
    let mut a = wizard_with_port(apimokka_i18n::Locale::En, "80x");
    a.update(Message::WizardCreate);
    assert!(a.wizard.port_problem.is_some());
    a.update(Message::WizardSetPort("80".into()));
    assert!(a.wizard.port_problem.is_none());
}

#[test]
fn a_refused_port_does_not_ask_to_discard_the_open_workspace() {
    // Unsaved work is open: a good port would raise the discard prompt. A bad
    // one must not — the user would be asked to lose work for nothing.
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a.update(Message::SettingsSetLogFile("logs/a.log".into()));
    assert!(a.requires_workspace_confirmation(), "test setup sanity");
    a.update(Message::GoWizard);
    a.update(Message::WizardSetPort("70000".into()));
    a.update(Message::WizardCreate);
    assert!(a.confirm_dialog.is_none());
    assert_eq!(
        a.snapshot.as_ref().unwrap().root_settings.log_file,
        "logs/a.log"
    );
    assert!(a.wizard.port_problem.is_some());
}

#[test]
fn the_refusal_is_drawn_under_the_port_in_the_wizard() {
    let mut a = wizard_with_port(apimokka_i18n::Locale::En, "70000");
    a.update(Message::WizardCreate);
    let sentence = a.t(Key::ReasonPortRange).to_owned();
    let mut live = Live::new(a, TYPING_WINDOW);
    assert!(live.shows(&sentence));
    live.app.update(Message::WizardSetPort("80".into()));
    assert!(!live.shows(&sentence));
}

#[test]
fn no_fallback_port_stands_in_the_wizards_create_path() {
    // The defect was `parse().unwrap_or(8080)`. 8080 stays the placeholder
    // and the untouched field's default, never a value substituted for text
    // the user typed.
    let source = include_str!("../app.rs").replace("\r\n", "\n");
    assert!(!source.contains("unwrap_or(8080)"));
}

// ── Task 061 (D-42): the log file takes a keystroke ──────────────────────

#[test]
fn the_log_file_takes_typing_and_the_save_lists_it() {
    let mut live = settings_page();
    live.focus_start_of("");
    for c in "a.log".chars() {
        live.type_char(c);
    }
    let session = live.app.snapshot.as_ref().unwrap();
    assert_eq!(session.root_settings.log_file, "a.log");
    assert_eq!(session.root_drafts.log_file, "a.log");
    assert!(live.app.dirty_count > 0, "the edit is a pending change");
}

#[test]
fn a_log_path_that_is_refused_stays_typed_and_is_named_by_the_save() {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a.update(Message::SettingsSetLogFile("/abs/path.log".into()));
    let session = a.snapshot.as_ref().unwrap();
    assert_eq!(session.root_drafts.log_file, "/abs/path.log");
    assert_eq!(session.root_settings.log_file, "");
    let unapplied = session.unapplied_root();
    assert!(
        unapplied.iter().any(|u| matches!(
            u.field,
            UnappliedField::Root(apimokka_model::WorkspaceRootKey::LogFile)
        ) && u.reason.is_some()),
        "{unapplied:?}"
    );
    assert!(a.last_problem.is_some(), "the refusal is said at once");
}

#[test]
fn undoing_a_log_path_puts_the_old_text_back_in_the_field() {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a.update(Message::SettingsSetLogFile("logs/a.log".into()));
    a.update(Message::Undo);
    let session = a.snapshot.as_ref().unwrap();
    assert_eq!(session.root_settings.log_file, "");
    assert_eq!(session.root_drafts.log_file, "");
}

#[test]
fn the_confirm_route_cannot_create_on_a_port_nobody_typed() {
    // A good port raises the discard prompt; the text is then spoiled before
    // the prompt is answered. Proceeding must refuse, not substitute.
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a.update(Message::SettingsSetLogFile("logs/a.log".into()));
    a.update(Message::GoWizard);
    a.update(Message::WizardSetName("new-one".into()));
    a.update(Message::WizardCreate);
    assert!(a.confirm_dialog.is_some(), "test setup sanity");
    a.update(Message::WizardSetPort("80x".into()));
    a.update(Message::ConfirmProceed);
    assert_ne!(a.snapshot.as_ref().unwrap().meta.name, "new-one");
    assert!(a.wizard.port_problem.is_some());
}

// ── Task 062: queue size is a value, not a field (D-42, D-59) ────────────

#[test]
fn the_settings_queue_size_is_drawn_as_a_value_and_no_input_holds_it() {
    let mut live = settings_page();
    let label = live.app.t(Key::SettingsTraceQueueSize).to_owned();
    assert!(live.shows(&label), "the label stays");
    assert!(live.shows("1024"), "the value is drawn as text");
    assert!(
        live.probe().0.iter().all(|input| input.value != "1024"),
        "no text input holds it"
    );
}

#[test]
fn the_wizard_does_not_ask_for_a_queue_size() {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::GoWizard);
    for section in 0..2 {
        a.update(Message::WizardToggleSection(section));
    }
    let mut live = Live::new(a, TYPING_WINDOW);
    assert!(live.probe().0.iter().all(|input| input.value != "1024"));
    assert!(!live.shows("Queue size"));
}

// ── Task 063 (D-60): the wizard asks nothing about trace ─────────────────

#[test]
fn the_wizard_draws_no_trace_section_in_either_locale_or_mode() {
    use apimokka_i18n::Locale;
    use apimokka_model::AudienceMode;
    for locale in [Locale::En, Locale::Ja] {
        for mode in [AudienceMode::Guided, AudienceMode::Expert] {
            let mut a = App::new().0;
            a.update(Message::ChooseAudienceMode(mode));
            a.locale = locale;
            a.update(Message::GoWizard);
            // Every section open, so nothing hides behind a disclosure.
            for section in 0..2 {
                a.update(Message::WizardToggleSection(section));
            }
            let mut live = Live::new(a, TYPING_WINDOW);
            let drawn: Vec<String> = live.texts().into_iter().map(|(text, _)| text).collect();
            let named = |needle: &str| drawn.iter().any(|text| text.contains(needle));
            assert!(
                !named("Trace") && !named("trace") && !named("トレース"),
                "{locale:?}/{mode:?}: {drawn:?}"
            );
            // The form still ends in its action bar.
            assert!(
                drawn.iter().any(|t| t == live.app.t(Key::BtnCancel))
                    && drawn.iter().any(|t| t == live.app.t(Key::BtnCreate)),
                "{locale:?}/{mode:?}: {drawn:?}"
            );
        }
    }
}

#[test]
fn the_wizards_walk_ends_in_cancel_then_create_with_every_section_open() {
    use crate::regions::{Region, WizardField};
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::GoWizard);
    for section in 0..2 {
        a.update(Message::WizardToggleSection(section));
    }
    // A third toggle is not a section: it must not exist, nor panic.
    a.update(Message::WizardToggleSection(2));
    let order = Region::order_for(&a);
    assert_eq!(
        &order[order.len() - 2..],
        &[
            Region::Wizard(WizardField::Cancel),
            Region::Wizard(WizardField::Create)
        ]
    );
    assert_eq!(
        order[order.len() - 3],
        Region::Wizard(WizardField::Starter),
        "nothing stands between the last section and the action bar"
    );
}

// ── Task 064 (D-61): the folder is where the workspace is ────────────────

/// Create a workspace through the wizard with `folder` typed and `starter`
/// chosen; return the app on the Workspace view.
fn created_with_folder(starter: super::WizardStarter, folder: &str) -> App {
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::GoWizard);
    a.update(Message::WizardSetName("fresh".into()));
    a.update(Message::WizardSetStarter(starter));
    a.update(Message::WizardSetFolder(folder.into()));
    a.update(Message::WizardCreate);
    assert_eq!(a.snapshot.as_ref().expect("created").meta.name, "fresh");
    a
}

#[test]
fn the_path_shown_is_the_folder_typed_for_every_starter() {
    use super::WizardStarter::{Empty, Minimal, ShopApi};
    for starter in [Empty, Minimal, ShopApi] {
        let mut a = created_with_folder(starter, "/srv/mocks");
        let session = a.snapshot.as_ref().unwrap();
        assert_eq!(session.meta.path, "/srv/mocks/apimock.toml", "{starter:?}");
        assert_eq!(session.identity.path, "/srv/mocks/apimock.toml");
        // And the screen that shows it says the same.
        a.update(Message::ToggleWorkspaceMenu);
        let mut live = Live::new(a, TYPING_WINDOW);
        assert!(live.shows("/srv/mocks/apimock.toml"), "{starter:?}");
        assert!(!live.shows("~/fresh/apimock.toml"), "{starter:?}");
    }
}

#[test]
fn an_empty_or_blank_folder_keeps_the_default_path_for_every_starter() {
    use super::WizardStarter::{Empty, Minimal, ShopApi};
    for starter in [Empty, Minimal, ShopApi] {
        for folder in ["", "   "] {
            let a = created_with_folder(starter, folder);
            assert_eq!(
                a.snapshot.as_ref().unwrap().meta.path,
                "~/fresh/apimock.toml",
                "{starter:?} / {folder:?}"
            );
        }
    }
}

#[test]
fn the_folder_is_joined_as_text_with_one_separator_and_nothing_else() {
    for (typed, shown) in [
        ("/srv/mocks/", "/srv/mocks/apimock.toml"),
        ("  /srv/mocks  ", "/srv/mocks/apimock.toml"),
        ("~/work/../x", "~/work/../x/apimock.toml"),
        (r"C:\mocks\", r"C:\mocks\apimock.toml"),
        ("relative dir", "relative dir/apimock.toml"),
        ("/", "/apimock.toml"),
    ] {
        let a = created_with_folder(super::WizardStarter::Minimal, typed);
        assert_eq!(a.snapshot.as_ref().unwrap().meta.path, shown, "{typed:?}");
    }
}

#[test]
fn the_dashboard_lists_recent_workspaces_not_the_one_just_created() {
    // Recorded so the next reader does not look for the typed folder there:
    // the Dashboard's rows are the fixed recent list, a different source from
    // the created workspace's `meta.path`.
    let a = created_with_folder(super::WizardStarter::Empty, "/srv/mocks");
    let rows = crate::regions::dashboard_filtered_workspaces(&a);
    assert!(rows.iter().all(|row| row.name != "fresh"));
    assert!(rows.iter().all(|row| !row.path.contains("/srv/mocks")));
}
