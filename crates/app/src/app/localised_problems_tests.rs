//! Task 055 (MK-065): the banner and the creation notice speak the user's
//! language, and say in English exactly what the tree always said.
//!
//! These are statements about *state*: what `last_problem` and `notice` hold,
//! read from `App::update`, in each locale. Nothing here needs pixels.
//!
//! Boundary decision: single-responsibility — one subject, the reducer's
//! user-visible strings; the technical line is asserted here too because it is
//! the half of the banner this task must leave alone.

use super::*;
use crate::message::Message;
use apimokka_i18n::{Key, Locale};

fn workspace(locale: Locale) -> App {
    let mut a = App::new().0;
    a.update(Message::ChangeLocale(locale));
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a
}

fn english(key: Key) -> &'static str {
    Locale::En.t(key)
}

/// What `last_problem` holds, as (title, detail, technical).
fn held(a: &App) -> (String, String, String) {
    let p = a.last_problem.as_ref().expect("a problem is up");
    (
        p.title.clone(),
        p.detail.clone(),
        p.technical_detail.clone().unwrap_or_default(),
    )
}

// ── MK-065 §6: English is what the tree always showed ─────────────────────

/// The literals the reducer carried before this task, moved into the table
/// byte for byte (acceptance 4). A change to English is now a change here.
#[test]
fn english_is_what_the_tree_always_showed() {
    let table: &[(Key, &str)] = &[
        (
            Key::ProblemTitleWorkspaceSetting,
            "Workspace setting rejected",
        ),
        (Key::ProblemTitleListenerPort, "Listener port rejected"),
        (Key::ProblemTitleRuleEdit, "Rule edit rejected"),
        (Key::ProblemTitleResponseEdit, "Response edit rejected"),
        (
            Key::ProblemTitleHeaderCondition,
            "Header condition rejected",
        ),
        (Key::ProblemTitleBodyCondition, "Body condition rejected"),
        (Key::ProblemTitleRuleWeight, "Rule weight rejected"),
        (Key::ProblemTitleRulePriority, "Rule priority rejected"),
        (
            Key::ProblemTitleConfigurationEdit,
            "Configuration edit rejected",
        ),
        (
            Key::ProblemTitleWorkspaceReload,
            "Workspace reload required",
        ),
        (Key::ProblemTitleRuntimeAction, "Runtime action failed"),
        (
            Key::ProblemTitleNewerSaved,
            "Newer saved configuration is pending",
        ),
        (Key::ProblemTitleWorkspaceSave, "Workspace save failed"),
        (Key::ProblemTitleFallbackSave, "Fallback save failed"),
        (Key::ProblemTitleSaveIncomplete, "Save did not complete"),
        (
            Key::ProblemTitleWorkspaceOpen,
            "The workspace could not be opened",
        ),
        (
            Key::ProblemTitleRuleSetCreation,
            "Rule-set creation rejected",
        ),
        (
            Key::ProblemDetailFieldRejected,
            "The canonical workspace was not changed. Correct the field and try again.",
        ),
        (
            Key::ProblemDetailEditContract,
            "The workspace returned changed canonical state, but its result violated the editing contract. Reload the workspace before editing again.",
        ),
        (
            Key::ProblemDetailCachedContract,
            "The cached canonical workspace was retained, but validation no longer matches the workspace port. Reload before editing again.",
        ),
        (
            Key::ProblemDetailSaveContractVerified,
            "The verified saved prefix was retained, but the workspace result violated the save contract. Reload the workspace before editing or retrying.",
        ),
        (
            Key::ProblemDetailSaveContractUnverified,
            "Workspace commit status could not be verified because the adapter result violated the save contract. Reload the workspace before editing or retrying.",
        ),
        (
            Key::ProblemDetailRuntimeRetained,
            "The saved-configuration runtime phase was retained. Retry the available server action.",
        ),
        (
            Key::ProblemDetailNewerSaved,
            "Runtime action succeeded; newer saved configuration still needs {action}.",
        ),
        (
            Key::ProblemDetailWorkspaceSave,
            "Review the last save attempt. The verified prefix was retained; retry the remaining scopes.",
        ),
        (
            Key::ProblemDetailFallbackSave,
            "Review the last save attempt. Successfully written scopes were retained; retry the remaining fallback files.",
        ),
        (
            Key::ProblemDetailSaveIncomplete,
            "Review the last save attempt before retrying.",
        ),
        (
            Key::ProblemDetailAdmission,
            "The workspace contains configuration that cannot be admitted. Correct it and try again.",
        ),
        (Key::ProblemActionReload, "reload"),
        (Key::ProblemActionRestart, "restart"),
        (Key::ProblemActionRuntime, "runtime action"),
        (
            Key::WizardCreatedNotice,
            "Workspace \"{name}\" created. {starter}",
        ),
        (
            Key::WizardCreatedStarterEmpty,
            "Add a rule set to get started.",
        ),
        (
            Key::WizardCreatedStarterMinimal,
            "A starter GET /health rule is ready.",
        ),
        (
            Key::WizardCreatedStarterShopApi,
            "Shop API example rules are loaded.",
        ),
    ];
    for (key, want) in table {
        assert_eq!(english(*key), *want, "{key:?}");
    }
    // Every placeholder a translation could drop is in both locales.
    for (key, _) in table {
        for placeholder in ["{action}", "{name}", "{starter}"] {
            assert_eq!(
                english(*key).contains(placeholder),
                Locale::Ja.t(*key).contains(placeholder),
                "{key:?} keeps {placeholder} in Japanese"
            );
        }
    }
}

