//! Boundary decision: single-responsibility — task 071's coalescing rule and
//! nothing else: which field an undo entry describes, whether the next entry
//! extends it, and whether a run ended where it began. `push_undo` is the one
//! caller; the entries themselves live in `app.rs` with the rest of MK-045.

use super::{HistoryEntry, NodeId};

/// What an entry edits: the node it belongs to (none for a setting) and a
/// name for the field. Two entries with the same identity describe the same
/// field of the same node.
pub(super) type RunField = (Option<NodeId>, String);

/// The one changed part of a before/after pair, if exactly one changed. An
/// entry that changed several parts at once (a mode switch that also rewrites
/// text) has no single field and never coalesces.
fn single_change(parts: &[(&'static str, bool)]) -> Option<&'static str> {
    let mut changed = parts.iter().filter(|(_, changed)| *changed);
    match (changed.next(), changed.next()) {
        (Some((name, _)), None) => Some(name),
        _ => None,
    }
}

impl HistoryEntry {
    /// The field this entry edits, or `None` when it is not a one-field edit
    /// (structure, saves, moves, multi-part changes): those end a run and
    /// never start one.
    pub(super) fn run_field(&self) -> Option<RunField> {
        match self {
            Self::RuleMatch { rule_id, field, .. } => {
                Some((Some(*rule_id), format!("match/{field:?}")))
            }
            Self::Respond {
                rule_id,
                before,
                after,
            } => single_change(&[
                ("text", before.text() != after.text()),
                ("file", before.file_path() != after.file_path()),
                ("status", before.status() != after.status()),
                (
                    "delay",
                    before.delay_milliseconds() != after.delay_milliseconds(),
                ),
            ])
            .map(|part| (Some(*rule_id), format!("respond/{part}"))),
            Self::RootSetting { before, after } => {
                (before.key() == after.key()).then(|| (None, format!("root/{:?}", before.key())))
            }
            Self::RulePrototype {
                rule_id,
                before,
                after,
            } => single_change(&[
                ("weight", before.weight != after.weight),
                ("priority", before.priority != after.priority),
            ])
            .map(|part| (Some(*rule_id), format!("prototype/{part}"))),
            Self::TracePrototype { before, after } => single_change(&[
                ("enabled", before.enabled != after.enabled),
                ("transport", before.transport != after.transport),
                ("uds_path", before.uds_path != after.uds_path),
                ("tcp_addr", before.tcp_addr != after.tcp_addr),
                ("queue_size", before.queue_size != after.queue_size),
            ])
            .map(|part| (None, format!("trace/{part}"))),
            Self::HeaderUpdate {
                current_id,
                before,
                after,
            } => single_change(&[
                ("name", before.name() != after.name()),
                ("op", before.op() != after.op()),
                ("value", before.expected() != after.expected()),
            ])
            .map(|part| (Some(*current_id), format!("header/{part}"))),
            Self::BodyUpdate {
                current_id,
                before,
                after,
            } => single_change(&[
                ("path", before.path() != after.path()),
                ("op", before.op() != after.op()),
                ("value", before.expected() != after.expected()),
            ])
            .map(|part| (Some(*current_id), format!("body/{part}"))),
            _ => None,
        }
    }

    /// Extend this entry with the next one when both are the same field of
    /// the same node **and** the next starts where this one ended. The merged
    /// entry keeps this entry's before-value and takes the next one's
    /// after-value. Returns whether it merged; if not, nothing changed.
    pub(super) fn try_extend(&mut self, next: &HistoryEntry) -> bool {
        match (self.run_field(), next.run_field()) {
            (Some(ours), Some(theirs)) if ours == theirs => {}
            _ => return false,
        }
        match (self, next) {
            (
                Self::RuleMatch { after, .. },
                Self::RuleMatch {
                    before: next_before,
                    after: next_after,
                    ..
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::Respond { after, .. },
                Self::Respond {
                    before: next_before,
                    after: next_after,
                    ..
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::RootSetting { after, .. },
                Self::RootSetting {
                    before: next_before,
                    after: next_after,
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::RulePrototype { after, .. },
                Self::RulePrototype {
                    before: next_before,
                    after: next_after,
                    ..
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::TracePrototype { after, .. },
                Self::TracePrototype {
                    before: next_before,
                    after: next_after,
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::HeaderUpdate { after, .. },
                Self::HeaderUpdate {
                    before: next_before,
                    after: next_after,
                    ..
                },
            ) if after == next_before => *after = next_after.clone(),
            (
                Self::BodyUpdate { after, .. },
                Self::BodyUpdate {
                    before: next_before,
                    after: next_after,
                    ..
                },
            ) if after == next_before => *after = next_after.clone(),
            _ => return false,
        }
        true
    }

    /// A run that ended where it began changed nothing; its entry would be an
    /// Undo that does nothing, so it is dropped rather than kept.
    pub(super) fn is_net_zero(&self) -> bool {
        match self {
            Self::RuleMatch { before, after, .. } => before == after,
            Self::Respond { before, after, .. } => before == after,
            Self::RootSetting { before, after } => before == after,
            Self::RulePrototype { before, after, .. } => before == after,
            Self::TracePrototype { before, after } => before == after,
            Self::HeaderUpdate { before, after, .. } => before == after,
            Self::BodyUpdate { before, after, .. } => before == after,
            _ => false,
        }
    }
}
