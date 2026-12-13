//! Task 056 §6 (carried from task 055's review): the census of which
//! user-facing sentence each production file asks for, and how often.
//!
//! Task 055 moved every banner string into the locale tables and proved the
//! English byte for byte, but nothing guarded *which key a call site names*:
//! two reviewer mutations that swapped a title key (`header-condition` →
//! `body-condition`, `rule-set-creation` → `configuration-edit`) left every
//! test green. This table records, per production file, each key of the
//! problem, reason, creation-notice and unapplied families and its count. A
//! swap inside one file leaves the *set* of keys unchanged and moves the
//! *counts*, which is why these are counts.
//!
//! It is the house pattern of `app/control_census.rs` — a recorded table that
//! fails when a file changes without it — and it counts source occurrences,
//! not executions: a key named once in a helper called from three places is
//! one. It proves which key a site names, not that the string is right
//! (`localised_problems_tests` and `rejection_text_tests` prove that), and not
//! that a site is reached (the headless cases do).
//!
//! **When this fails**: read the sites it names, decide whether the change
//! was meant, and update the row. Do not delete a row to make it pass.
//!
//! Boundary decision: single-responsibility — one table and the one test that
//! compares it; the files it reads come from the same tree walk the control
//! census uses, so a new file cannot be missed.

use std::collections::BTreeMap;

const FAMILIES: &[&str] = &["Problem", "Reason", "WizardCreated", "Unapplied"];

/// A file that is test code, wholly: it is not the application's wording.
///
/// By name where the tree names them (`*_tests.rs`, `tests_*`, `headless_*`,
/// a `tests/` directory); and by content for a file that holds `#[test]`s but
/// no `#[cfg(test)]` of its own, because its parent mounts it under the
/// attribute (`drawers.rs`, `region_cursor.rs`). A production file with an
/// inline test module carries the marker itself and is cut there instead.
pub(super) fn is_test_file(path: &str, contents: &str) -> bool {
    let stem = path.rsplit('/').next().unwrap_or(path);
    path.split('/').any(|part| part == "tests")
        || stem.starts_with("tests")
        || stem.starts_with("headless_")
        || stem.ends_with("_tests.rs")
        || matches!(stem, "control_census.rs" | "key_census.rs")
        || (contents.contains("#[test]") && !contents.contains("#[cfg(test)]"))
}

/// `Key::Name` occurrences of the censused families in one file's production
/// part (everything before its first `#[cfg(test)]`).
fn count_keys(contents: &str) -> BTreeMap<String, usize> {
    let production = contents.split("#[cfg(test)]").next().unwrap_or(contents);
    let mut counts = BTreeMap::new();
    let mut rest = production;
    while let Some(at) = rest.find("Key::") {
        let before = rest[..at].chars().next_back();
        rest = &rest[at + "Key::".len()..];
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue; // `WorkspaceRootKey::…`, not an i18n key
        }
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if FAMILIES.iter().any(|family| name.starts_with(family)) {
            *counts.entry(name).or_insert(0) += 1;
        }
    }
    counts
}