// ── The channel, per locale ───────────────────────────────────────────────

#[test]
fn a_rejection_is_in_the_users_language_and_its_technical_line_is_untouched() {
    for locale in [Locale::En, Locale::Ja] {
        let mut a = workspace(locale);
        a.update(Message::SettingsSetPort("70000".into()));
        let (title, detail, technical) = held(&a);
        assert_eq!(title, a.t(Key::ProblemTitleWorkspaceSetting), "{locale:?}");
        // Task 056: the detail now says why, from the reason table; the
        // technical-line assertions below are task 055's and are unchanged.
        let said = a
            .t(Key::ProblemDetailRejected)
            .replace("{reason}", a.t(Key::ReasonPortRange));
        assert_eq!(detail, said, "{locale:?}");
        // §3: raw by contract, byte for byte, in either locale.
        assert_eq!(technical, "root_value: ValueOutOfRange", "{locale:?}");
        if locale == Locale::Ja {
            assert_ne!(title, english(Key::ProblemTitleWorkspaceSetting));
            assert_ne!(detail, english(Key::ProblemDetailRejected));
        }

        a.update(Message::SettingsSetPort("abc".into()));
        let (title, detail, technical) = held(&a);
        assert_eq!(title, a.t(Key::ProblemTitleListenerPort), "{locale:?}");
        assert_eq!(
            detail, said,
            "{locale:?}: text that is no number says the port's sentence"
        );
        assert_eq!(technical, "invalid digit found in string", "{locale:?}");
    }
}

#[test]
fn a_save_failure_is_in_the_users_language_and_its_technical_line_is_untouched() {
    use crate::app::global_save::FallbackSaveError;
    for locale in [Locale::En, Locale::Ja] {
        let mut a = workspace(locale);
        let key = a.fallback_saved.keys().next().cloned().expect("a file");
        a.fallback_drafts.insert(
            key.clone(),
            iced::widget::text_editor::Content::with_text("{\"typed\":1}"),
        );
        a.recompute_dirty();
        a.save_workspace_and_fallbacks_with(|_, _, _| {
            Err(FallbackSaveError::new("injected fallback failure"))
        });
        let (title, detail, technical) = held(&a);
        assert_eq!(title, a.t(Key::ProblemTitleFallbackSave), "{locale:?}");
        assert_eq!(detail, a.t(Key::ProblemDetailFallbackSave), "{locale:?}");
        assert_eq!(technical, "injected fallback failure", "{locale:?}");

        // The arm no failure of its own reaches: a report that is complete.
        a.last_save_report.as_mut().unwrap().fallback = FallbackSaveReport::Completed {
            written_keys: Vec::new(),
        };
        a.present_global_save_problem(GlobalSaveCompletion::Failed);
        let (title, detail, technical) = held(&a);
        assert_eq!(title, a.t(Key::ProblemTitleSaveIncomplete), "{locale:?}");
        assert_eq!(detail, a.t(Key::ProblemDetailSaveIncomplete), "{locale:?}");
        assert_eq!(technical, "global save completion: Failed", "{locale:?}");
        if locale == Locale::Ja {
            assert_ne!(detail, english(Key::ProblemDetailSaveIncomplete));
        }
    }
}

