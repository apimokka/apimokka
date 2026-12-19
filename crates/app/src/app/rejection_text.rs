//! MK-065 task 056: the sentence that says *why* a field was refused.
//!
//! Boundary decision: single-responsibility — the one selector from a refused
//! field to its sentence. The rejection banner's detail, the save banner and
//! the drawer row all read it, so the three can never word one rejection
//! differently. Which words, in which language, is the locale tables' work;
//! which *pair* gets which words is decided here and nowhere else.
//!
//! The selector is `(identity, FieldErrorKind)`. The identity is as narrow as
//! the field (MK-064: the report identity is as narrow as the field), and it
//! is built from the operation or the unapplied field — never from the error's
//! `&'static str` field name, so renaming that string cannot move a sentence.
//! `FieldError.field` is `root_value` for fourteen settings; the kind alone
//! cannot say "not an IP address" from "outside 1–65535".
//!
//! The outer `match` is over every `FieldErrorKind` with no wildcard arm, as
//! `HistoryEntry::banner_key` is over its entries: adding a variant fails to
//! compile until it has chosen its sentence. The one deliberate fallback is
//! [`Key::ReasonUnsaid`], reached only by pairs `rejection_text_tests` proves
//! no field edit can produce.

use super::App;
use super::TransientOperation;
use super::workspace_session::UnappliedField;
use apimokka_i18n::Key;
use apimokka_model::workspace_port::{FieldErrorKind, PathError};
use apimokka_model::{FieldError, WorkspaceRootKey};

/// Which field's rejection this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReasonSubject {
    Root(WorkspaceRootKey),
    /// URL path, its operator, and the method: `map_rule_match` reads the three
    /// together, and each kind it can raise belongs to exactly one of them.
    RuleMatch,
    /// Mode, text, file, status and delay, for the same reason.
    Respond,
    Header,
    Body,
    Weight,
    Priority,
}

impl ReasonSubject {
    /// The live rejection's identity: the operation that was refused.
    pub(super) fn of_operation(operation: TransientOperation) -> Self {
        match operation {
            TransientOperation::Root(key) => Self::Root(key),
            TransientOperation::RuleMatch { .. } => Self::RuleMatch,
            TransientOperation::Respond { .. } => Self::Respond,
            TransientOperation::Header { .. } => Self::Header,
            TransientOperation::Body { .. } => Self::Body,
            TransientOperation::PerRule { field, .. } => match field {
                super::PerRuleNumber::Weight => Self::Weight,
                super::PerRuleNumber::Priority => Self::Priority,
            },
        }
    }

    /// The save report's identity: the field that was not applied. A whole
    /// rule that cannot be lined up has no field, and so no subject.
    pub(super) fn of_field(field: &UnappliedField) -> Option<Self> {
        Some(match *field {
            UnappliedField::Root(key) => Self::Root(key),
            UnappliedField::RuleMatch { .. } => Self::RuleMatch,
            UnappliedField::Respond { .. } => Self::Respond,
            UnappliedField::Header { .. } => Self::Header,
            UnappliedField::Body { .. } => Self::Body,
            UnappliedField::PerRule { field, .. } => match field {
                super::PerRuleNumber::Weight => Self::Weight,
                super::PerRuleNumber::Priority => Self::Priority,
            },
            UnappliedField::Rule { .. } => return None,
        })
    }
}

/// The four root settings that hold a workspace-relative path.
fn is_path_setting(key: WorkspaceRootKey) -> bool {
    use WorkspaceRootKey as K;
    match key {
        K::ServiceFallbackRespondDir | K::TlsCertFile | K::TlsKeyFile | K::LogFile => true,
        K::ListenerIpAddress
        | K::ListenerPort
        | K::ServiceStrategy
        | K::TlsEnabled
        | K::LogLevel
        | K::LogFormat
        | K::FileTreeShowHidden
        | K::FileTreeBuiltinExcludes
        | K::FileTreeExtraExcludes
        | K::FileTreeInclude => false,
    }
}

