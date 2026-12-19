use apimokka_model::{
    BodyConditionPayload, BodyOp, HeaderConditionPayload, HeaderOp, RulePayload, UrlPathOp,
};

use super::super::{
    ConditionOutcome, DiagnosticScope, EvaluationError, TestRequest, TestRuleOutcome, evaluate,
};
use super::evaluate_rule;

#[test]
fn selection_error_has_no_condition_results() {
    let result = evaluate(
        None,
        TestRequest {
            method: "GET",
            url_path: "/",
            headers: "bad",
            body: "bad",
        },
    );
    assert_eq!(result.outcome, TestRuleOutcome::Error);
    assert!(result.conditions.is_empty());
    assert_eq!(result.diagnostics.len(), 1);
    assert_eq!(result.diagnostics[0].scope, DiagnosticScope::Selection);
    assert_eq!(
        result.diagnostics[0].reason,
        EvaluationError::NoRuleSelected
    );
}

#[test]
fn precedence_is_error_then_unsupported_then_failed_then_passed() {
    let mut rule = RulePayload {
        method: "HEAD".into(),
        url_path: "/expected".into(),
        url_path_op: Some(UrlPathOp::Equal),
        ..RulePayload::default()
    };
    let unsupported = evaluate_rule(&rule, "GET", "/wrong", "", "");
    assert_eq!(unsupported.outcome, TestRuleOutcome::Unsupported);

    let error = evaluate_rule(&rule, "bad method", "/wrong", "", "");
    assert_eq!(error.outcome, TestRuleOutcome::Error);

    rule.method = "GET".into();
    let failed = evaluate_rule(&rule, "GET", "/wrong", "", "");
    assert_eq!(failed.outcome, TestRuleOutcome::NoMatch);

    let passed = evaluate_rule(&rule, "GET", "/expected", "", "");
    assert_eq!(passed.outcome, TestRuleOutcome::Matched);
}

#[test]
fn a_malformed_body_is_an_error_and_a_regex_condition_on_it_is_not_evaluated() {
    let rule = RulePayload {
        body: vec![BodyConditionPayload {
            path: "name".into(),
            op: BodyOp::Regex,
            value: "^a".into(),
        }],
        ..RulePayload::default()
    };
    let result = evaluate_rule(&rule, "GET", "/", "", "not-json");
    assert_eq!(result.outcome, TestRuleOutcome::Error);
    assert_eq!(
        result.conditions.len(),
        1,
        "only the method: the body never parsed, so the condition has nothing to run on"
    );
}

#[test]
fn unused_header_and_body_input_is_ignored() {
    let rule = RulePayload::default();
    let result = evaluate_rule(&rule, "GET", "/", "missing colon", "not-json");
    assert_eq!(result.outcome, TestRuleOutcome::Matched);
    assert!(result.diagnostics.is_empty());
    assert_eq!(result.conditions.len(), 1);
}

#[test]
fn a_failed_sibling_cannot_hide_an_unsupported_method() {
    // The only Unable-to-verify cause left is a configured method the engine
    // does not match (task 069 removed the five operator causes).
    let rule = RulePayload {
        method: "HEAD".into(),
        url_path: "/expected".into(),
        url_path_op: Some(UrlPathOp::Equal),
        ..RulePayload::default()
    };
    assert_eq!(
        evaluate_rule(&rule, "GET", "/failed", "", "").outcome,
        TestRuleOutcome::Unsupported
    );
}

#[test]
fn the_five_former_operator_refusals_are_ordinary_conditions_now() {
    // They used to outrank a failed sibling as Unable to verify. They are
    // evaluated like every other condition: a failed sibling fails the rule.
    let url = RulePayload {
        url_path: "end".into(),
        url_path_op: Some(UrlPathOp::EndsWith),
        ..RulePayload::default()
    };
    assert_eq!(
        evaluate_rule(&url, "GET", "not-the", "", "").outcome,
        TestRuleOutcome::NoMatch
    );
    for operator in [
        HeaderOp::EndsWith,
        HeaderOp::Regex,
        HeaderOp::Exists,
        HeaderOp::Absent,
    ] {
        let rule = RulePayload {
            url_path: "/expected".into(),
            url_path_op: Some(UrlPathOp::Equal),
            headers: vec![HeaderConditionPayload {
                name: "x-test".into(),
                op: operator,
                value: "x".into(),
            }],
            ..RulePayload::default()
        };
        assert_ne!(
            evaluate_rule(&rule, "GET", "/failed", "x-test: x", "").outcome,
            TestRuleOutcome::Unsupported,
            "{operator:?} is no longer Unable to verify"
        );
        assert_eq!(
            evaluate_rule(&rule, "GET", "/failed", "x-test: x", "").outcome,
            TestRuleOutcome::NoMatch,
            "{operator:?}: the failed URL sibling fails the rule"
        );
    }
    let body = RulePayload {
        url_path: "/expected".into(),
        url_path_op: Some(UrlPathOp::Equal),
        body: vec![BodyConditionPayload {
            path: "name".into(),
            op: BodyOp::Regex,
            value: "^a".into(),
        }],
        ..RulePayload::default()
    };
    assert_eq!(
        evaluate_rule(&body, "GET", "/failed", "", r#"{"name":"a"}"#).outcome,
        TestRuleOutcome::NoMatch
    );
    assert_eq!(
        evaluate_rule(&body, "GET", "/expected", "", r#"{"name":"a"}"#).outcome,
        TestRuleOutcome::Matched
    );
}

#[test]
fn global_diagnostics_and_condition_results_have_stable_order() {
    let rule = RulePayload {
        method: "bad method".into(),
        url_path: "/expected".into(),
        url_path_op: Some(UrlPathOp::Equal),
        headers: vec![HeaderConditionPayload {
            name: "x-test".into(),
            op: HeaderOp::Equal,
            value: "expected".into(),
        }],
        body: vec![BodyConditionPayload {
            path: "name".into(),
            op: BodyOp::Regex,
            value: "^a".into(),
        }],
        ..RulePayload::default()
    };
    let result = evaluate_rule(
        &rule,
        "also bad",
        "/failed",
        "missing colon\nalso missing",
        "not-json",
    );
    assert_eq!(result.outcome, TestRuleOutcome::Error);
    assert_eq!(
        result
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.scope.clone())
            .collect::<Vec<_>>(),
        vec![
            DiagnosticScope::RequestMethod,
            DiagnosticScope::RequestHeaderLine(1),
            DiagnosticScope::RequestHeaderLine(2),
            DiagnosticScope::RequestBody,
        ]
    );
    assert!(matches!(
        result.conditions.as_slice(),
        [
            super::super::ConditionResult {
                condition: super::super::ConditionIdentity::Method,
                ..
            },
            super::super::ConditionResult {
                condition: super::super::ConditionIdentity::UrlPath,
                ..
            },
            super::super::ConditionResult {
                condition: super::super::ConditionIdentity::Header { .. },
                ..
            }
        ]
    ));
    assert!(matches!(
        result.conditions[0].outcome,
        ConditionOutcome::Error {
            reason: EvaluationError::InvalidConfiguredMethod(_)
        }
    ));
    // A malformed body leaves no body condition to evaluate.
    assert_eq!(result.conditions.len(), 3);
}
