//! D-67: Test Rule prepares the request path, and the rule's own, the way the
//! server does (apimock-routing 6.4.0) — decode then normalise the request,
//! normalise the configured value, and let the engine's own `UrlPath` choose
//! between the raw and the normalised value per operator.

use apimokka_model::{RulePayload, UrlPathOp};

use super::super::TestRuleOutcome;
use super::evaluate_rule;

fn rule(path: &str, op: UrlPathOp) -> RulePayload {
    RulePayload {
        url_path: path.into(),
        url_path_op: Some(op),
        ..RulePayload::default()
    }
}

fn outcome(path: &str, op: UrlPathOp, typed: &str) -> TestRuleOutcome {
    evaluate_rule(&rule(path, op), "GET", typed, "", "").outcome
}

#[test]
fn an_encoded_request_matches_the_decoded_rule_as_on_the_server() {
    // The register row's table: `url_path equal "/my file"` against a typed
    // `/my%20file` was a false negative.
    let result = evaluate_rule(
        &rule("/my file", UrlPathOp::Equal),
        "GET",
        "/my%20file",
        "",
        "",
    );
    assert_eq!(result.outcome, TestRuleOutcome::Matched);
    assert_eq!(result.compared_path.as_deref(), Some("/my file"));
}

#[test]
fn a_rule_written_without_its_slash_or_with_a_trailing_one_behaves_as_loaded() {
    for configured in ["health", "/health", "/health/", "health/"] {
        assert_eq!(
            outcome(configured, UrlPathOp::Equal, "/health"),
            TestRuleOutcome::Matched,
            "configured {configured:?}"
        );
    }
    // The request is prepared too.
    for typed in ["health", "/health/", "health/"] {
        assert_eq!(
            outcome("/health", UrlPathOp::Equal, typed),
            TestRuleOutcome::Matched,
            "typed {typed:?}"
        );
    }
}

#[test]
fn contains_reads_the_configured_value_raw_and_every_other_operator_normalised() {
    // Normalising the configured `path/` would give `/path`, which is NOT in
    // `/xpath/b`; the raw value is. The server matches.
    assert_eq!(
        outcome("path/", UrlPathOp::Contains, "/xpath/b"),
        TestRuleOutcome::Matched
    );
    // And the other way: raw `mid/` is not in `/mid` (the request lost its
    // trailing slash), while normalised `/mid` would be. The server does not
    // match.
    assert_eq!(
        outcome("mid/", UrlPathOp::Contains, "/mid"),
        TestRuleOutcome::NoMatch
    );
    // StartsWith uses the normalised value: `api/` is `/api`.
    assert_eq!(
        outcome("api/", UrlPathOp::StartsWith, "/api/users"),
        TestRuleOutcome::Matched
    );
    // ... so `end` ends-with is `/end`, which `/the-end` does not end with.
    assert_eq!(
        outcome("end", UrlPathOp::EndsWith, "/the-end"),
        TestRuleOutcome::NoMatch
    );
}

#[test]
fn dot_dot_segments_are_dropped_by_the_engines_own_normalisation() {
    let result = evaluate_rule(&rule("/a/b", UrlPathOp::Equal), "GET", "/a/../b", "", "");
    assert_eq!(result.outcome, TestRuleOutcome::Matched);
    assert_eq!(result.compared_path.as_deref(), Some("/a/b"));
}

#[test]
fn decoding_comes_before_normalising() {
    // `%2e%2e` only becomes a `..` segment once decoded; the engine's order
    // then drops it. In the reverse order it would survive and not match.
    let result = evaluate_rule(
        &rule("/a/b", UrlPathOp::Equal),
        "GET",
        "/a/%2e%2e/b",
        "",
        "",
    );
    assert_eq!(result.outcome, TestRuleOutcome::Matched);
    assert_eq!(result.compared_path.as_deref(), Some("/a/b"));
}

#[test]
fn the_compared_path_is_only_set_when_preparing_changed_what_was_typed() {
    let same = evaluate_rule(&rule("/a", UrlPathOp::Equal), "GET", "/a", "", "");
    assert_eq!(same.compared_path, None);
    let changed = evaluate_rule(&rule("/a", UrlPathOp::Equal), "GET", "a/", "", "");
    assert_eq!(changed.compared_path.as_deref(), Some("/a"));
    // No path condition: nothing was compared, so nothing is reported.
    let none = evaluate_rule(&RulePayload::default(), "GET", "/my%20file", "", "");
    assert_eq!(none.compared_path, None);
}

#[test]
fn the_result_names_what_was_compared_in_both_locales_only_when_it_differs() {
    use crate::app::App;
    use apimokka_i18n::Locale;

    for (locale, label) in [
        (Locale::En, "Compared as: /my file"),
        (Locale::Ja, "比較に使ったパス: /my file"),
    ] {
        let mut app = App::new().0;
        app.update(crate::message::Message::ChangeLocale(locale));
        // A method condition too, so the line can be seen to follow the path
        // condition and nothing else.
        let with_method = RulePayload {
            method: "GET".into(),
            ..rule("/my file", UrlPathOp::Equal)
        };
        let encoded = evaluate_rule(&with_method, "GET", "/my%20file", "", "");
        let lines = crate::screens::test_rule::result_lines(&app, &encoded);
        assert_eq!(lines.iter().filter(|l| *l == label).count(), 1, "{lines:?}");
        // Right after the path line, not after any other condition.
        let at = lines.iter().position(|l| l == label).unwrap();
        assert!(lines[at - 1].starts_with(app.t(apimokka_i18n::Key::TestRulePath)));

        let plain = evaluate_rule(&rule("/a", UrlPathOp::Equal), "GET", "/a", "", "");
        let lines = crate::screens::test_rule::result_lines(&app, &plain);
        assert!(lines.iter().all(|l| !l.contains(&label[..6])), "{lines:?}");
    }
}

#[test]
fn a_configured_value_is_never_decoded_only_the_request_is() {
    // Added at review (task 079). The seven tests above pin decode-then-
    // normalise for the request and normalise for the configured value, but
    // none of them fails if the configured value is decoded as well -- an
    // over-reach that reads like symmetry and is not what the server does.
    // A rule written in encoded form stays encoded there, so it cannot match
    // a request that has just been decoded.
    assert_eq!(
        outcome("/my%20file", UrlPathOp::Equal, "/my%20file"),
        TestRuleOutcome::NoMatch
    );
    // And the pair it is easily confused with: the same rule written plainly
    // does match the encoded request, which is the register row's own case.
    assert_eq!(
        outcome("/my file", UrlPathOp::Equal, "/my%20file"),
        TestRuleOutcome::Matched
    );
}
