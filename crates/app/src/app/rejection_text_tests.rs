//! Task 056 (MK-065 §3–§5): the banner says *why*, and no user-visible string
//! carries a Rust identifier.
//!
//! The walk below is the §2 walk made executable: every `FieldErrorKind` and
//! `PathError` variant is classified as a field edit a user can make, one the
//! mapping contract admits but no screen offers, or one no field edit raises,
//! and each classification is checked against what the selector does.
//!
//! Boundary decision: single-responsibility — one subject, the sentence that
//! says why a field was refused, across its three readings (the rejection
//! banner, the save banner, the drawer row).

use super::rejection_text::{ReasonSubject, reason_key};
use super::*;
use crate::app::workspace_session::{PerRuleNumber, RespondField, StoredValue, Unapplied};
use apimokka_i18n::{Key, Locale};
use apimokka_model::workspace_port::{
    FieldErrorKind, PathError, map_body_condition, map_header_condition, map_response,
    map_root_setting, map_rule_match,
};
use apimokka_model::{BodyOp, FieldError, HeaderOp, ResponseMode, UrlPathOp, WorkspaceEditValue};
use std::collections::BTreeSet;

fn app(locale: Locale) -> App {
    let mut a = App::new().0;
    a.update(Message::ChangeLocale(locale));
    a.update(Message::ChooseAudienceMode(
        apimokka_model::AudienceMode::Expert,
    ));
    a.update(Message::OpenWorkspace("test".into()));
    a
}

// ── The cases: each a refusal produced by the real mapping ────────────────

pub(crate) struct Case {
    pub(crate) what: &'static str,
    pub(crate) operation: TransientOperation,
    pub(crate) field: UnappliedField,
    pub(crate) error: FieldError,
}

fn refused<T>(result: Result<T, FieldError>) -> FieldError {
    match result {
        Err(error) => error,
        Ok(_) => panic!("the input was meant to be refused"),
    }
}

fn root(key: WorkspaceRootKey, value: WorkspaceEditValue) -> FieldError {
    refused(map_root_setting(key, value))
}

