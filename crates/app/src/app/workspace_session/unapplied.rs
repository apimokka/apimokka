//! MK-064 §3: the one predicate behind "this field does not hold what is
//! stored" — which fields, not only whether any.
//!
//! Boundary decision: single-responsibility — this is the only definition of
//! the predicate. `WorkspaceSession::has_pending_drafts` (the leave prompt)
//! is `!unapplied_fields().is_empty()`; the save report, the banner and the
//! standing field line read the same list. A child of `workspace_session` so
//! it reads the session's private state without widening it.
//!
//! **The identity is as narrow as the field; the operation key is as wide as
//! the mapping that commits it** (task 052, D-51). `UnappliedField` names what
//! a report can say. It is never stored in a `TransientOperation`: a key per
//! field is what produced D-51.
//!
//! The decision itself is unchanged from task 050: what the typed text *means*
//! against what is stored, not how it was typed (D-49). Where one mapping
//! commits several fields (`map_rule_match`, `map_response`), the group is
//! tested as before, and only a group that disagrees is taken apart: each
//! field is then mapped on its own, with every other field as stored, so the
//! one that makes the group disagree is the one named.

use super::{DraftBinding, PerRuleNumber, RuleEditorDraft, WorkspaceSession, parse_per_rule};
use crate::app::RuleMatchDraftField;
use apimokka_model::snapshot::RespondMode;
use apimokka_model::workspace_port::{
    FieldErrorKind, map_body_condition, map_header_condition, map_response, map_root_setting,
    map_rule_match,
};
use apimokka_model::{FieldError, NodeId, ResponseMode, WorkspaceEditValue, WorkspaceRootKey};

/// The five fields `map_response` commits together, one identity each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RespondField {
    Mode,
    Text,
    FilePath,
    Status,
    Delay,
}

/// Every draft that can disagree with what is stored, as narrowly as a screen
/// can name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnappliedField {
    Root(WorkspaceRootKey),
    RuleMatch {
        rule_id: NodeId,
        field: RuleMatchDraftField,
    },
    Respond {
        rule_id: NodeId,
        field: RespondField,
    },
    Header {
        rule_id: NodeId,
        index: usize,
    },
    Body {
        rule_id: NodeId,
        index: usize,
    },
    PerRule {
        rule_id: NodeId,
        field: PerRuleNumber,
    },
    /// The rule's draft cannot be lined up with the stored rule at all (the
    /// rule is gone, or its conditions no longer correspond). No field exists
    /// to name, so none is invented.
    Rule {
        rule_id: NodeId,
    },
}

/// What is stored, as a value rather than a sentence, so the view can word it
/// in the user's locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredValue {
    Text(String),
    /// Nothing is stored for this field.
    Nothing,
    Mode(RespondMode),
}

impl StoredValue {
    fn text(value: impl Into<String>) -> Self {
        let value = value.into();
        if value.is_empty() {
            Self::Nothing
        } else {
            Self::Text(value)
        }
    }
}

/// One unapplied field: which, what is stored, and why it was refused when
/// the text does not map. `reason` is the rejection itself, as a value: the
/// words for it are chosen at the edge, in the reader's locale (MK-065 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unapplied {
    pub field: UnappliedField,
    pub stored: StoredValue,
    pub reason: Option<FieldError>,
}

fn response_mode(mode: RespondMode) -> ResponseMode {
    match mode {
        RespondMode::InlineText => ResponseMode::Inline,
        RespondMode::ServeFile => ResponseMode::File,
    }
}

impl WorkspaceSession {
    /// The leave prompt asks whether this list is empty; the save report names
    /// what is in it. There is no second definition.
    pub fn has_pending_drafts(&self) -> bool {
        !self.unapplied_fields().is_empty()
    }

    pub fn unapplied_fields(&self) -> Vec<Unapplied> {
        let mut found = self.unapplied_root();
        let mut ids: Vec<NodeId> = self.rule_drafts.keys().copied().collect();
        ids.sort_by_key(|id| id.0);
        for id in ids {
            found.extend(self.unapplied_in_rule(id));
        }
        found
    }

