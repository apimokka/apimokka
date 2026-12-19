//! MK-064: the words for a field the save did not apply, and the one place
//! the save outcome decides how it reaches the banner.
//!
//! Boundary decision: single-responsibility — every sentence about an
//! unapplied field is built here, from the locale tables only, so a wording
//! change is one edit per locale. The predicate that finds the fields is
//! `workspace_session::unapplied`; this file only says what it found.

use super::rejection_text::ReasonSubject;
use super::workspace_session::{
    PerRuleNumber, RespondField, StoredValue, Unapplied, UnappliedField,
};
use super::{App, RuleMatchDraftField, TransientOperation};
use crate::shell::view::{ActiveBanner, active_banner};
use apimokka_i18n::Key;
use apimokka_model::snapshot::RespondMode;

/// The operation whose rejection speaks about the same field, so a save
/// outcome naming that field can take its place on the banner (§4b). This
/// reads an identity and returns a key to *look up*; no operation is ever
/// stored under a field's identity (D-51: the key is as wide as the mapping).
fn rejection_about(field: &UnappliedField) -> Option<TransientOperation> {
    Some(match *field {
        UnappliedField::Root(key) => TransientOperation::Root(key),
        UnappliedField::RuleMatch { rule_id, .. } => TransientOperation::RuleMatch { rule_id },
        UnappliedField::Respond { rule_id, .. } => TransientOperation::Respond { rule_id },
        UnappliedField::Header { rule_id, index } => TransientOperation::Header { rule_id, index },
        UnappliedField::Body { rule_id, index } => TransientOperation::Body { rule_id, index },
        UnappliedField::PerRule { rule_id, field } => {
            TransientOperation::PerRule { rule_id, field }
        }
        UnappliedField::Rule { .. } => return None,
    })
}

impl App {
    /// The field as the screen names it.
    pub(crate) fn unapplied_name(&self, field: &UnappliedField) -> String {
        match *field {
            UnappliedField::Root(key) => match key {
                apimokka_model::WorkspaceRootKey::ListenerIpAddress => {
                    self.t(Key::SettingsHost).to_owned()
                }
                apimokka_model::WorkspaceRootKey::LogFile => {
                    self.t(Key::SettingsLogFile).to_owned()
                }
                _ => self.t(Key::SettingsPort).to_owned(),
            },
            UnappliedField::RuleMatch { field, .. } => self
                .t(match field {
                    RuleMatchDraftField::UrlPath => Key::UrlPathCardTitle,
                    RuleMatchDraftField::UrlPathOp => Key::UnappliedFieldUrlPathOp,
                    RuleMatchDraftField::Method => Key::MethodCardTitle,
                })
                .to_owned(),
            UnappliedField::Respond { field, .. } => self
                .t(match field {
                    RespondField::Mode => Key::UnappliedFieldRespondMode,
                    RespondField::Text => Key::RespondModeInline,
                    RespondField::FilePath => Key::UnappliedFieldRespondFile,
                    RespondField::Status => Key::RespondStatusLabel,
                    RespondField::Delay => Key::RespondDelayLabel,
                })
                .to_owned(),
            UnappliedField::Header { index, .. } => self
                .t(Key::UnappliedFieldHeader)
                .replace("{n}", &(index + 1).to_string()),
            UnappliedField::Body { index, .. } => self
                .t(Key::UnappliedFieldBody)
                .replace("{n}", &(index + 1).to_string()),
            UnappliedField::PerRule { field, .. } => self
                .t(match field {
                    PerRuleNumber::Weight => Key::RuleWeightLabel,
                    PerRuleNumber::Priority => Key::RulePriorityLabel,
                })
                .to_owned(),
            // No field can be named, but the rule can: its summary is what the
            // sidebar and the editor header show (task 056 §7). A rule that is
            // gone from the store has none, and keeps the generic words.
            UnappliedField::Rule { rule_id } => self
                .snapshot
                .as_ref()
                .and_then(|session| session.rule_summary(rule_id))
                .unwrap_or_else(|| self.t(Key::UnappliedFieldRule).to_owned()),
        }
    }

    fn unapplied_value(&self, stored: &StoredValue) -> Option<String> {
        match stored {
            StoredValue::Text(text) => Some(text.clone()),
            StoredValue::Nothing => None,
            StoredValue::Mode(RespondMode::InlineText) => {
                Some(self.t(Key::RespondModeInline).to_owned())
            }
            StoredValue::Mode(RespondMode::ServeFile) => {
                Some(self.t(Key::RespondModeFile).to_owned())
            }
        }
    }