/// Every refusal a field edit can produce, plus the ones the mapping contract
/// admits and no screen offers today (marked in `what`).
pub(crate) fn cases() -> Vec<Case> {
    use WorkspaceRootKey as K;
    let rule_id = NodeId::new();
    let mut out = Vec::new();
    let mut root_case = |what, key: K, error: FieldError| {
        out.push(Case {
            what,
            operation: TransientOperation::Root(key),
            field: UnappliedField::Root(key),
            error,
        });
    };
    root_case(
        "host is not an address",
        K::ListenerIpAddress,
        root(
            K::ListenerIpAddress,
            WorkspaceEditValue::String("nope".into()),
        ),
    );
    root_case(
        "port outside 1-65535",
        K::ListenerPort,
        root(K::ListenerPort, WorkspaceEditValue::Integer(70000)),
    );
    // The text is no number at all: built, not parsed (`SettingsSetPort`).
    root_case(
        "port is not a number",
        K::ListenerPort,
        FieldError::new("root_value", FieldErrorKind::InvalidInteger),
    );
    for key in [K::FileTreeExtraExcludes, K::FileTreeInclude] {
        root_case(
            "empty pattern (no screen offers it)",
            key,
            root(key, WorkspaceEditValue::StringList(vec![String::new()])),
        );
    }
    for key in [
        K::ServiceFallbackRespondDir,
        K::TlsCertFile,
        K::TlsKeyFile,
        K::LogFile,
    ] {
        for bad in ["/abs", "C:/x", "a\\b", "a//b", "a/./b"] {
            root_case(
                "root path (no screen offers it)",
                key,
                root(key, WorkspaceEditValue::String(bad.into())),
            );
        }
    }
    let mut rule_case = |what, operation, field, error| {
        out.push(Case {
            what,
            operation,
            field,
            error,
        })
    };
    let rule_match = TransientOperation::RuleMatch { rule_id };
    let match_field = |field| UnappliedField::RuleMatch { rule_id, field };
    rule_case(
        "operator without a path",
        rule_match,
        match_field(RuleMatchDraftField::UrlPathOp),
        refused(map_rule_match("", Some(UrlPathOp::Equal), "")),
    );
    rule_case(
        "path without an operator",
        rule_match,
        match_field(RuleMatchDraftField::UrlPathOp),
        refused(map_rule_match("/x", None, "")),
    );
    rule_case(
        "method the mapping refuses (HEAD: the engine matches only five)",
        rule_match,
        match_field(RuleMatchDraftField::Method),
        refused(map_rule_match("", None, "HEAD")),
    );
    let respond = TransientOperation::Respond { rule_id };
    let respond_field = |field| UnappliedField::Respond { rule_id, field };
    for (what, bad) in [
        ("file path empty", ""),
        ("file path absolute", "/abs"),
        ("file path with a drive", "C:/x"),
        ("file path with a backslash", "a\\b"),
        ("file path with an empty folder", "a//b"),
        ("file path with a dot segment", "a/./b"),
    ] {
        rule_case(
            what,
            respond,
            respond_field(RespondField::FilePath),
            refused(map_response(ResponseMode::File, "", bad, "", "")),
        );
    }
    rule_case(
        "status out of range",
        respond,
        respond_field(RespondField::Status),
        refused(map_response(ResponseMode::Inline, "", "", "999", "")),
    );
    rule_case(
        "delay not a number",
        respond,
        respond_field(RespondField::Delay),
        refused(map_response(ResponseMode::Inline, "", "", "", "soon")),
    );
    let header = TransientOperation::Header { rule_id, index: 0 };
    let header_field = UnappliedField::Header { rule_id, index: 0 };
    rule_case(
        "header name with a space",
        header,
        header_field,
        refused(map_header_condition("bad name", HeaderOp::Equal, "")),
    );
    rule_case(
        "header Exists with a value",
        header,
        header_field,
        refused(map_header_condition("x-a", HeaderOp::Exists, "v")),
    );
    let body = TransientOperation::Body { rule_id, index: 0 };
    let body_field = UnappliedField::Body { rule_id, index: 0 };
    for (what, path, op, expected) in [
        ("body path in JSONPath", "$.a", BodyOp::Equal, ""),
        ("body expected is not JSON", "a", BodyOp::EqualTyped, "{"),
        (
            "body expected is not a number",
            "a",
            BodyOp::EqualNumber,
            "x",
        ),
        (
            "body expected is not an integer",
            "a",
            BodyOp::EqualInteger,
            "1.5",
        ),
        (
            "array length is negative",
            "a",
            BodyOp::ArrayLengthEqual,
            "-1",
        ),
        ("body Exists with a value", "a", BodyOp::Exists, "v"),
    ] {
        rule_case(
            what,
            body,
            body_field,
            refused(map_body_condition(path, op, expected)),
        );
    }
    for (what, field, name) in [
        ("weight", PerRuleNumber::Weight, "weight"),
        ("priority", PerRuleNumber::Priority, "priority"),
    ] {
        rule_case(
            what,
            TransientOperation::PerRule { rule_id, field },
            UnappliedField::PerRule { rule_id, field },
            FieldError::new(name, FieldErrorKind::InvalidInteger),
        );
    }
    out
}

pub(crate) fn unapplied(case: &Case) -> Unapplied {
    Unapplied {
        field: case.field,
        stored: StoredValue::Text("7000".into()),
        reason: Some(case.error.clone()),
    }
}

// ── The tokens a user must never read ─────────────────────────────────────