    /// The rule as the sidebar and the editor header name it, when it is still
    /// in the store (MK-065 task 056 §7).
    pub fn rule_summary(&self, rule_id: NodeId) -> Option<String> {
        self.rule_sets
            .iter()
            .flat_map(|rule_set| &rule_set.rules)
            .find(|rule| rule.id == rule_id)
            .map(|rule| rule.summary())
    }

    pub fn unapplied_root(&self) -> Vec<Unapplied> {
        use WorkspaceEditValue as V;
        let drafts = &self.root_drafts;
        let mut found = Vec::new();
        for key in [
            WorkspaceRootKey::ListenerIpAddress,
            WorkspaceRootKey::ListenerPort,
            WorkspaceRootKey::LogFile,
        ] {
            let (typed, stored, stored_text): (Result<V, FieldError>, V, String) = match key {
                WorkspaceRootKey::ListenerIpAddress => (
                    Ok(V::String(drafts.listener_ip.clone())),
                    V::String(self.root_settings.listener_ip.clone()),
                    self.root_settings.listener_ip.clone(),
                ),
                WorkspaceRootKey::LogFile => (
                    Ok(V::String(drafts.log_file.clone())),
                    V::String(self.root_settings.log_file.clone()),
                    self.root_settings.log_file.clone(),
                ),
                _ => (
                    drafts
                        .listener_port
                        .parse::<i64>()
                        .map(V::Integer)
                        // Not a number at all: the sentence is the port's, and
                        // only the live banner's technical line keeps the
                        // standard library's own message (task 055 pinned it).
                        .map_err(|_| FieldError::new("root_value", FieldErrorKind::InvalidInteger)),
                    V::Integer(self.root_settings.listener_port.into()),
                    self.root_settings.listener_port.to_string(),
                ),
            };
            let meant = typed.and_then(|value| map_root_setting(key, value));
            let stored_mapped = map_root_setting(key, stored).ok();
            match meant {
                Err(reason) => found.push(Unapplied {
                    field: UnappliedField::Root(key),
                    stored: StoredValue::text(stored_text),
                    reason: Some(reason),
                }),
                Ok(meant) if Some(&meant) != stored_mapped.as_ref() => found.push(Unapplied {
                    field: UnappliedField::Root(key),
                    stored: StoredValue::text(stored_text),
                    reason: None,
                }),
                Ok(_) => {}
            }
        }
        found
    }

    /// The unapplied fields of one rule's draft. The editor reads this for the
    /// selected rule; `unapplied_fields` reads it for all of them.
    pub fn unapplied_in_rule(&self, rule_id: NodeId) -> Vec<Unapplied> {
        let Some(draft) = self.rule_drafts.get(&rule_id) else {
            return Vec::new();
        };
        let whole_rule = || {
            vec![Unapplied {
                field: UnappliedField::Rule { rule_id },
                stored: StoredValue::Nothing,
                reason: None,
            }]
        };
        let Some(canonical) = self.latest.rule(rule_id) else {
            return whole_rule();
        };
        let Some(fresh) = RuleEditorDraft::from_snapshot(&self.latest, rule_id) else {
            return whole_rule();
        };
        let mut found = Vec::new();
        self.unapplied_match(rule_id, draft, &fresh, canonical, &mut found);
        self.unapplied_respond(rule_id, draft, &fresh, canonical, &mut found);
        if !self.unapplied_conditions(rule_id, draft, &fresh, canonical, &mut found) {
            return whole_rule();
        }
        self.unapplied_per_rule(rule_id, draft, &mut found);
        found
    }

