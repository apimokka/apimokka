//! Friendly, developer-technical error model (RFC MK-039).
//!
//! Fallible work (save, helper start, trace connection) returns a
//! `FriendlyProblem` instead of a raw error string. The content is in the
//! developer register: it names the real cause (e.g. `EADDRINUSE`, file
//! permissions) and the concrete fix. The form is calm and actionable; the
//! content stays technically accurate.
//!
//! Lives in the model crate so it has no UI dependency — the GUI renders it,
//! the (eventual) engine integration produces it.

/// What the recovery button on a problem does (task 074, D-54).
///
/// The target belongs to the problem, not to whoever handles the button: a
/// *Retry* must never open Settings. One variant per label the design names
/// (MK-039 §2); a producer that needs another action adds a variant here, and
/// the compiler then names every place that has to decide what it means. The
/// words on the button are the application's, from the locale tables
/// (`Key::ErrorActionRetry`, `Key::ErrorActionOpenSettings`), so the model
/// stays free of any language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    /// Try the failed operation again (here: the save).
    Retry,
    /// Go to Settings, where the cause can be changed.
    OpenSettings,
}

/// A user-facing problem with a clear cause and next step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendlyProblem {
    /// One short line: what happened.
    pub title: String,
    /// One or two lines: why, and what to do about it. Plain; always shown.
    pub detail: String,
    /// Technical detail (errno, raw message). Shown inline in Expert mode,
    /// collapsed behind "Show details" in Guided mode. (RFC MK-040)
    pub technical_detail: Option<String>,
    /// The recovery button this problem offers, if any.
    ///
    /// **This is an integration surface, not dead code (D-54).** The
    /// constructors below (`port_in_use`, `save_failed`, `helper_failed`,
    /// `trace_disconnected`) describe conditions this application cannot
    /// produce by design: it runs no server, writes no file and connects to
    /// no trace transport. Their producers arrive with production integration
    /// (R2). Until then only tests construct them, on purpose; deleting them
    /// would mean rebuilding them at integration, and leaving them
    /// unexplained invites the same defect to be filed again. See MK-039 §2.
    pub action: Option<RecoveryAction>,
}

impl FriendlyProblem {
    pub fn new(
        title: impl Into<String>,
        detail: impl Into<String>,
        action: Option<RecoveryAction>,
    ) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
            technical_detail: None,
            action,
        }
    }

    /// Attach a technical detail line (errno, raw error text).
    pub fn with_technical(mut self, detail: impl Into<String>) -> Self {
        self.technical_detail = Some(detail.into());
        self
    }

    /// Listener port already bound by another process.
    pub fn port_in_use(port: u16) -> Self {
        Self::new(
            format!("Port {port} is already in use"),
            "Another process is using this port. Stop it, or change the \
             listener port in Settings.",
            Some(RecoveryAction::OpenSettings),
        )
        .with_technical(format!("bind {port}: address already in use (EADDRINUSE)"))
    }

    /// Could not persist a rule set / config file.
    pub fn save_failed() -> Self {
        Self::new(
            "Save failed",
            "Could not write the file. Check write permissions or choose \
             another path, then retry.",
            Some(RecoveryAction::Retry),
        )
        .with_technical("io::ErrorKind::PermissionDenied")
    }

    /// The mock server process failed to start for a non-port reason.
    pub fn helper_failed(reason: &str) -> Self {
        Self::new(
            "The server could not start",
            "Check the listener and TLS settings, then try again.",
            Some(RecoveryAction::OpenSettings),
        )
        .with_technical(reason.to_string())
    }

    /// Trace channel dropped (socket closed / server stopped).
    pub fn trace_disconnected() -> Self {
        Self::new(
            "Trace stream disconnected",
            "The live request feed stopped (the server may have stopped). \
             Restart the server to resume it.",
            None,
        )
        .with_technical("trace socket closed: broken pipe")
    }
}

#[cfg(test)]
#[path = "friendly_error/tests.rs"]
mod tests;