#[test]
fn the_creation_notice_is_one_key_with_two_placeholders_per_starter() {
    for locale in [Locale::En, Locale::Ja] {
        for (starter, clause) in [
            (WizardStarter::Empty, Key::WizardCreatedStarterEmpty),
            (WizardStarter::Minimal, Key::WizardCreatedStarterMinimal),
            (WizardStarter::ShopApi, Key::WizardCreatedStarterShopApi),
        ] {
            let mut a = App::new().0;
            a.update(Message::ChangeLocale(locale));
            a.update(Message::ChooseAudienceMode(
                apimokka_model::AudienceMode::Expert,
            ));
            a.update(Message::WizardSetName("inventory".into()));
            a.update(Message::WizardSetStarter(starter));
            a.update(Message::WizardCreate);
            let want = a
                .t(Key::WizardCreatedNotice)
                .replace("{name}", "inventory")
                .replace("{starter}", a.t(clause));
            assert_eq!(a.notice.as_deref(), Some(want.as_str()), "{locale:?}");
            assert!(!want.contains('{'), "no placeholder is left: {want}");
        }
    }
    let mut a = App::new().0;
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::WizardSetName("inventory".into()));
    a.update(Message::WizardSetStarter(WizardStarter::Minimal));
    a.update(Message::WizardCreate);
    assert_eq!(
        a.notice.as_deref(),
        Some("Workspace \"inventory\" created. A starter GET /health rule is ready."),
        "English is the sentence the tree always composed"
    );
}

// ── Acceptance 1 and 2: a literal cannot get back in ──────────────────────

/// Production code passes no string literal as a `FriendlyProblem` title or
/// detail, and sets no notice from a literal. The presenters take a `Key`, so
/// a literal is a type error there; this covers the places a `FriendlyProblem`
/// is built directly, and the notice channel.
///
/// Every production file is read, by the tree walk the control census and the
/// key census use (`all_source_files`, the one place the rig's isolation guard
/// allows a filesystem read), so a new file cannot be missed.
#[test]
fn no_production_source_builds_a_problem_from_a_literal() {
    let files = crate::app::tests_mk023::all_source_files();
    let mut found = Vec::new();
    let mut seen = 0;
    for (name, source) in &files {
        if super::key_census::is_test_file(name, source) {
            continue;
        }
        let production = source.split("#[cfg(test)]").next().unwrap();
        let mut rest = production;
        while let Some(at) = rest.find("FriendlyProblem::new(") {
            seen += 1;
            rest = &rest[at + "FriendlyProblem::new(".len()..];
            // The call's own arguments, split at depth 0 only, so a
            // `.replace("{action}", …)` inside an argument is not one.
            let (mut depth, mut start, mut args) = (0usize, 0usize, Vec::new());
            for (i, c) in rest.char_indices() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' if depth == 0 => {
                        args.push(&rest[start..i]);
                        break;
                    }
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        args.push(&rest[start..i]);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            for arg in args.iter().take(2) {
                let arg = arg.trim_start();
                if arg.starts_with('"') || arg.starts_with("format!") {
                    found.push(format!("{name}: {}", arg.lines().next().unwrap_or("")));
                }
            }
        }
    }
    // Eight production constructors (task 055's walk). `>=`, not `>`: the
    // slack the review found at 7 would let a constructor hide above a
    // `#[cfg(test)]` and still pass.
    assert!(
        seen >= 8,
        "the scan found only {seen} constructors; it is blind"
    );
    // The notice channel: `self.notice = Some(<literal>)` is the other half
    // of acceptance 1.
    let mut notices = 0;
    for (name, source) in &files {
        if super::key_census::is_test_file(name, source) {
            continue;
        }
        let production = source.split("#[cfg(test)]").next().unwrap();
        for part in production.split("notice = Some(").skip(1) {
            notices += 1;
            let arg = part.trim_start();
            if arg.starts_with('"') || arg.starts_with("format!") {
                found.push(format!(
                    "{name}: notice {}",
                    arg.lines().next().unwrap_or("")
                ));
            }
        }
    }
    assert!(
        notices >= 2,
        "the scan found {notices} notice assignments; it is blind"
    );
    assert!(
        found.is_empty(),
        "literal problem or notice text: {found:?}"
    );
}