    fn unapplied_match(
        &self,
        rule_id: NodeId,
        draft: &RuleEditorDraft,
        fresh: &RuleEditorDraft,
        canonical: &apimokka_model::workspace_port::PortRuleView,
        found: &mut Vec<Unapplied>,
    ) {
        let (d, f) = (&draft.payload, &fresh.payload);
        let agrees =
            |mapped: &Result<_, FieldError>| mapped.as_ref().ok() == Some(canonical.rule_match());
        if agrees(&map_rule_match(&d.url_path, d.url_path_op, &d.method)) {
            return;
        }
        let candidates = [
            (
                RuleMatchDraftField::UrlPath,
                map_rule_match(&d.url_path, f.url_path_op, &f.method),
                d.url_path != f.url_path,
                StoredValue::text(f.url_path.clone()),
            ),
            (
                RuleMatchDraftField::UrlPathOp,
                map_rule_match(&f.url_path, d.url_path_op, &f.method),
                d.url_path_op != f.url_path_op,
                StoredValue::text(f.url_path_op.map(|op| op.to_string()).unwrap_or_default()),
            ),
            (
                RuleMatchDraftField::Method,
                map_rule_match(&f.url_path, f.url_path_op, &d.method),
                d.method != f.method,
                StoredValue::text(f.method.clone()),
            ),
        ];
        // The field whose own text makes the mapping disagree; failing that,
        // any whose text differs (a coupling between fields); failing that,
        // all of them — never silence for a group that disagrees.
        let mut named: Vec<usize> = (0..3).filter(|i| !agrees(&candidates[*i].1)).collect();
        if named.is_empty() {
            named = (0..3).filter(|i| candidates[*i].2).collect();
        }
        if named.is_empty() {
            named = vec![0, 1, 2];
        }
        for i in named {
            let (field, mapped, _, stored) = &candidates[i];
            found.push(Unapplied {
                field: UnappliedField::RuleMatch {
                    rule_id,
                    field: *field,
                },
                stored: stored.clone(),
                reason: mapped.as_ref().err().cloned(),
            });
        }
    }

    fn unapplied_respond(
        &self,
        rule_id: NodeId,
        draft: &RuleEditorDraft,
        fresh: &RuleEditorDraft,
        canonical: &apimokka_model::workspace_port::PortRuleView,
        found: &mut Vec<Unapplied>,
    ) {
        let (d, f) = (&draft.payload.respond, &fresh.payload.respond);
        let (d_delay, f_delay) = (&draft.response_delay, &fresh.response_delay);
        let agrees =
            |mapped: &Result<_, FieldError>| mapped.as_ref().ok() == Some(canonical.respond());
        let map = |mode, text: &str, file: &str, status: &str, delay: &str| {
            map_response(response_mode(mode), text, file, status, delay)
        };
        if agrees(&map(d.mode, &d.text, &d.file_path, &d.status, d_delay)) {
            return;
        }
        let candidates = [
            (
                RespondField::Mode,
                map(d.mode, &f.text, &f.file_path, &f.status, f_delay),
                d.mode != f.mode,
                StoredValue::Mode(f.mode),
            ),
            (
                RespondField::Text,
                map(f.mode, &d.text, &f.file_path, &f.status, f_delay),
                d.text != f.text,
                StoredValue::text(f.text.clone()),
            ),
            (
                RespondField::FilePath,
                map(f.mode, &f.text, &d.file_path, &f.status, f_delay),
                d.file_path != f.file_path,
                StoredValue::text(f.file_path.clone()),
            ),
            (
                RespondField::Status,
                map(f.mode, &f.text, &f.file_path, &d.status, f_delay),
                d.status != f.status,
                StoredValue::text(f.status.clone()),
            ),
            (
                RespondField::Delay,
                map(f.mode, &f.text, &f.file_path, &f.status, d_delay),
                d_delay != f_delay,
                StoredValue::text(f_delay.clone()),
            ),
        ];
        let mut named: Vec<usize> = (0..5).filter(|i| !agrees(&candidates[*i].1)).collect();
        if named.is_empty() {
            named = (0..5).filter(|i| candidates[*i].2).collect();
        }
        if named.is_empty() {
            named = (0..5).collect();
        }
        for i in named {
            let (field, mapped, _, stored) = &candidates[i];
            found.push(Unapplied {
                field: UnappliedField::Respond {
                    rule_id,
                    field: *field,
                },
                stored: stored.clone(),
                reason: mapped.as_ref().err().cloned(),
            });
        }
    }

