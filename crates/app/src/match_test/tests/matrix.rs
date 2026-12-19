use apimock_routing::rule_set::rule::when::request::rule_op::RuleOp as EngineRuleOp;
use apimokka_model::{HeaderConditionPayload, HeaderOp, RulePayload, UrlPathOp};

use super::super::{ConditionOutcome, TestRuleOutcome};
use super::evaluate_rule;

#[test]
fn configured_method_request_method_matrix() {
    for configured in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
        let rule = RulePayload {
            method: configured.into(),
            ..RulePayload::default()
        };
        assert_eq!(
            evaluate_rule(&rule, configured, "/", "", "").outcome,
            TestRuleOutcome::Matched
        );
        // Every other method of the set, and an unrelated extension method,
        // is a verified non-match.
        for request in ["GET", "POST", "PUT", "PATCH", "DELETE", "PURGE"] {
            if request == configured {
                continue;
            }
            assert_eq!(
                evaluate_rule(&rule, request, "/", "", "").outcome,
                TestRuleOutcome::NoMatch,
                "configured {configured} vs request {request}"
            );
        }
    }

    let any = RulePayload::default();
    for request in ["GET", "PATCH", "HEAD", "PURGE"] {
        assert_eq!(
            evaluate_rule(&any, request, "/", "", "").outcome,
            TestRuleOutcome::Matched
        );
    }

    let get = RulePayload {
        method: "GET".into(),
        ..RulePayload::default()
    };
    assert_eq!(
        evaluate_rule(&get, "get", "/", "", "").outcome,
        TestRuleOutcome::Matched
    );

    // Methods the engine does not match (HEAD, and anything outside its set):
    // PATCH left this list at apimock-routing 6.3.0 (task 068).
    for configured in ["HEAD", "PURGE"] {
        let rule = RulePayload {
            method: configured.into(),
            ..RulePayload::default()
        };
        assert_eq!(
            evaluate_rule(&rule, "GET", "/", "", "").outcome,
            TestRuleOutcome::Unsupported
        );
    }

    let malformed = RulePayload {
        method: "bad method".into(),
        ..RulePayload::default()
    };
    assert_eq!(
        evaluate_rule(&malformed, "GET", "/", "", "").outcome,
        TestRuleOutcome::Error
    );
    let both_malformed = evaluate_rule(&malformed, "also bad", "/", "", "");
    assert_eq!(both_malformed.outcome, TestRuleOutcome::Error);
    assert_eq!(both_malformed.diagnostics.len(), 1);
    assert_eq!(both_malformed.conditions.len(), 1);
    assert!(matches!(
        both_malformed.conditions[0].outcome,
        ConditionOutcome::Error { .. }
    ));
}

#[test]
fn every_url_operator_has_a_positive_and_a_negative_case() {
    let cases = [
        (UrlPathOp::Equal, "/a", "/a", "/b", EngineRuleOp::Equal),
        (
            UrlPathOp::StartsWith,
            "/a",
            "/abc",
            "/b",
            EngineRuleOp::StartsWith,
        ),
        (
            UrlPathOp::Contains,
            "mid",
            "/mid/path",
            "/other",
            EngineRuleOp::Contains,
        ),
        (
            UrlPathOp::EndsWith,
            "/end",
            "/the/end",
            "/end/more",
            EngineRuleOp::EndsWith,
        ),
        (
            UrlPathOp::WildCard,
            "/a/*/?",
            "/a//x",
            "/a/x/xy",
            EngineRuleOp::WildCard,
        ),
        (
            UrlPathOp::NotEqual,
            "/a",
            "/b",
            "/a",
            EngineRuleOp::NotEqual,
        ),
    ];
    // Every operator the editor offers is in the table (task 069).
    assert_eq!(UrlPathOp::all().len(), cases.len());
    for (operator, configured, passing, failing, oracle) in cases {
        assert!(oracle.is_match(passing, configured));
        assert!(!oracle.is_match(failing, configured));
        let rule = RulePayload {
            url_path: configured.into(),
            url_path_op: Some(operator),
            ..RulePayload::default()
        };
        assert_eq!(
            evaluate_rule(&rule, "GET", passing, "", "").outcome,
            TestRuleOutcome::Matched,
            "{operator:?} positive"
        );
        assert_eq!(
            evaluate_rule(&rule, "GET", failing, "", "").outcome,
            TestRuleOutcome::NoMatch,
            "{operator:?} negative"
        );
    }
}

#[test]
fn wildcard_uses_engine_zero_many_one_and_unicode_semantics() {
    for (pattern, actual, expected) in [
        ("a*b", "ab", TestRuleOutcome::Matched),
        ("a**b", "axyzb", TestRuleOutcome::Matched),
        ("?", "界", TestRuleOutcome::Matched),
        ("?", "界a", TestRuleOutcome::NoMatch),
    ] {
        let rule = RulePayload {
            url_path: pattern.into(),
            url_path_op: Some(UrlPathOp::WildCard),
            ..RulePayload::default()
        };
        assert_eq!(
            evaluate_rule(&rule, "GET", actual, "", "").outcome,
            expected
        );
    }
}