    /// The reason, as one sentence (MK-065 task 056). The refusal's own
    /// sentence when the text did not map; the stored value when it mapped and
    /// still disagrees. Both compose the same way after "was not applied."
    pub(crate) fn unapplied_reason(&self, unapplied: &Unapplied) -> String {
        // A whole rule has no field, so it has no subject (MK-065 §4e): the
        // sentence says what the application could not do, and pretends to no
        // cause. This is the one place `of_field`'s `None` is routed.
        let Some(subject) = ReasonSubject::of_field(&unapplied.field) else {
            return self.t(Key::ReasonRuleUnmatched).to_owned();
        };
        if let Some(error) = &unapplied.reason {
            return self.rejection_sentence(subject, error);
        }
        match self.unapplied_value(&unapplied.stored) {
            Some(value) => self
                .t(Key::UnappliedReasonStored)
                .replace("{value}", &value),
            None => self.t(Key::UnappliedReasonNothing).to_owned(),
        }
    }

    /// §4c: the standing line on the field. Names the stored value.
    pub(crate) fn unapplied_field_line(&self, unapplied: &Unapplied) -> String {
        match self.unapplied_value(&unapplied.stored) {
            Some(value) => self.t(Key::UnappliedFieldLine).replace("{value}", &value),
            None => self.t(Key::UnappliedFieldLineNothing).to_owned(),
        }
    }

    /// §4a: one drawer line per unapplied field.
    pub(crate) fn unapplied_drawer_line(&self, unapplied: &Unapplied) -> String {
        self.t(Key::UnappliedDrawerLine)
            .replace("{label}", self.t(Key::UnappliedLabel))
            .replace("{field}", &self.unapplied_name(&unapplied.field))
            .replace("{reason}", &self.unapplied_reason(unapplied))
    }

    /// §4b: the sentence the banner carries. One field is named; more than one
    /// is counted, with the names in the drawer.
    pub(crate) fn unapplied_banner_text(&self, found: &[Unapplied]) -> Option<String> {
        match found {
            [] => None,
            // A rule is not a field (MK-065 §4e): it has its own sentence.
            [one] if matches!(one.field, UnappliedField::Rule { .. }) => Some(
                self.t(Key::UnappliedBannerRule)
                    .replace("{rule}", &self.unapplied_name(&one.field))
                    .replace("{reason}", &self.unapplied_reason(one)),
            ),
            [one] => Some(
                self.t(Key::UnappliedBannerOne)
                    .replace("{field}", &self.unapplied_name(&one.field))
                    .replace("{reason}", &self.unapplied_reason(one)),
            ),
            many => Some(
                self.t(Key::UnappliedBannerMany)
                    .replace("{count}", &many.len().to_string()),
            ),
        }
    }

    /// The unapplied fields of the selected rule, read live from the one
    /// predicate. The editor's standing lines come from here.
    pub(crate) fn selected_rule_unapplied(&self) -> Vec<Unapplied> {
        match (self.snapshot.as_ref(), self.selection.rule) {
            (Some(session), Some(rule_id)) => session.unapplied_in_rule(rule_id),
            _ => Vec::new(),
        }
    }

    /// What a save that completed says about itself (MK-063's one statement,
    /// MK-064 §4b). The save path reported whether it pushed an entry; the
    /// stack is not read.
    pub(super) fn present_save_outcome(&mut self) {
        let Some(report) = self.last_save_report.as_ref() else {
            return;
        };
        let entry_pushed = report.entry_pushed;
        let found = report.unapplied.clone();
        self.notice_replaces_rejection = false;
        if let Some(text) = self.unapplied_banner_text(&found) {
            // A save outcome replaces a rejection about the same field and
            // nothing else: it never outranks a standing undo banner, and it
            // is not parked behind one to appear on a later dismissal.
            let replaces = self.last_problem.is_some()
                && self.transient_problem_operation.is_some_and(|standing| {
                    found
                        .iter()
                        .any(|unapplied| rejection_about(&unapplied.field) == Some(standing))
                });
            self.notice = Some(text);
            self.notice_replaces_rejection = replaces;
            if !matches!(active_banner(self), Some(ActiveBanner::Notice)) {
                self.notice = None;
                self.notice_replaces_rejection = false;
            }
        } else if !entry_pushed {
            self.notice = Some(self.t(Key::FallbackSavedHint).to_string());
        }
    }
}
