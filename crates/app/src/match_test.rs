//! Fail-closed Test Rule conformance adapter (RFC MK-052).

mod engine;
mod input;
mod result;

use apimock_routing::rule_set::rule::when::request::headers::{HeaderConditionStatement, Headers};
use apimock_routing::rule_set::rule::when::request::url_path::UrlPath;
use apimock_routing::util::http::{normalize_url_path, percent_decode_url_path};
use apimokka_model::{BodyOp, RulePayload};
use engine::{body_operator, header_operator, method_operator, url_operator};
use input::{parse_headers, parse_request_method};
use result::aggregate;
pub use result::{
    ConditionIdentity, ConditionOutcome, ConditionResult, DiagnosticScope, EvaluationError,
    RequestDiagnostic, TestRuleOutcome, TestRuleResult, UnsupportedReason,
};

#[cfg(test)]
mod tests;

pub struct TestRequest<'a> {
    pub method: &'a str,
    pub url_path: &'a str,
    pub headers: &'a str,
    pub body: &'a str,
}

/// Evaluate one request against one selected rule without inventing unavailable
/// engine semantics.
pub fn evaluate(rule: Option<&RulePayload>, request: TestRequest<'_>) -> TestRuleResult {
    let Some(rule) = rule else {
        return TestRuleResult {
            outcome: TestRuleOutcome::Error,
            conditions: Vec::new(),
            diagnostics: vec![RequestDiagnostic {
                scope: DiagnosticScope::Selection,
                reason: EvaluationError::NoRuleSelected,
            }],
            compared_path: None,
        };
    };

    let mut conditions = Vec::new();
    let mut diagnostics = Vec::new();

    let request_method = match parse_request_method(request.method) {
        Ok(method) => Some(method),
        Err(reason) => {
            diagnostics.push(RequestDiagnostic {
                scope: DiagnosticScope::RequestMethod,
                reason,
            });
            None
        }
    };
    if let Some(result) = evaluate_method(&rule.method, request_method.as_ref()) {
        conditions.push(result);
    }

    let mut compared_path = None;
    if let Some(op) = rule.url_path_op {
        let prepared = prepare_request_path(request.url_path);
        if prepared != request.url_path {
            compared_path = Some(prepared.clone());
        }
        conditions.push(ConditionResult {
            condition: ConditionIdentity::UrlPath,
            outcome: pass_fail(rule_url_path(rule, op).is_match(&prepared)),
        });
    }

    let parsed_headers = if rule.headers.is_empty() {
        input::ParsedHeaderValues::default()
    } else {
        let parsed = parse_headers(request.headers);
        diagnostics.extend(parsed.diagnostics);
        parsed.values
    };

    for (index, condition) in rule.headers.iter().enumerate() {
        let identity = ConditionIdentity::Header {
            index,
            name: condition.name.clone(),
        };
        let outcome = evaluate_header(condition, &parsed_headers);
        conditions.push(ConditionResult {
            condition: identity,
            outcome,
        });
    }

    let body = if rule.body.is_empty() {
        None
    } else {
        match serde_json::from_str::<serde_json::Value>(request.body) {
            Ok(value) => Some(value),
            Err(_) => {
                diagnostics.push(RequestDiagnostic {
                    scope: DiagnosticScope::RequestBody,
                    reason: EvaluationError::InvalidRequestBody,
                });
                None
            }
        }
    };

    for (index, condition) in rule.body.iter().enumerate() {
        let identity = ConditionIdentity::Body {
            index,
            path: condition.path.clone(),
        };
        if let Some(outcome) = evaluate_body(condition, body.as_ref()) {
            conditions.push(ConditionResult {
                condition: identity,
                outcome,
            });
        }
    }

    let outcome = aggregate(&conditions, &diagnostics);
    TestRuleResult {
        outcome,
        conditions,
        diagnostics,
        compared_path,
    }
}

/// The request path as the server prepares it before any rule sees it: the
/// engine's own percent-decode, then the engine's own normalisation, in that
/// order (apimock-routing 6.4.0). No prefix: neither `RuleSetView` nor
/// `RootSettings` represents a rule-set prefix, so there is none to pass
/// (gap recorded with task 079).
fn prepare_request_path(typed: &str) -> String {
    normalize_url_path(&percent_decode_url_path(typed), None)
}

/// The rule's path condition as the engine holds it after load: `value` as
/// configured, `value_with_prefix` normalised (no prefix, as above). The
/// per-operator choice between the two — `Contains` reads the raw value, every
/// other operator the normalised one — is the engine's own `UrlPath::is_match`,
/// not repeated here.
fn rule_url_path(rule: &RulePayload, op: apimokka_model::UrlPathOp) -> UrlPath {
    UrlPath {
        value: rule.url_path.clone(),
        value_with_prefix: normalize_url_path(&rule.url_path, None),
        op: Some(url_operator(op)),
    }
}