#[test]
fn every_header_operator_has_a_positive_and_a_negative_case() {
    let supported = [
        (
            HeaderOp::Equal,
            "token",
            "token",
            "other",
            EngineRuleOp::Equal,
        ),
        (
            HeaderOp::Contains,
            "mid",
            "a-mid-z",
            "other",
            EngineRuleOp::Contains,
        ),
        (
            HeaderOp::StartsWith,
            "pre",
            "prefix",
            "other",
            EngineRuleOp::StartsWith,
        ),
        (
            HeaderOp::EndsWith,
            "fix",
            "pre-fix",
            "fix-pre",
            EngineRuleOp::EndsWith,
        ),
        (HeaderOp::Regex, "^a.c$", "abc", "xabc", EngineRuleOp::Regex),
        (
            HeaderOp::NotEqual,
            "token",
            "other",
            "token",
            EngineRuleOp::NotEqual,
        ),
        (
            HeaderOp::WildCard,
            "a*?",
            "abc",
            "a",
            EngineRuleOp::WildCard,
        ),
    ];
    // Seven value operators here plus the two presence operators below.
    assert_eq!(HeaderOp::all().len(), supported.len() + 2);
    for (operator, configured, passing, failing, oracle) in supported {
        assert!(oracle.is_match(passing, configured));
        assert!(!oracle.is_match(failing, configured));
        let rule = header_rule(operator, configured);
        assert_eq!(
            evaluate_rule(&rule, "GET", "/", &format!("X-Test: {passing}"), "").outcome,
            TestRuleOutcome::Matched
        );
        assert_eq!(
            evaluate_rule(&rule, "GET", "/", &format!("x-test: {failing}"), "").outcome,
            TestRuleOutcome::NoMatch
        );
        assert_eq!(
            evaluate_rule(&rule, "GET", "/", "", "").outcome,
            TestRuleOutcome::NoMatch,
            "missing header must fail even for NotEqual"
        );
    }
    let case_sensitive = header_rule(HeaderOp::Equal, "Token");
    assert!(!EngineRuleOp::Equal.is_match("token", "Token"));
    assert_eq!(
        evaluate_rule(&case_sensitive, "GET", "/", "x-test: token", "").outcome,
        TestRuleOutcome::NoMatch,
        "header values remain case-sensitive"
    );
    // The two presence operators carry no value: the engine decides them by
    // whether the key is there at all. The value text must not matter.
    for (operator, with_header, without_header) in [
        (
            HeaderOp::Exists,
            TestRuleOutcome::Matched,
            TestRuleOutcome::NoMatch,
        ),
        (
            HeaderOp::Absent,
            TestRuleOutcome::NoMatch,
            TestRuleOutcome::Matched,
        ),
    ] {
        for value in ["", "ignored"] {
            let rule = header_rule(operator, value);
            assert_eq!(
                evaluate_rule(&rule, "GET", "/", "X-Test: anything", "").outcome,
                with_header,
                "{operator:?} with the header, value {value:?}"
            );
            assert_eq!(
                evaluate_rule(&rule, "GET", "/", "x-other: anything", "").outcome,
                without_header,
                "{operator:?} without the header, value {value:?}"
            );
        }
        // An empty header value is still a present header.
        let rule = header_rule(operator, "");
        assert_eq!(
            evaluate_rule(&rule, "GET", "/", "x-test:", "").outcome,
            with_header,
            "{operator:?} with an empty value"
        );
    }
}

fn header_rule(operator: HeaderOp, value: &str) -> RulePayload {
    RulePayload {
        headers: vec![HeaderConditionPayload {
            name: "x-test".into(),
            op: operator,
            value: value.into(),
        }],
        ..RulePayload::default()
    }
}

#[test]
fn a_configured_patch_matches_a_patch_request_and_not_a_get_task_068() {
    // The engine's own `HttpMethod::Patch` (apimock-routing 6.3.0), not a
    // reimplementation: positive, negative, and no leftover Unsupported.
    let rule = RulePayload {
        method: "PATCH".into(),
        ..RulePayload::default()
    };
    let hit = evaluate_rule(&rule, "PATCH", "/", "", "");
    assert_eq!(hit.outcome, TestRuleOutcome::Matched);
    assert!(
        hit.conditions
            .iter()
            .all(|c| !matches!(c.outcome, ConditionOutcome::Unsupported { .. })),
        "{:?}",
        hit.conditions
    );
    let miss = evaluate_rule(&rule, "GET", "/", "", "");
    assert_eq!(miss.outcome, TestRuleOutcome::NoMatch);
}

#[test]
fn header_regex_is_a_regular_expression_not_containment() {
    // The engine's own `HeaderOperator::Regex` (task 069). A literal-containment
    // implementation passes the second case and fails the first; a real regex
    // is the reverse.
    let rule = header_rule(HeaderOp::Regex, "^a.c$");
    assert_eq!(
        evaluate_rule(&rule, "GET", "/", "x-test: abc", "").outcome,
        TestRuleOutcome::Matched,
        "a real regex: `.` is any character and the anchors hold"
    );
    assert_eq!(
        evaluate_rule(&rule, "GET", "/", "x-test: ^a.c$", "").outcome,
        TestRuleOutcome::NoMatch,
        "the pattern's own text is not a match for the pattern: that is containment"
    );
    // An invalid pattern is the engine's no-match: never a panic, never a pass.
    let invalid = header_rule(HeaderOp::Regex, "(");
    assert_eq!(
        evaluate_rule(&invalid, "GET", "/", "x-test: (", "").outcome,
        TestRuleOutcome::NoMatch
    );
}