/// The variant names of an enum, read from the model's own source so a new
/// variant joins the property without anyone typing it here.
fn variants_of(source: &str, header: &str) -> Vec<String> {
    // A Windows checkout may hold CRLF; read the source as LF so the split below
    // does not depend on the repository's line-ending configuration.
    let source = source.replace("\r\n", "\n");
    let body = source
        .split(header)
        .nth(1)
        .unwrap_or_else(|| panic!("{header} is in the model source"))
        .split("\n}")
        .next()
        .expect("split yields at least one part");
    body.lines()
        .map(str::trim)
        .filter(|line| line.chars().next().is_some_and(char::is_uppercase))
        .map(|line| {
            line.chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

const PORT_SOURCE: &str = include_str!("../../../model/src/workspace_port.rs");
const MAPPING_SOURCE: &str = include_str!("../../../model/src/workspace_port/mapping.rs");

/// Whole words only: `Empty` is a variant, and "an empty pattern" is prose.
fn identifier_runs(text: &str) -> Vec<&str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|run| !run.is_empty())
        .collect()
}

fn forbidden() -> (BTreeSet<String>, BTreeSet<String>) {
    let mut variants: BTreeSet<String> = BTreeSet::new();
    variants.extend(variants_of(PORT_SOURCE, "pub enum FieldErrorKind {"));
    variants.extend(variants_of(PORT_SOURCE, "pub enum PathError {"));
    // Field identifiers: every snake_case literal the mapping names a field
    // by, and every field name a case actually carries.
    let mut fields: BTreeSet<String> = MAPPING_SOURCE
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|lit| lit.contains('_') && lit.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .map(str::to_owned)
        .collect();
    fields.extend(cases().iter().map(|case| case.error.field.to_owned()));
    (variants, fields)
}

/// The tokens a string contains, empty when it is clean.
fn leaks(text: &str, variants: &BTreeSet<String>, fields: &BTreeSet<String>) -> Vec<String> {
    let mut found: Vec<String> = identifier_runs(text)
        .into_iter()
        // A single-word field (`method`, `weight`) is also an English word, so
        // it is caught only in the shape `Display` gives it, below.
        .filter(|run| variants.contains(*run) || (run.contains('_') && fields.contains(*run)))
        .map(str::to_owned)
        .collect();
    // `weight: …` and `method: …` are single words, so they are caught in the
    // shape `Display` gives them, which no sentence has.
    for field in fields {
        if text.contains(&format!("{field}: ")) {
            found.push(format!("{field}: "));
        }
    }
    found
}

#[test]
fn the_token_list_is_derived_and_the_checker_bites() {
    let (variants, fields) = forbidden();
    for must in [
        "ValueOutOfRange",
        "InvalidPath",
        "Absolute",
        "WrongJsonType",
        "SaveTargetNotDirty",
    ] {
        assert!(variants.contains(must), "{must} is derived: {variants:?}");
    }
    for must in [
        "root_value",
        "header_name",
        "response_file",
        "body_expected",
        "weight",
    ] {
        assert!(fields.contains(must), "{must} is derived: {fields:?}");
    }
    assert!(
        variants.len() >= 30,
        "all variants of both enums: {variants:?}"
    );
    // The checker is not blind: the old banner clause is caught, prose is not.
    assert!(!leaks("Saved — root_value: ValueOutOfRange.", &variants, &fields).is_empty());
    assert!(!leaks("weight: InvalidInteger", &variants, &fields).is_empty());
    assert!(leaks("A pattern in the list is empty.", &variants, &fields).is_empty());
}

// ── §5: the property ──────────────────────────────────────────────────────

/// What the live rejection holds after refusing `case`.
fn live_rejection(a: &mut App, case: &Case) -> (String, String, String) {
    a.present_operation_problem(
        case.operation,
        Key::ProblemTitleWorkspaceSetting,
        &case.error,
        case.error.to_string(),
    );
    let p = a.last_problem.as_ref().expect("a problem");
    (
        p.title.clone(),
        p.detail.clone(),
        p.technical_detail.clone().unwrap_or_default(),
    )
}

#[test]
fn no_string_a_user_reads_carries_a_rust_identifier_in_either_locale() {
    let (variants, fields) = forbidden();
    let cases = cases();
    assert!(cases.len() >= 40, "the walk drives {} cases", cases.len());
    for locale in [Locale::En, Locale::Ja] {
        let mut a = app(locale);
        for case in &cases {
            let u = unapplied(case);
            let (title, detail, technical) = live_rejection(&mut a, case);
            let banner = a.unapplied_banner_text(std::slice::from_ref(&u)).unwrap();
            let drawer = a.unapplied_drawer_line(&u);
            let line = a.unapplied_field_line(&u);
            for (surface, text) in [
                ("title", &title),
                ("detail", &detail),
                ("save banner", &banner),
                ("drawer row", &drawer),
                ("field line", &line),
            ] {
                let found = leaks(text, &variants, &fields);
                assert!(
                    found.is_empty(),
                    "{locale:?} / {} / {surface} carries {found:?}: {text}",
                    case.what
                );
            }
            // The single stated exception: raw by contract, and unchanged.
            assert_eq!(technical, case.error.to_string(), "{}", case.what);
        }
    }
}

#[test]
fn the_three_readings_say_the_same_sentence_and_the_field_line_still_names_the_value() {
    for locale in [Locale::En, Locale::Ja] {
        let mut a = app(locale);
        for case in cases() {
            // Acceptance 3: one subject, whichever way it is reached.
            assert_eq!(
                Some(ReasonSubject::of_operation(case.operation)),
                ReasonSubject::of_field(&case.field),
                "{}: the live rejection and the save report share an identity",
                case.what
            );
            let subject = ReasonSubject::of_operation(case.operation);
            let key = reason_key(subject, &case.error.kind);
            assert_ne!(
                key,
                Key::ReasonUnsaid,
                "{}: a user can reach this",
                case.what
            );
            let sentence = a.t(key);
            let u = unapplied(&case);
            let (_, detail, _) = live_rejection(&mut a, &case);
            let banner = a.unapplied_banner_text(std::slice::from_ref(&u)).unwrap();
            let drawer = a.unapplied_drawer_line(&u);
            assert_eq!(
                detail,
                a.t(Key::ProblemDetailRejected)
                    .replace("{reason}", sentence),
                "{locale:?} / {}: the rejection banner",
                case.what
            );
            assert_eq!(
                banner,
                a.t(Key::UnappliedBannerOne)
                    .replace("{field}", &a.unapplied_name(&u.field))
                    .replace("{reason}", sentence),
                "{locale:?} / {}: the save banner",
                case.what
            );
            assert_eq!(
                drawer,
                a.t(Key::UnappliedDrawerLine)
                    .replace("{label}", a.t(Key::UnappliedLabel))
                    .replace("{field}", &a.unapplied_name(&u.field))
                    .replace("{reason}", sentence),
                "{locale:?} / {}: the drawer row",
                case.what
            );
            // Acceptance 4: the standing line names the stored value and is
            // not a consumer of the table.
            let line = a.unapplied_field_line(&u);
            assert_eq!(
                line,
                a.t(Key::UnappliedFieldLine).replace("{value}", "7000")
            );
            assert!(!line.contains(sentence), "{}", case.what);
        }
    }
}

#[test]
fn a_draft_that_maps_and_still_disagrees_keeps_the_stored_value_as_a_sentence() {
    for locale in [Locale::En, Locale::Ja] {
        let a = app(locale);
        let u = Unapplied {
            field: UnappliedField::Root(WorkspaceRootKey::ListenerPort),
            stored: StoredValue::Text("7000".into()),
            reason: None,
        };
        let reason = a.unapplied_reason(&u);
        assert_eq!(
            reason,
            a.t(Key::UnappliedReasonStored).replace("{value}", "7000")
        );
        let banner = a.unapplied_banner_text(&[u]).unwrap();
        assert!(banner.ends_with(&reason), "{locale:?}: {banner}");
        assert!(
            reason.ends_with('.') || reason.ends_with('。'),
            "{locale:?}: a sentence, not a clause: {reason}"
        );
    }
}

// ── §2: the walk ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
enum Reach {
    /// A user makes this edit on a screen today.
    Screen(&'static str),
    /// The mapping contract admits it; no screen offers the field today.
    Contract(&'static str),
    /// No field edit raises it. It stays on the `ReasonUnsaid` arm.
    Never(&'static str),
}

fn every_subject() -> Vec<ReasonSubject> {
    let mut all: Vec<ReasonSubject> = WorkspaceRootKey::ALL
        .into_iter()
        .map(ReasonSubject::Root)
        .collect();
    all.extend([
        ReasonSubject::RuleMatch,
        ReasonSubject::Respond,
        ReasonSubject::Header,
        ReasonSubject::Body,
        ReasonSubject::Weight,
        ReasonSubject::Priority,
    ]);
    all
}

/// Which GUI path produces each kind, or why none can. Written from reading
/// every constructor of `FieldError` in `crates/` (`grep FieldErrorKind::`).
fn the_walk() -> Vec<(FieldErrorKind, Reach)> {
    use FieldErrorKind as K;
    use Reach::*;
    let path = |p| K::InvalidPath(p);
    vec![
        (
            K::ValueOutOfRange,
            Screen("Settings: host not an address, port outside 1–65535"),
        ),
        (
            K::InvalidInteger,
            Screen("Settings port text that is no number; body expected value; weight; priority"),
        ),
        (
            K::Empty,
            Contract(
                "a blank entry in the file-tree pattern lists; Settings has no editor for them",
            ),
        ),
        (
            path(PathError::Empty),
            Screen("response file left empty in File mode"),
        ),
        (
            path(PathError::Absolute),
            Screen("response file starting with /"),
        ),
        (
            path(PathError::WindowsPrefix),
            Screen("response file starting with a drive letter"),
        ),
        (
            path(PathError::Backslash),
            Screen("response file containing a backslash"),
        ),
        (
            path(PathError::EmptyComponent),
            Screen("response file containing //"),
        ),
        (
            path(PathError::DotComponent),
            Screen("response file containing a . or .. segment"),
        ),
        (
            path(PathError::Nul),
            Never(
                "a NUL byte is not typeable; a pasted one is not proved impossible, and would read the 'cannot say why' sentence",
            ),
        ),
        (
            path(PathError::WrongExtension),
            Never(
                "only parse_rule_set_path raises it, and the rule-set path is generated, never typed",
            ),
        ),
        (
            K::UnexpectedUrlOperator,
            Screen("rule: an operator chosen while the URL path is empty"),
        ),
        (
            K::MissingUrlOperator,
            Screen("rule: a URL path typed with no operator chosen"),
        ),
        (
            K::InvalidMethod,
            Contract(
                "a method outside GET, POST, PUT, PATCH, DELETE; the Method card offers only those",
            ),
        ),
        (
            K::InvalidHeaderName,
            Screen("header name with a space or other non-token character"),
        ),
        (
            K::UnexpectedValue,
            Screen("header or body condition Exists/Absent with a value typed"),
        ),
        (
            K::InvalidBodyPath,
            Screen("body condition path written as JSONPath"),
        ),
        (
            K::InvalidJson,
            Screen("body condition expected value that is not JSON"),
        ),
        (
            K::InvalidNumber,
            Screen("body condition expected value that is not a number"),
        ),
        (
            K::InvalidStatus,
            Screen("response status outside 100–599 or malformed"),
        ),
        (
            K::InvalidDelay,
            Screen("response delay that is not a whole number of milliseconds"),
        ),
        (
            K::ValueTypeMismatch,
            Never(
                "the GUI sends the value type the key takes; the other producer is MemoryWorkspace::new at admission",
            ),
        ),
        (
            K::UnknownEnumValue,
            Never("strategy and log level are chosen from pickers that offer only valid values"),
        ),
        (
            K::WrongJsonType,
            Never(
                "no producer yet, by design (D-54): MemoryWorkspace holds typed values and no file is read, so a value's JSON type is never wrong here; a production adapter reading a real config can raise it",
            ),
        ),
        (
            K::EmptyTransaction,
            Never(
                "EditTransaction::new on an empty intent list: an internal invariant, shown by the generic configuration-edit arm",
            ),
        ),
        (
            K::DuplicateCreationKey,
            Never("EditTransaction::new: an internal invariant"),
        ),
        (
            K::MissingArchiveRoot,
            Never("ArchivedSubtree::new: an internal invariant"),
        ),
        (
            K::DuplicateArchivedNode,
            Never("ArchivedSubtree::new: an internal invariant"),
        ),
        (
            K::InvalidRestorePlacement,
            Never("ArchivedSubtree::new: an internal invariant"),
        ),
        (
            K::InvalidArchiveTopology,
            Never("ArchivedSubtree::new: an internal invariant"),
        ),
        (
            K::DuplicateNodeId,
            Never("MemoryWorkspace::new, at admission, through install_workspace"),
        ),
        (
            K::DuplicateRuleSetPath,
            Never("MemoryWorkspace::new, at admission, through install_workspace"),
        ),
        (
            K::SaveTargetNotDirty,
            Never("inject_save_failure, a test control of the memory adapter"),
        ),
    ]
}

#[test]
fn every_variant_of_both_enums_is_in_the_walk() {
    let walked: BTreeSet<String> = the_walk()
        .iter()
        .map(|(kind, _)| match kind {
            FieldErrorKind::InvalidPath(path) => format!("{path:?}"),
            other => format!("{other:?}"),
        })
        .collect();
    let mut derived: BTreeSet<String> = BTreeSet::new();
    derived.extend(variants_of(PORT_SOURCE, "pub enum FieldErrorKind {"));
    derived.extend(variants_of(PORT_SOURCE, "pub enum PathError {"));
    // `InvalidPath` stands for its payload; `Empty` is both a kind and a path.
    derived.remove("InvalidPath");
    assert_eq!(walked, derived, "a variant was added or removed: walk it");
}

#[test]
fn the_walk_agrees_with_the_selector_for_every_subject() {
    let driven: Vec<FieldErrorKind> = cases().into_iter().map(|case| case.error.kind).collect();
    for (kind, reach) in the_walk() {
        let sayable: Vec<ReasonSubject> = every_subject()
            .into_iter()
            .filter(|subject| reason_key(*subject, &kind) != Key::ReasonUnsaid)
            .collect();
        match reach {
            Reach::Screen(_) | Reach::Contract(_) => {
                assert!(
                    !sayable.is_empty(),
                    "{kind:?} is reachable and has no sentence"
                );
                assert!(
                    driven.contains(&kind),
                    "{kind:?} is reachable and no driven case produces it"
                );
            }
            Reach::Never(_) => assert!(
                sayable.is_empty(),
                "{kind:?} is marked unreachable but speaks for {sayable:?}"
            ),
        }
    }
    // Every case a user can reach has its own sentence, and no two identities
    // that mean different things share one by accident: the same kind says
    // different words for host and port, and for path and pattern.
    assert_ne!(
        reason_key(
            ReasonSubject::Root(WorkspaceRootKey::ListenerIpAddress),
            &FieldErrorKind::ValueOutOfRange
        ),
        reason_key(
            ReasonSubject::Root(WorkspaceRootKey::ListenerPort),
            &FieldErrorKind::ValueOutOfRange
        ),
    );
}

// ── The live paths, driven through the reducer ────────────────────────────

#[test]
fn a_port_that_is_out_of_range_or_no_number_says_the_ports_sentence_in_both_locales() {
    for locale in [Locale::En, Locale::Ja] {
        let mut a = app(locale);
        for (typed, technical) in [
            ("70000", "root_value: ValueOutOfRange"),
            ("abc", "invalid digit found in string"),
        ] {
            a.update(Message::SettingsSetPort(typed.into()));
            let p = a.last_problem.as_ref().expect("a rejection");
            assert_eq!(
                p.detail,
                a.t(Key::ProblemDetailRejected)
                    .replace("{reason}", a.t(Key::ReasonPortRange)),
                "{locale:?} {typed}"
            );
            assert_eq!(
                p.technical_detail.as_deref(),
                Some(technical),
                "{locale:?} {typed}"
            );
        }
    }
}

#[test]
fn the_save_report_says_the_same_sentence_for_a_port_that_is_no_number() {
    for locale in [Locale::En, Locale::Ja] {
        let mut a = app(locale);
        a.update(Message::SettingsSetPort("abc".into()));
        let found = a.snapshot.as_ref().unwrap().unapplied_fields();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(
            found[0].reason,
            Some(FieldError::new(
                "root_value",
                FieldErrorKind::InvalidInteger
            ))
        );
        assert_eq!(a.unapplied_reason(&found[0]), a.t(Key::ReasonPortRange));
    }
}

#[test]
fn every_sentence_of_the_table_is_translated_and_keeps_its_placeholders() {
    let mut keys: std::collections::HashSet<Key> = std::collections::HashSet::new();
    for subject in every_subject() {
        for (kind, _) in the_walk() {
            keys.insert(reason_key(subject, &kind));
        }
    }
    keys.insert(Key::ProblemDetailRejected);
    keys.insert(Key::UnappliedDrawerLine);
    keys.insert(Key::UnappliedBannerOne);
    keys.insert(Key::UnappliedReasonStored);
    keys.insert(Key::UnappliedReasonNothing);
    assert!(keys.len() >= 24, "the table: {keys:?}");
    for key in keys {
        let (en, ja) = (Locale::En.t(key), Locale::Ja.t(key));
        assert_ne!(en, ja, "{key:?} is translated");
        assert!(!ja.is_ascii(), "{key:?} is Japanese, not English: {ja}");
        for placeholder in ["{reason}", "{field}", "{label}", "{value}"] {
            assert_eq!(
                en.contains(placeholder),
                ja.contains(placeholder),
                "{key:?} keeps {placeholder} in both"
            );
        }
    }
}

// ── Task 057 §1: the selector, recorded by hand ───────────────────────────
//
// Task 056's properties prove a class of wrongness absent (no identifier, the
// three readings agree, no reachable pair is cannot-say). None says *which*
// sentence a pair gets: swapping `InvalidJson` and `InvalidNumber` left all
// 557 tests green. A property cannot pin a mapping; a recorded table can.
//
// The table is written from MK-065 §4a–§4e, **not** generated from
// `reason_key`; the test would then prove only that the code equals itself.
// It pins *which sentence*, never its words: copy is MK-036's register, and
// the parity guard above already stops a missing or untranslated one.

/// Every pair with a sentence. Every pair absent from it must be
/// `ReasonUnsaid`. A rule has no row: it has no subject (§4e), and the `None`
/// of `ReasonSubject::of_field` is its own branch.
fn the_table() -> Vec<(ReasonSubject, FieldErrorKind, Key)> {
    use FieldErrorKind as E;
    use ReasonSubject as S;
    use WorkspaceRootKey as K;
    let mut rows = vec![
        // §4a — root settings.
        (
            S::Root(K::ListenerIpAddress),
            E::ValueOutOfRange,
            Key::ReasonHostNotIp,
        ),
        (
            S::Root(K::ListenerPort),
            E::ValueOutOfRange,
            Key::ReasonPortRange,
        ),
        (
            S::Root(K::ListenerPort),
            E::InvalidInteger,
            Key::ReasonPortRange,
        ),
        (
            S::Root(K::FileTreeExtraExcludes),
            E::Empty,
            Key::ReasonPatternEmpty,
        ),
        (
            S::Root(K::FileTreeInclude),
            E::Empty,
            Key::ReasonPatternEmpty,
        ),
        // §4c — the rule's match, conditions, response and numbers.
        (
            S::RuleMatch,
            E::UnexpectedUrlOperator,
            Key::ReasonUrlOperatorWithoutPath,
        ),
        (
            S::RuleMatch,
            E::MissingUrlOperator,
            Key::ReasonUrlPathWithoutOperator,
        ),
        (S::RuleMatch, E::InvalidMethod, Key::ReasonMethod),
        (S::Header, E::InvalidHeaderName, Key::ReasonHeaderName),
        (S::Header, E::UnexpectedValue, Key::ReasonNoValue),
        (S::Body, E::UnexpectedValue, Key::ReasonNoValue),
        (S::Body, E::InvalidBodyPath, Key::ReasonBodyPath),
        (S::Body, E::InvalidJson, Key::ReasonBodyJson),
        (S::Body, E::InvalidNumber, Key::ReasonBodyNumber),
        (S::Body, E::InvalidInteger, Key::ReasonBodyInteger),
        (S::Respond, E::InvalidStatus, Key::ReasonStatus),
        (S::Respond, E::InvalidDelay, Key::ReasonDelay),
        (S::Weight, E::InvalidInteger, Key::ReasonWeight),
        (S::Priority, E::InvalidInteger, Key::ReasonPriority),
    ];
    // §4b — paths, shared by the four path settings and by `response_file`.
    for subject in [
        S::Respond,
        S::Root(K::ServiceFallbackRespondDir),
        S::Root(K::TlsCertFile),
        S::Root(K::TlsKeyFile),
        S::Root(K::LogFile),
    ] {
        for (path, key) in [
            (PathError::Absolute, Key::ReasonPathRelative),
            (PathError::WindowsPrefix, Key::ReasonPathRelative),
            (PathError::Backslash, Key::ReasonPathBackslash),
            (PathError::EmptyComponent, Key::ReasonPathEmptyComponent),
            (PathError::DotComponent, Key::ReasonPathDotComponent),
            (PathError::Empty, Key::ReasonPathEmpty),
        ] {
            rows.push((subject, E::InvalidPath(path), key));
        }
    }
    rows
}

fn recorded(subject: ReasonSubject, kind: &FieldErrorKind) -> Key {
    let mut found = the_table()
        .into_iter()
        .filter(|(s, k, _)| *s == subject && k == kind)
        .map(|(_, _, key)| key);
    let first = found.next();
    assert!(
        found.next().is_none(),
        "{subject:?} / {kind:?} is recorded twice"
    );
    first.unwrap_or(Key::ReasonUnsaid)
}

#[test]
fn every_recorded_row_holds() {
    let rows = the_table();
    assert_eq!(
        rows.len(),
        19 + 5 * 6,
        "the table's size is part of the record"
    );
    for (subject, kind, key) in rows {
        assert_eq!(
            reason_key(subject, &kind),
            key,
            "{subject:?} / {kind:?} says the wrong sentence"
        );
    }
}

/// The one that bites: every subject against every variant, so the table and
/// the selector are the same function and an edit to one alone fails.
#[test]
fn nothing_outside_the_table_has_a_sentence_and_nothing_in_it_is_missing() {
    let kinds: Vec<FieldErrorKind> = the_walk().into_iter().map(|(kind, _)| kind).collect();
    // `the_walk` is proved complete against the model's own source by
    // `every_variant_of_both_enums_is_in_the_walk`; a new variant fails there
    // and in the selector's `match` before it reaches this walk.
    let subjects = every_subject();
    assert_eq!(subjects.len(), 20);
    let mut said = 0;
    for subject in &subjects {
        for kind in &kinds {
            let expected = recorded(*subject, kind);
            let actual = reason_key(*subject, kind);
            assert_eq!(
                actual, expected,
                "{subject:?} / {kind:?}: the selector says {actual:?}, the record says {expected:?}"
            );
            if expected != Key::ReasonUnsaid {
                said += 1;
            }
        }
    }
    assert_eq!(said, the_table().len(), "every row is reached by the walk");
}

// ── Task 057 §2: the rule, which is not a field ───────────────────────────

#[test]
fn a_lone_unapplied_rule_reads_its_own_banner_and_sentence_and_the_drawer_agrees() {
    for locale in [Locale::En, Locale::Ja] {
        let a = app(locale);
        let u = Unapplied {
            field: UnappliedField::Rule {
                rule_id: NodeId::new(),
            },
            stored: StoredValue::Nothing,
            reason: None,
        };
        let name = a.unapplied_name(&u.field);
        let reason = a.t(Key::ReasonRuleUnmatched);
        assert_eq!(a.unapplied_reason(&u), reason, "{locale:?}");
        assert_eq!(
            a.unapplied_banner_text(std::slice::from_ref(&u)).unwrap(),
            a.t(Key::UnappliedBannerRule)
                .replace("{rule}", &name)
                .replace("{reason}", reason),
            "{locale:?}: the rule banner, not the field banner"
        );
        assert!(a.unapplied_drawer_line(&u).ends_with(reason), "{locale:?}");
        let banner = a.unapplied_banner_text(&[u.clone(), u]).unwrap();
        assert_eq!(
            banner,
            a.t(Key::UnappliedBannerMany).replace("{count}", "2"),
            "{locale:?}"
        );
    }
    // The three strings of §4e, byte for byte.
    assert_eq!(
        Locale::En.t(Key::UnappliedBannerRule),
        "Saved. The rule {rule} was not applied. {reason}"
    );
    assert_eq!(
        Locale::En.t(Key::ReasonRuleUnmatched),
        "The application could not tell which of its fields differ. Open the rule and check it."
    );
    assert_eq!(
        Locale::En.t(Key::UnappliedBannerMany),
        "Saved. {count} changes were not applied."
    );
    assert_eq!(
        Locale::Ja.t(Key::UnappliedBannerRule),
        "保存しました。ルール「{rule}」は適用されていません。{reason}"
    );
    assert_eq!(
        Locale::Ja.t(Key::ReasonRuleUnmatched),
        "どのフィールドが異なるかを特定できませんでした。ルールを開いて確認してください。"
    );
    assert_eq!(
        Locale::Ja.t(Key::UnappliedBannerMany),
        "保存しました。{count} 件の変更が適用されていません。"
    );
}

// ── Task 068: the method sentence, written by hand ───────────────────────
//
// The table above pins *which* sentence a pair says, never its words. The
// words of this one name the methods the engine matches, so they are recorded
// here, verbatim and by hand, in both locales: apimock-routing 6.3.0 added
// PATCH, and a sentence that omits it is false.

#[test]
fn the_method_sentence_names_the_five_methods_the_engine_matches_in_both_locales() {
    use apimokka_i18n::Locale;
    let expected = [
        (
            Locale::En,
            "Method must be GET, POST, PUT, PATCH or DELETE, or empty for any method.",
        ),
        (
            Locale::Ja,
            "メソッドは GET、POST、PUT、PATCH、DELETE のいずれか、または空（すべてのメソッド）で指定してください。",
        ),
    ];
    for (locale, sentence) in expected {
        let mut a = App::new().0;
        a.locale = locale;
        assert_eq!(a.t(Key::ReasonMethod), sentence, "{locale:?}");
    }
}
