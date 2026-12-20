use apimokka_i18n::Locale;
use apimokka_model::AudienceMode;

use crate::app::App;
use crate::match_test::{
    ConditionIdentity, ConditionOutcome, EvaluationError, TestRuleOutcome, TestRuleResult,
    UnsupportedReason, unsupported_conditions,
};
use crate::message::Message;

fn expert_app() -> App {
    let mut app = App::new().0;
    app.update(Message::ChooseAudienceMode(AudienceMode::Expert));
    app.update(Message::OpenWorkspace("test".into()));
    let first_rule = app.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    app.update(Message::SelectRule(first_rule));
    app.update(Message::TestRuleOpen);
    app
}

fn expert_app_with_payload(payload: apimokka_model::RulePayload) -> App {
    let mut app = App::new().0;
    app.update(Message::ChooseAudienceMode(AudienceMode::Expert));
    let mut seed = apimokka_model::mock::shop_api_canonical_seed();
    seed.rule_sets[0].rules[0].payload = payload;
    assert!(app.install_workspace(seed));
    let first_rule = app.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    app.update(Message::SelectRule(first_rule));
    app.update(Message::TestRuleOpen);
    app
}

#[test]
fn dialog_renders_all_outcomes_in_both_locales() {
    for locale in [Locale::En, Locale::Ja] {
        for outcome in [
            TestRuleOutcome::Matched,
            TestRuleOutcome::NoMatch,
            TestRuleOutcome::Unsupported,
            TestRuleOutcome::Error,
        ] {
            let mut app = expert_app();
            app.update(Message::ChangeLocale(locale));
            app.test_rule.result = Some(TestRuleResult {
                outcome,
                diagnostics: Vec::new(),
                compared_path: None,
                conditions: vec![crate::match_test::ConditionResult {
                    condition: ConditionIdentity::Method,
                    outcome: match outcome {
                        TestRuleOutcome::Matched => ConditionOutcome::Passed,
                        TestRuleOutcome::NoMatch => ConditionOutcome::Failed,
                        TestRuleOutcome::Unsupported => ConditionOutcome::Unsupported {
                            reason: UnsupportedReason::ConfiguredMethod("HEAD".into()),
                        },
                        TestRuleOutcome::Error => ConditionOutcome::Error {
                            reason: EvaluationError::InvalidConfiguredJson,
                        },
                    },
                }],
            });
            let lines = crate::screens::test_rule::result_lines(
                &app,
                app.test_rule.result.as_ref().unwrap(),
            );
            assert_eq!(lines.len(), 1);
            let (expected_title, expected_detail) = match (locale, outcome) {
                (Locale::En, TestRuleOutcome::Matched) => ("✓ Matched", "passed"),
                (Locale::En, TestRuleOutcome::NoMatch) => ("◯ No match", "failed"),
                (Locale::En, TestRuleOutcome::Unsupported) => (
                    "? Unable to verify",
                    "unsupported — configured method is unsupported: HEAD",
                ),
                (Locale::En, TestRuleOutcome::Error) => {
                    ("! Error", "error — configured value is invalid")
                }
                (Locale::Ja, TestRuleOutcome::Matched) => ("✓ マッチ", "成功"),
                (Locale::Ja, TestRuleOutcome::NoMatch) => ("◯ マッチなし", "失敗"),
                (Locale::Ja, TestRuleOutcome::Unsupported) => (
                    "? 検証できません",
                    "未対応 — 設定されたメソッドは未対応です: HEAD",
                ),
                (Locale::Ja, TestRuleOutcome::Error) => ("! エラー", "エラー — 設定値が無効です"),
            };
            assert_eq!(
                crate::screens::test_rule::result_title(&app, outcome),
                expected_title
            );
            assert!(lines[0].contains(expected_detail), "{:?}", lines[0]);
            let _ = crate::screens::test_rule::view(&app);
        }
    }
}

#[test]
fn the_only_unable_to_verify_reason_left_is_a_method_and_it_reads_in_both_locales() {
    // Task 069: every operator the Rule editor offers is verifiable, so the
    // one remaining refusal is a configured method the engine does not match.
    for (locale, expected) in [
        (Locale::En, "configured method is unsupported: HEAD"),
        (Locale::Ja, "設定されたメソッドは未対応です: HEAD"),
    ] {
        let mut app = expert_app();
        app.update(Message::ChangeLocale(locale));
        let result = TestRuleResult {
            outcome: TestRuleOutcome::Unsupported,
            diagnostics: Vec::new(),
            compared_path: None,
            conditions: vec![crate::match_test::ConditionResult {
                condition: ConditionIdentity::Method,
                outcome: ConditionOutcome::Unsupported {
                    reason: UnsupportedReason::ConfiguredMethod("HEAD".into()),
                },
            }],
        };
        let lines = crate::screens::test_rule::result_lines(&app, &result);
        assert!(lines[0].contains(expected), "{:?}", lines[0]);
    }
}