    /// `false` when the draft's conditions cannot be lined up with the stored
    /// rule's at all — the caller reports the rule rather than a condition.
    fn unapplied_conditions(
        &self,
        rule_id: NodeId,
        draft: &RuleEditorDraft,
        fresh: &RuleEditorDraft,
        canonical: &apimokka_model::workspace_port::PortRuleView,
        found: &mut Vec<Unapplied>,
    ) -> bool {
        let stored_headers = &canonical.conditions().headers;
        let stored_body = &canonical.conditions().body;
        if draft.payload.headers.len() != draft.header_bindings.len()
            || draft.payload.body.len() != draft.body_bindings.len()
            || draft.header_bindings.len() < stored_headers.len()
            || draft.body_bindings.len() < stored_body.len()
        {
            return false;
        }
        for (index, (payload, binding)) in draft
            .payload
            .headers
            .iter()
            .zip(&draft.header_bindings)
            .enumerate()
        {
            let mapped = map_header_condition(&payload.name, payload.op, &payload.value);
            let position = match binding {
                DraftBinding::Existing(id) => stored_headers
                    .iter()
                    .position(|condition| condition.id == *id),
                DraftBinding::Pending(_) => None,
            };
            let agrees = position.is_some_and(|at| {
                index < stored_headers.len()
                    && mapped
                        .as_ref()
                        .is_ok_and(|mapped| stored_headers[at].condition == *mapped)
            });
            if !agrees {
                let stored = position
                    .and_then(|at| fresh.payload.headers.get(at))
                    .map(|stored| {
                        StoredValue::text(
                            format!("{} {} {}", stored.name, stored.op, stored.value)
                                .trim()
                                .to_owned(),
                        )
                    })
                    .unwrap_or(StoredValue::Nothing);
                found.push(Unapplied {
                    field: UnappliedField::Header { rule_id, index },
                    stored,
                    reason: mapped.err(),
                });
            }
        }
        for (index, (payload, binding)) in draft
            .payload
            .body
            .iter()
            .zip(&draft.body_bindings)
            .enumerate()
        {
            let mapped = map_body_condition(&payload.path, payload.op, &payload.value);
            let position = match binding {
                DraftBinding::Existing(id) => {
                    stored_body.iter().position(|condition| condition.id == *id)
                }
                DraftBinding::Pending(_) => None,
            };
            let agrees = position.is_some_and(|at| {
                index < stored_body.len()
                    && mapped
                        .as_ref()
                        .is_ok_and(|mapped| stored_body[at].condition == *mapped)
            });
            if !agrees {
                let stored = position
                    .and_then(|at| fresh.payload.body.get(at))
                    .map(|stored| {
                        StoredValue::text(
                            format!("{} {} {}", stored.path, stored.op, stored.value)
                                .trim()
                                .to_owned(),
                        )
                    })
                    .unwrap_or(StoredValue::Nothing);
                found.push(Unapplied {
                    field: UnappliedField::Body { rule_id, index },
                    stored,
                    reason: mapped.err(),
                });
            }
        }
        true
    }

    /// Weight and priority are kept as typed (D-43); the number they last
    /// parsed to is in the prototype, which is what is stored.
    fn unapplied_per_rule(
        &self,
        rule_id: NodeId,
        draft: &RuleEditorDraft,
        found: &mut Vec<Unapplied>,
    ) {
        let extras = self.prototype.rule_extras.get(&rule_id);
        if let Some(text) = draft.weight_text.as_deref()
            && parse_per_rule::<u32>(text).is_err()
        {
            found.push(Unapplied {
                field: UnappliedField::PerRule {
                    rule_id,
                    field: PerRuleNumber::Weight,
                },
                stored: extras
                    .and_then(|extras| extras.weight)
                    .map_or(StoredValue::Nothing, |weight| {
                        StoredValue::text(weight.to_string())
                    }),
                reason: Some(FieldError::new("weight", FieldErrorKind::InvalidInteger)),
            });
        }
        if let Some(text) = draft.priority_text.as_deref()
            && parse_per_rule::<i32>(text).is_err()
        {
            found.push(Unapplied {
                field: UnappliedField::PerRule {
                    rule_id,
                    field: PerRuleNumber::Priority,
                },
                stored: extras
                    .and_then(|extras| extras.priority)
                    .map_or(StoredValue::Nothing, |priority| {
                        StoredValue::text(priority.to_string())
                    }),
                reason: Some(FieldError::new("priority", FieldErrorKind::InvalidInteger)),
            });
        }
    }
}