/// (file relative to `src/`, key, count). Recorded 2026-12-08 (task 056); task 057 moved the rule rows.
const EXPECTED: &[(&str, &str, usize)] = &[
    ("app.rs", "ProblemDetailAdmission", 1),
    ("app.rs", "ProblemDetailCachedContract", 1),
    ("app.rs", "ProblemDetailEditContract", 1),
    ("app.rs", "ProblemDetailFallbackSave", 1),
    ("app.rs", "ProblemDetailFieldRejected", 1),
    ("app.rs", "ProblemDetailRejected", 1),
    ("app.rs", "ProblemDetailSaveContractUnverified", 1),
    ("app.rs", "ProblemDetailSaveContractVerified", 1),
    ("app.rs", "ProblemDetailSaveIncomplete", 1),
    ("app.rs", "ProblemDetailWorkspaceSave", 1),
    ("app.rs", "ProblemTitleConfigurationEdit", 2),
    ("app.rs", "ProblemTitleFallbackSave", 1),
    ("app.rs", "ProblemTitleListenerPort", 1),
    ("app.rs", "ProblemTitleRuleSetCreation", 1),
    ("app.rs", "ProblemTitleSaveIncomplete", 1),
    ("app.rs", "ProblemTitleWorkspaceOpen", 1),
    ("app.rs", "ProblemTitleWorkspaceReload", 1),
    ("app.rs", "ProblemTitleWorkspaceSave", 1),
    ("app.rs", "WizardCreatedNotice", 1),
    ("app.rs", "WizardCreatedStarterEmpty", 1),
    ("app.rs", "WizardCreatedStarterMinimal", 1),
    ("app.rs", "WizardCreatedStarterShopApi", 1),
    ("app/drafts.rs", "ProblemTitleBodyCondition", 1),
    ("app/drafts.rs", "ProblemTitleHeaderCondition", 1),
    ("app/drafts.rs", "ProblemTitleResponseEdit", 2),
    ("app/drafts.rs", "ProblemTitleRuleEdit", 1),
    ("app/drafts.rs", "ProblemTitleRulePriority", 1),
    ("app/drafts.rs", "ProblemTitleRuleWeight", 1),
    ("app/drafts.rs", "ProblemTitleWorkspaceSetting", 1),
    ("app/rejection_text.rs", "ReasonBodyInteger", 1),
    ("app/rejection_text.rs", "ReasonBodyJson", 1),
    ("app/rejection_text.rs", "ReasonBodyNumber", 1),
    ("app/rejection_text.rs", "ReasonBodyPath", 1),
    ("app/rejection_text.rs", "ReasonDelay", 1),
    ("app/rejection_text.rs", "ReasonHeaderName", 1),
    ("app/rejection_text.rs", "ReasonHostNotIp", 1),
    ("app/rejection_text.rs", "ReasonMethod", 1),
    ("app/rejection_text.rs", "ReasonNoValue", 1),
    ("app/rejection_text.rs", "ReasonPathBackslash", 1),
    ("app/rejection_text.rs", "ReasonPathDotComponent", 1),
    ("app/rejection_text.rs", "ReasonPathEmpty", 1),
    ("app/rejection_text.rs", "ReasonPathEmptyComponent", 1),
    ("app/rejection_text.rs", "ReasonPathRelative", 1),
    ("app/rejection_text.rs", "ReasonPatternEmpty", 1),
    ("app/rejection_text.rs", "ReasonPortRange", 2),
    ("app/rejection_text.rs", "ReasonPriority", 1),
    ("app/rejection_text.rs", "ReasonStatus", 1),
    ("app/rejection_text.rs", "ReasonUnsaid", 3),
    ("app/rejection_text.rs", "ReasonUrlOperatorWithoutPath", 1),
    ("app/rejection_text.rs", "ReasonUrlPathWithoutOperator", 1),
    ("app/rejection_text.rs", "ReasonWeight", 1),
    ("app/runtime.rs", "ProblemActionReload", 1),
    ("app/runtime.rs", "ProblemActionRestart", 1),
    ("app/runtime.rs", "ProblemActionRuntime", 1),
    ("app/runtime.rs", "ProblemDetailNewerSaved", 1),
    ("app/runtime.rs", "ProblemDetailRuntimeRetained", 1),
    ("app/runtime.rs", "ProblemTitleNewerSaved", 1),
    ("app/runtime.rs", "ProblemTitleRuntimeAction", 1),
    ("app/runtime.rs", "ProblemTitleWorkspaceReload", 2),
    ("app/unapplied_text.rs", "ReasonRuleUnmatched", 1),
    ("app/unapplied_text.rs", "UnappliedBannerMany", 1),
    ("app/unapplied_text.rs", "UnappliedBannerOne", 1),
    ("app/unapplied_text.rs", "UnappliedBannerRule", 1),
    ("app/unapplied_text.rs", "UnappliedDrawerLine", 1),
    ("app/unapplied_text.rs", "UnappliedFieldBody", 1),
    ("app/unapplied_text.rs", "UnappliedFieldHeader", 1),
    ("app/unapplied_text.rs", "UnappliedFieldLine", 1),
    ("app/unapplied_text.rs", "UnappliedFieldLineNothing", 1),
    ("app/unapplied_text.rs", "UnappliedFieldRespondFile", 1),
    ("app/unapplied_text.rs", "UnappliedFieldRespondMode", 1),
    ("app/unapplied_text.rs", "UnappliedFieldRule", 1),
    ("app/unapplied_text.rs", "UnappliedFieldUrlPathOp", 1),
    ("app/unapplied_text.rs", "UnappliedLabel", 1),
    ("app/unapplied_text.rs", "UnappliedReasonNothing", 1),
    ("app/unapplied_text.rs", "UnappliedReasonStored", 1),
];

