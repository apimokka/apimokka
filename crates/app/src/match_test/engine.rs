use apimock_routing::rule_set::rule::when::request::body::body_operator::BodyOperator;
use apimock_routing::rule_set::rule::when::request::headers::header_operator::HeaderOperator;
use apimock_routing::rule_set::rule::when::request::http_method::HttpMethod;
use apimock_routing::rule_set::rule::when::request::rule_op::RuleOp;
use apimokka_model::{BodyOp, HeaderOp, UrlPathOp};

use super::EvaluationError;

pub(super) fn method_operator(configured: &str) -> Result<Option<HttpMethod>, EvaluationError> {
    if configured.is_empty() {
        return Ok(None);
    }
    http::Method::from_bytes(configured.as_bytes())
        .map_err(|_| EvaluationError::InvalidConfiguredMethod(configured.to_owned()))?;
    let method = if configured.eq_ignore_ascii_case("GET") {
        Some(HttpMethod::Get)
    } else if configured.eq_ignore_ascii_case("POST") {
        Some(HttpMethod::Post)
    } else if configured.eq_ignore_ascii_case("PUT") {
        Some(HttpMethod::Put)
    } else if configured.eq_ignore_ascii_case("DELETE") {
        Some(HttpMethod::Delete)
    } else if configured.eq_ignore_ascii_case("PATCH") {
        // Matchable from apimock-routing 6.3.0 (`HttpMethod::Patch`, RFC 082).
        Some(HttpMethod::Patch)
    } else {
        None
    };
    Ok(method)
}

/// Every URL operator the Rule editor offers, onto the engine's own `RuleOp`.
/// Total: `EndsWith` is `RuleOp::EndsWith` (present in the engine since 5.11.0;
/// task 069 / D-65). Never a reimplementation of the semantics.
pub(super) fn url_operator(value: UrlPathOp) -> RuleOp {
    match value {
        UrlPathOp::Equal => RuleOp::Equal,
        UrlPathOp::StartsWith => RuleOp::StartsWith,
        UrlPathOp::Contains => RuleOp::Contains,
        UrlPathOp::EndsWith => RuleOp::EndsWith,
        UrlPathOp::WildCard => RuleOp::WildCard,
        UrlPathOp::NotEqual => RuleOp::NotEqual,
    }
}

/// Every header operator, onto the engine's own `HeaderOperator`. Total: the
/// presence operators are the engine's `Exists` / `Absent`, decided by the
/// engine's own `Headers::is_match`, not by a lookup of ours.
pub(super) fn header_operator(value: HeaderOp) -> HeaderOperator {
    match value {
        HeaderOp::Equal => HeaderOperator::Equal,
        HeaderOp::Contains => HeaderOperator::Contains,
        HeaderOp::StartsWith => HeaderOperator::StartsWith,
        HeaderOp::EndsWith => HeaderOperator::EndsWith,
        HeaderOp::Regex => HeaderOperator::Regex,
        HeaderOp::Exists => HeaderOperator::Exists,
        HeaderOp::Absent => HeaderOperator::Absent,
        HeaderOp::NotEqual => HeaderOperator::NotEqual,
        HeaderOp::WildCard => HeaderOperator::WildCard,
    }
}

/// Every body operator, onto the engine's own `BodyOperator`. Total: `Regex`
/// is a real regular expression in the engine (`body_operator.rs`, through
/// `regex::Regex::new`), not literal containment.
pub(super) fn body_operator(value: BodyOp) -> BodyOperator {
    match value {
        BodyOp::Equal => BodyOperator::Equal,
        BodyOp::EqualString => BodyOperator::EqualString,
        BodyOp::Contains => BodyOperator::Contains,
        BodyOp::StartsWith => BodyOperator::StartsWith,
        BodyOp::EndsWith => BodyOperator::EndsWith,
        BodyOp::Regex => BodyOperator::Regex,
        BodyOp::EqualTyped => BodyOperator::EqualTyped,
        BodyOp::ArrayContains => BodyOperator::ArrayContains,
        BodyOp::EqualNumber => BodyOperator::EqualNumber,
        BodyOp::GreaterThan => BodyOperator::GreaterThan,
        BodyOp::LessThan => BodyOperator::LessThan,
        BodyOp::GreaterOrEqual => BodyOperator::GreaterOrEqual,
        BodyOp::LessOrEqual => BodyOperator::LessOrEqual,
        BodyOp::EqualInteger => BodyOperator::EqualInteger,
        BodyOp::ArrayLengthEqual => BodyOperator::ArrayLengthEqual,
        BodyOp::ArrayLengthAtLeast => BodyOperator::ArrayLengthAtLeast,
        BodyOp::Exists => BodyOperator::Exists,
        BodyOp::Absent => BodyOperator::Absent,
    }
}