#[test]
fn escape_closes_test_rule_dialog() {
    let mut app = expert_app();
    assert!(app.test_rule.open);
    app.update(Message::EscapePressed);
    assert!(!app.test_rule.open);
}

#[test]
fn every_request_input_edit_invalidates_a_stored_result() {
    let edits = [
        Message::TestRuleSetMethod("POST".into()),
        Message::TestRuleSetPath("/changed".into()),
        Message::TestRuleSetHeaders("x-test: changed".into()),
        Message::TestRuleSetBody(r#"{"changed":true}"#.into()),
    ];
    for edit in edits {
        let mut app = expert_app();
        app.update(Message::TestRuleRun);
        assert!(app.test_rule.result.is_some(), "Run must store a result");
        app.update(edit);
        assert!(
            app.test_rule.result.is_none(),
            "editing visible request input must invalidate its result"
        );
        let _ = crate::screens::test_rule::view(&app);
    }
}

#[test]
fn a_verifiable_rule_discloses_no_limitation_and_an_unmatchable_method_does() {
    // Task 069: URL EndsWith is verified, so nothing is disclosed before the
    // run and the run says Matched. A configured method the engine does not
    // match (not installable through the editor, so built by hand) is the one
    // remaining limitation.
    let mut app = expert_app_with_payload(apimokka_model::RulePayload {
        url_path: "end".into(),
        url_path_op: Some(apimokka_model::UrlPathOp::EndsWith),
        ..apimokka_model::RulePayload::default()
    });
    app.test_rule.method = "GET".into();
    app.test_rule.url_path = "/the/end".into();
    app.test_rule.result = None;

    assert!(unsupported_conditions(app.selected_rule().map(|rule| &rule.payload)).is_empty());
    let _ = crate::screens::test_rule::view(&app);
    app.update(Message::TestRuleRun);
    let result = app.test_rule.result.as_ref().unwrap();
    assert_eq!(result.outcome, TestRuleOutcome::Matched);
    let lines = crate::screens::test_rule::result_lines(&app, result);
    assert_eq!(lines.len(), 2, "the method (Any) then the URL condition");
    assert!(
        lines[1].starts_with("Path") && lines[1].contains("passed"),
        "{:?}",
        lines[1]
    );

    let by_hand = apimokka_model::RulePayload {
        method: "HEAD".into(),
        ..apimokka_model::RulePayload::default()
    };
    assert_eq!(unsupported_conditions(Some(&by_hand)).len(), 1);
}

#[test]
fn reducer_renders_multiple_issues_in_diagnostic_then_condition_order() {
    let mut app = expert_app_with_payload(apimokka_model::RulePayload {
        method: "GET".into(),
        url_path: "/expected".into(),
        url_path_op: Some(apimokka_model::UrlPathOp::Equal),
        headers: vec![apimokka_model::HeaderConditionPayload {
            name: "x-test".into(),
            op: apimokka_model::HeaderOp::Equal,
            value: "expected".into(),
        }],
        body: vec![apimokka_model::BodyConditionPayload {
            path: "name".into(),
            op: apimokka_model::BodyOp::Regex,
            value: "^a".into(),
        }],
        ..apimokka_model::RulePayload::default()
    });
    app.update(Message::TestRuleSetMethod("also bad".into()));
    app.update(Message::TestRuleSetPath("/failed".into()));
    app.update(Message::TestRuleSetHeaders(
        "missing colon\nalso missing".into(),
    ));
    app.update(Message::TestRuleSetBody("not-json".into()));
    app.update(Message::TestRuleRun);

    let result = app.test_rule.result.as_ref().unwrap();
    assert_eq!(result.outcome, TestRuleOutcome::Error);
    let lines = crate::screens::test_rule::result_lines(&app, result);
    assert_eq!(lines.len(), 6, "a malformed body leaves no body condition");
    for (line, expected) in lines.iter().zip([
        "Request method",
        "Header line 1",
        "Header line 2",
        "Request body",
        "Path",
        "Headers",
    ]) {
        assert!(
            line.starts_with(expected),
            "{line:?} must start with {expected:?}"
        );
    }
    assert!(lines[4].contains("failed"));
    let _ = crate::screens::test_rule::view(&app);
}