#[test]
fn every_production_file_asks_for_the_keys_it_is_recorded_as_asking_for() {
    let mut actual: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut scanned = Vec::new();
    for (path, contents) in crate::app::tests_mk023::all_source_files() {
        if is_test_file(&path, &contents) {
            continue;
        }
        scanned.push(path.clone());
        for (key, count) in count_keys(&contents) {
            actual.insert((path.clone(), key), count);
        }
    }
    for known in [
        "app.rs",
        "app/drafts.rs",
        "app/runtime.rs",
        "app/unapplied_text.rs",
        "shell/view.rs",
    ] {
        assert!(
            scanned.iter().any(|p| p == known),
            "the walk reaches {known}: {scanned:?}"
        );
    }

    let expected: BTreeMap<(String, String), usize> = EXPECTED
        .iter()
        .map(|&(file, key, count)| ((file.to_owned(), key.to_owned()), count))
        .collect();

    let mut problems = Vec::new();
    for (row, count) in &actual {
        match expected.get(row) {
            Some(recorded) if recorded == count => {}
            Some(recorded) => problems.push(format!(
                "{} · {}: recorded {recorded}, counted {count}",
                row.0, row.1
            )),
            None => problems.push(format!(
                "{} · {}: counted {count}, not recorded",
                row.0, row.1
            )),
        }
    }
    for (row, recorded) in &expected {
        if !actual.contains_key(row) {
            problems.push(format!(
                "{} · {}: recorded {recorded}, no longer used",
                row.0, row.1
            ));
        }
    }
    if !problems.is_empty() {
        let table: String = actual
            .iter()
            .map(|((file, key), count)| format!("    (\"{file}\", \"{key}\", {count}),\n"))
            .collect();
        panic!(
            "the key census in app/key_census.rs is stale:\n{}\n\nthe table as counted now:\n{table}",
            problems.join("\n")
        );
    }
}

#[test]
fn the_census_reads_what_it_means_to() {
    let counts = count_keys(
        "self.t(Key::ProblemTitleRuleEdit); Key::ProblemTitleRuleEdit; \
         WorkspaceRootKey::ListenerPort; Key::SettingsPort; \
         #[cfg(test)] Key::ProblemTitleRuleEdit;",
    );
    assert_eq!(counts.get("ProblemTitleRuleEdit"), Some(&2), "{counts:?}");
    assert_eq!(
        counts.len(),
        1,
        "other families and the test part are not counted: {counts:?}"
    );
    assert!(
        is_test_file("app/runtime_tests.rs", "") && is_test_file("app/headless_unapplied.rs", "")
    );
    assert!(is_test_file("app/drawers.rs", "#[test]\nfn a() {}"));
    assert!(!is_test_file(
        "app/drafts.rs",
        "fn a() {}\n#[cfg(test)]\nmod t { #[test] fn b() {} }"
    ));
    assert!(!is_test_file("match_test/mod.rs", ""));
}