pub fn unsupported_conditions(rule: Option<&RulePayload>) -> Vec<ConditionResult> {
    let Some(rule) = rule else {
        return Vec::new();
    };
    let mut results = Vec::new();
    if !rule.method.is_empty()
        && method_operator(&rule.method).is_ok_and(|operator| operator.is_none())
    {
        results.push(ConditionResult {
            condition: ConditionIdentity::Method,
            outcome: ConditionOutcome::Unsupported {
                reason: UnsupportedReason::ConfiguredMethod(rule.method.clone()),
            },
        });
    }
    results
}

fn evaluate_method(configured: &str, request: Option<&http::Method>) -> Option<ConditionResult> {
    let outcome = match method_operator(configured) {
        Err(reason) => Some(ConditionOutcome::Error { reason }),
        Ok(None) if configured.is_empty() => Some(ConditionOutcome::Passed),
        Ok(None) => Some(ConditionOutcome::Unsupported {
            reason: UnsupportedReason::ConfiguredMethod(configured.to_owned()),
        }),
        Ok(Some(operator)) => request.map(|request| pass_fail(operator.is_match(request))),
    };
    outcome.map(|outcome| ConditionResult {
        condition: ConditionIdentity::Method,
        outcome,
    })
}

fn evaluate_header(
    condition: &apimokka_model::HeaderConditionPayload,
    headers: &input::ParsedHeaderValues,
) -> ConditionOutcome {
    let name = match http::HeaderName::from_bytes(condition.name.as_bytes()) {
        Ok(name) => name,
        Err(_) => {
            return ConditionOutcome::Error {
                reason: EvaluationError::InvalidConfiguredHeaderName(condition.name.clone()),
            };
        }
    };
    // The engine's own `Headers::is_match`, for every operator: value
    // operators, and the presence operators `Exists` / `Absent`, which the
    // engine decides by key presence. The request's headers were validated as
    // visible ASCII when parsed, so every value converts.
    let mut request_headers = http::HeaderMap::new();
    for (name, value) in headers {
        if let Ok(value) = http::HeaderValue::from_str(value) {
            request_headers.insert(name.clone(), value);
        }
    }
    let conditions = Headers(
        std::iter::once((
            name.as_str().to_owned(),
            HeaderConditionStatement {
                op: Some(header_operator(condition.op)),
                value: condition.value.clone(),
            },
        ))
        .collect(),
    );
    pass_fail(conditions.is_match(&request_headers, 0, 0))
}

fn evaluate_body(
    condition: &apimokka_model::BodyConditionPayload,
    body: Option<&serde_json::Value>,
) -> Option<ConditionOutcome> {
    if let Err(reason) = validate_body_value(condition) {
        return Some(ConditionOutcome::Error { reason });
    }
    let operator = body_operator(condition.op);
    let body = body?;
    let resolved = apimock_routing::util::json::json_value_by_jsonpath(body, &condition.path);
    Some(match (condition.op, resolved) {
        (BodyOp::Absent, None) => ConditionOutcome::Passed,
        (BodyOp::Exists, None) => ConditionOutcome::Failed,
        (_, None) => ConditionOutcome::Failed,
        (_, Some(value)) => pass_fail(operator.is_match(value, &condition.value)),
    })
}

fn validate_body_value(
    condition: &apimokka_model::BodyConditionPayload,
) -> Result<(), EvaluationError> {
    match condition.op {
        BodyOp::EqualTyped | BodyOp::ArrayContains => {
            serde_json::from_str::<serde_json::Value>(&condition.value)
                .map(|_| ())
                .map_err(|_| EvaluationError::InvalidConfiguredJson)
        }
        BodyOp::EqualNumber
        | BodyOp::GreaterThan
        | BodyOp::LessThan
        | BodyOp::GreaterOrEqual
        | BodyOp::LessOrEqual => condition
            .value
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|_| ())
            .ok_or(EvaluationError::InvalidConfiguredNumber),
        BodyOp::EqualInteger => condition
            .value
            .parse::<i64>()
            .map(|_| ())
            .map_err(|_| EvaluationError::InvalidConfiguredInteger),
        BodyOp::ArrayLengthEqual | BodyOp::ArrayLengthAtLeast => condition
            .value
            .parse::<usize>()
            .map(|_| ())
            .map_err(|_| EvaluationError::InvalidConfiguredLength),
        _ => Ok(()),
    }
}

fn pass_fail(matched: bool) -> ConditionOutcome {
    if matched {
        ConditionOutcome::Passed
    } else {
        ConditionOutcome::Failed
    }
}