fn path_key(path: PathError) -> Key {
    match path {
        PathError::Absolute | PathError::WindowsPrefix => Key::ReasonPathRelative,
        PathError::Backslash => Key::ReasonPathBackslash,
        PathError::EmptyComponent => Key::ReasonPathEmptyComponent,
        PathError::DotComponent => Key::ReasonPathDotComponent,
        PathError::Empty => Key::ReasonPathEmpty,
        // A NUL cannot be typed into the field, and a rule-set path is
        // generated, never typed: neither reaches a user.
        PathError::Nul | PathError::WrongExtension => Key::ReasonUnsaid,
    }
}

/// The key of the sentence for this refusal.
pub(crate) fn reason_key(subject: ReasonSubject, kind: &FieldErrorKind) -> Key {
    use FieldErrorKind as E;
    use ReasonSubject as S;
    let unsaid = Key::ReasonUnsaid;
    match kind {
        E::ValueOutOfRange => match subject {
            S::Root(WorkspaceRootKey::ListenerIpAddress) => Key::ReasonHostNotIp,
            S::Root(WorkspaceRootKey::ListenerPort) => Key::ReasonPortRange,
            _ => unsaid,
        },
        E::InvalidInteger => match subject {
            // The port text is not a number at all (normalised from the
            // standard library's parse failure).
            S::Root(WorkspaceRootKey::ListenerPort) => Key::ReasonPortRange,
            S::Body => Key::ReasonBodyInteger,
            S::Weight => Key::ReasonWeight,
            S::Priority => Key::ReasonPriority,
            _ => unsaid,
        },
        E::Empty => match subject {
            S::Root(
                WorkspaceRootKey::FileTreeExtraExcludes | WorkspaceRootKey::FileTreeInclude,
            ) => Key::ReasonPatternEmpty,
            _ => unsaid,
        },
        E::InvalidPath(path) => match subject {
            S::Respond => path_key(*path),
            S::Root(key) if is_path_setting(key) => path_key(*path),
            _ => unsaid,
        },
        E::UnexpectedUrlOperator => match subject {
            S::RuleMatch => Key::ReasonUrlOperatorWithoutPath,
            _ => unsaid,
        },
        E::MissingUrlOperator => match subject {
            S::RuleMatch => Key::ReasonUrlPathWithoutOperator,
            _ => unsaid,
        },
        E::InvalidMethod => match subject {
            S::RuleMatch => Key::ReasonMethod,
            _ => unsaid,
        },
        E::InvalidHeaderName => match subject {
            S::Header => Key::ReasonHeaderName,
            _ => unsaid,
        },
        E::UnexpectedValue => match subject {
            S::Header | S::Body => Key::ReasonNoValue,
            _ => unsaid,
        },
        E::InvalidBodyPath => match subject {
            S::Body => Key::ReasonBodyPath,
            _ => unsaid,
        },
        E::InvalidJson => match subject {
            S::Body => Key::ReasonBodyJson,
            _ => unsaid,
        },
        E::InvalidNumber => match subject {
            S::Body => Key::ReasonBodyNumber,
            _ => unsaid,
        },
        E::InvalidStatus => match subject {
            S::Respond => Key::ReasonStatus,
            _ => unsaid,
        },
        E::InvalidDelay => match subject {
            S::Respond => Key::ReasonDelay,
            _ => unsaid,
        },
        // Kinds no field edit raises: the GUI offers only valid enum values
        // and the right value type (`ValueTypeMismatch`, `UnknownEnumValue`);
        // `WrongJsonType` has no producer until a production adapter reads a real
        // config (D-54, an integration surface); the rest belong to
        // transactions and admission, which reach the banner without a field
        // (`install_workspace`, `EditTransaction::new`).
        E::WrongJsonType
        | E::ValueTypeMismatch
        | E::UnknownEnumValue
        | E::EmptyTransaction
        | E::DuplicateCreationKey
        | E::MissingArchiveRoot
        | E::DuplicateArchivedNode
        | E::InvalidRestorePlacement
        | E::InvalidArchiveTopology
        | E::DuplicateNodeId
        | E::DuplicateRuleSetPath
        | E::SaveTargetNotDirty => unsaid,
    }
}

impl App {
    /// The sentence for a refusal, in the active locale. Every surface that
    /// says why a field was refused calls this one function.
    pub(super) fn rejection_sentence(&self, subject: ReasonSubject, error: &FieldError) -> String {
        self.t(reason_key(subject, &error.kind)).to_owned()
    }
}
