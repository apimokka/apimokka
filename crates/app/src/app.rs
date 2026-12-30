//! Central app state and update (MK-021, MK-035).
//!
//! Boundary decision: split — beyond the draft-editing domains already
//! extracted to `app/drafts.rs`, the residual `impl App` block still holds
//! several distinguishable groups that mirror the shape of domains already
//! pulled out elsewhere: undo/redo history and its draft-resynchronization,
//! archiving, and the save/workspace-open-close-create lifecycle.
//! `update()` itself (~968 lines of `Message` dispatch) is a single
//! function and not decomposable the same way. This extraction is beyond
//! RFC MK-057's mandated scope (which named only the draft-editing
//! extraction for this file) and is recorded here as a follow-up rather
//! than executed in this task.

use apimokka_i18n::{Key, Locale};
use apimokka_model::workspace_port::{
    FieldErrorKind, map_response, map_root_setting, map_rule_match, parse_rule_set_path,
};
use apimokka_model::{
    CollectionEdit, ConditionEdit, EditIntent, EditOutcome, EditTransaction, FieldError, NodeId,
    ResponseMode, RuleEditPayload, RuleSetId, WorkspaceEditValue, WorkspaceNodeKind,
    WorkspaceRootKey, mock,
};
use iced::{Element, Subscription, Theme};

use crate::match_test::{TestRequest, TestRuleResult};
use crate::message::{ConfirmAction, Message};
use crate::screens;
use crate::selection::{DrawerMode, RouteSelection, RouteTarget, WorkspaceTab};
use crate::shell;
use crate::shell::top_bar::ServerState;

mod workspace_session;
pub use workspace_session::{ConditionFamily, DraftBinding, WorkspaceSession};
pub(crate) use workspace_session::{PerRuleNumber, Unapplied, UnappliedField};
mod global_save;
pub use global_save::{
    FallbackSaveError, FallbackSaveFailure, FallbackSaveReport, FallbackSkipReason,
    GlobalSaveCompletion, GlobalSaveReport, ProgressTrust, SaveIntegrity, WorkspaceSaveProgress,
    WorkspaceSaveReport,
};
mod runtime;
use runtime::SessionGeneration;
pub use runtime::{RuntimeAction, RuntimeInFlight, RuntimeRequestToken};
use workspace_session::RulePrototype;
mod drafts;
mod history_run;
mod rejection_text;
mod unapplied_text;

// ── Theme choice ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    Light,
    Dark,
    HighContrastLight,
    HighContrastDark,
}

impl ThemeChoice {
    /// MK-050: cycle Light → Dark → HC Light → HC Dark → Light.
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::HighContrastLight,
            Self::HighContrastLight => Self::HighContrastDark,
            Self::HighContrastDark => Self::Light,
        }
    }

    /// The snora Design token preset for this choice (MK-050).
    pub fn tokens(self) -> snora::design::Tokens {
        match self {
            Self::Light => snora::design::Tokens::light(),
            Self::Dark => snora::design::Tokens::dark(),
            Self::HighContrastLight => snora::design::Tokens::high_contrast_light(),
            Self::HighContrastDark => snora::design::Tokens::high_contrast_dark(),
        }
    }

    /// The iced Theme for this choice. Derived from the same snora Design
    /// tokens as `tokens()` via `snora::design::theme`, so stock iced
    /// widgets (`text_input`, `pick_list`, `scrollable`, the window
    /// background) follow the same palette as snora's own primitives in
    /// all four presets (RFC MK-058 phase 2) — previously only the two
    /// high-contrast presets were token-derived; Light and Dark drew stock
    /// widgets from iced's own built-in palette, a second, inconsistent
    /// source.
    pub fn iced(self) -> Theme {
        snora::design::theme(&self.tokens())
    }

    /// Whether this is a dark-family theme (for glyph/contrast decisions).
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::HighContrastDark)
    }

    #[allow(dead_code)]
    pub fn glyph(self) -> &'static str {
        if self.is_dark() { "☀" } else { "☾" }
    }

    /// i18n label key for the theme picker (MK-050).
    pub fn label_key(self) -> apimokka_i18n::Key {
        use apimokka_i18n::Key;
        match self {
            Self::Light => Key::ThemeLight,
            Self::Dark => Key::ThemeDark,
            Self::HighContrastLight => Key::ThemeHighContrastLight,
            Self::HighContrastDark => Key::ThemeHighContrastDark,
        }
    }

    pub fn all() -> [ThemeChoice; 4] {
        [
            Self::Light,
            Self::Dark,
            Self::HighContrastLight,
            Self::HighContrastDark,
        ]
    }
}

// ── Outer view ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppView {
    #[default]
    Welcome,
    Dashboard,
    Wizard,
    Workspace,
}

// ── Wizard state ──────────────────────────────────────────────────────────────

// ── MK-048: Wizard starter options ───────────────────────────────────────────

/// Which starter content to generate when the wizard creates a workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WizardStarter {
    /// No rules, no rule sets — start completely empty.
    Empty,
    /// One rule set with a single `GET /health → 200 OK` rule.
    #[default]
    Minimal,
    /// The full shop-API mock (two rule sets, weighted/priority strategies,
    /// fallback files, middleware — useful for exploring all features).
    ShopApi,
}

// ── Wizard ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct WizardState {
    pub name: String,
    pub folder: String,
    pub host: String,
    pub port: String,
    pub tls: bool,
    pub starter: WizardStarter,
    pub section_open: [bool; 2],
    /// D-47: why the port was refused, as the key of the sentence the save
    /// report speaks for that field. Set by a refused Create, cleared by the
    /// next keystroke in the port field. A `Key`, not text, so the line
    /// follows the locale.
    pub port_problem: Option<Key>,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
            name: String::new(),
            folder: String::new(),
            host: "127.0.0.1".into(),
            port: "8080".into(),
            tls: false,
            starter: WizardStarter::Minimal,
            section_open: [false; 2],
            port_problem: None,
        }
    }
}

// ── Overlay states ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct CommandPaletteState {
    pub open: bool,
    pub query: String,
    /// Task 014 §3 (MK-033 line 120): keyboard selection, indexed into the
    /// *filtered* list `palette_commands::filtered_indices` produces for the
    /// current `query` — not the full table. `None` = nothing selected.
    pub selected: Option<usize>,
}

/// Every surface that can sit on top of the normal screen at once, in the
/// one fixed precedence `App::topmost_overlay` computes — see that
/// method's own doc comment for the full reasoning (task 034 / D-22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overlay {
    ModePicker,
    ConfirmDialog,
    CommandPalette,
    TestRule,
    PathAssistant,
    WorkspaceMenu,
    Drawer,
}

impl Overlay {
    /// Task 089 (D-75, D-85): the overlays that belong to the workspace screen
    /// — each is drawn only inside `AppView::Workspace` (`shell::view::view`),
    /// so each must be closed when `view` leaves it. The confirm dialog is
    /// not here: it is raised over the Dashboard and the Wizard too, and the
    /// mode picker precedes every screen.
    ///
    /// Adding a variant to `Overlay` does not compile until the matches in
    /// `App::overlay_is_open` and `App::close_workspace_overlay` name it, and
    /// the task-089 test's own opener table does the same: a new overlay is
    /// either listed here and closed, or says in those matches why it is not.
    pub(crate) const WORKSPACE_SCOPED: [Overlay; 5] = [
        Overlay::CommandPalette,
        Overlay::TestRule,
        Overlay::PathAssistant,
        Overlay::WorkspaceMenu,
        Overlay::Drawer,
    ];
}

#[derive(Debug, Clone)]
pub struct ConfirmDialogState {
    pub action: ConfirmAction,
    pub title: Key,
    pub body: Key,
    /// The region/cursor the screen held the instant `ConfirmRequest`
    /// opened this dialog — restored on both `ConfirmCancel` and
    /// `ConfirmProceed` (task 034, review answer 2). A dialog is not a
    /// screen transition: the screen underneath never went anywhere, so
    /// unlike every other transition in this model, losing the cursor here
    /// has nothing to derive a fresh one *from* — `focus_adjacent_region`'s
    /// `None` branch would just re-enter at the tab bar. Safe even if
    /// `Proceed` invalidated what is named: `valid_focused_region` re-derives
    /// and `reclamp_identity_cursor` runs after every message, so a stale
    /// restore simply does not survive the next keystroke.
    pub restore_region: Option<crate::regions::Region>,
    pub restore_cursor: Option<crate::regions::Cursor>,
}

#[derive(Debug, Clone, Default)]
pub struct TestRuleState {
    pub open: bool,
    pub method: String,
    pub url_path: String,
    pub headers_text: String,
    pub body: String,
    pub result: Option<TestRuleResult>,
}

#[derive(Debug, Clone, Default)]
pub struct PathAssistantState {
    pub open: bool,
    pub target_index: usize,
    pub json_input: String,
    pub selected_path: String,
}

// ── MK-039: undo entry for reversible actions ─────────────────────────────────

// ── MK-045: typed undo/redo command log ───────────────────────────────────────

pub const UNDO_STACK_DEPTH: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleMatchDraftField {
    UrlPath,
    UrlPathOp,
    Method,
}

/// A reversible operation. Pushed to undo_stack before each edit; applied
/// in reverse on undo; pushed to redo_stack so redo re-applies it.
#[derive(Debug, Clone)]
pub enum HistoryEntry {
    /// A rule was moved between exact presentation indices.
    MoveRule {
        rule_id: apimokka_model::NodeId,
        before_index: usize,
        after_index: usize,
    },
    RuleMatch {
        rule_id: NodeId,
        field: RuleMatchDraftField,
        before: apimokka_model::RuleMatch,
        after: apimokka_model::RuleMatch,
    },
    Respond {
        rule_id: NodeId,
        before: apimokka_model::RespondDefinition,
        after: apimokka_model::RespondDefinition,
    },
    RootSetting {
        before: apimokka_model::RootSettingEdit,
        after: apimokka_model::RootSettingEdit,
    },
    RulePrototype {
        rule_id: NodeId,
        before: workspace_session::RulePrototype,
        after: workspace_session::RulePrototype,
    },
    TracePrototype {
        before: workspace_session::TracePrototypeSettings,
        after: workspace_session::TracePrototypeSettings,
    },
    HeaderAdd {
        rule_id: NodeId,
        key: apimokka_model::SemanticCreationKey,
        condition: apimokka_model::HeaderCondition,
        current_id: NodeId,
    },
    HeaderUpdate {
        current_id: NodeId,
        before: apimokka_model::HeaderCondition,
        after: apimokka_model::HeaderCondition,
    },
    HeaderRemove {
        rule_id: NodeId,
        index: usize,
        key: apimokka_model::SemanticCreationKey,
        condition: apimokka_model::HeaderCondition,
        current_id: NodeId,
    },
    HeadersClear {
        rule_id: NodeId,
        entries: Vec<(
            usize,
            apimokka_model::SemanticCreationKey,
            apimokka_model::HeaderCondition,
            NodeId,
        )>,
    },
    BodyAdd {
        rule_id: NodeId,
        key: apimokka_model::SemanticCreationKey,
        condition: apimokka_model::BodyCondition,
        current_id: NodeId,
    },
    BodyUpdate {
        current_id: NodeId,
        before: apimokka_model::BodyCondition,
        after: apimokka_model::BodyCondition,
    },
    BodyRemove {
        rule_id: NodeId,
        index: usize,
        key: apimokka_model::SemanticCreationKey,
        condition: apimokka_model::BodyCondition,
        current_id: NodeId,
    },
    BodiesClear {
        rule_id: NodeId,
        entries: Vec<(
            usize,
            apimokka_model::SemanticCreationKey,
            apimokka_model::BodyCondition,
            NodeId,
        )>,
    },
    AddedSubtree {
        archive: apimokka_model::ArchivedSubtree,
        current_root: NodeId,
        bindings: Vec<(NodeId, NodeId)>,
        prototypes: Vec<(NodeId, workspace_session::RulePrototype)>,
    },
    RemovedSubtree {
        archive: apimokka_model::ArchivedSubtree,
        current_root: NodeId,
        bindings: Vec<(NodeId, NodeId)>,
        prototypes: Vec<(NodeId, workspace_session::RulePrototype)>,
    },
    /// MK-063: one save of fallback files, as wide as the action: one file for
    /// a per-file save, the files it wrote for a global one. Undo restores
    /// `saved` and its status and leaves every draft alone; redo re-commits
    /// the `*_after` values recorded here, never the draft.
    FallbackSave { files: Vec<FallbackCommit> },
}

/// What one save changed in one fallback file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FallbackCommit {
    pub path: String,
    pub content_before: String,
    pub status_before: String,
    pub content_after: String,
    pub status_after: String,
}

impl HistoryEntry {
    /// The banner sentence: `banner_key`'s template with the entry's own
    /// name or count put in. The wording lives in the locale tables only.
    pub fn banner_text(&self, t: impl Fn(apimokka_i18n::Key) -> String) -> String {
        let template = t(self.banner_key());
        match self {
            Self::FallbackSave { files } => match files.as_slice() {
                [only] => {
                    let name = only.path.rsplit('/').next().unwrap_or(&only.path);
                    template.replace("{name}", name)
                }
                many => template.replace("{count}", &many.len().to_string()),
            },
            _ => template,
        }
    }

    pub fn banner_key(&self) -> apimokka_i18n::Key {
        use apimokka_i18n::Key;
        use apimokka_model::RestorePlacement;
        // D-28: the label names the edit Undo will reverse. No wildcard arm —
        // a new variant cannot be added without choosing its sentence.
        match self {
            Self::MoveRule { .. } => Key::UndoRuleMoved,
            Self::RuleMatch { field, .. } => match field {
                RuleMatchDraftField::UrlPath | RuleMatchDraftField::UrlPathOp => {
                    Key::UndoUrlPathEdited
                }
                RuleMatchDraftField::Method => Key::UndoMethodChanged,
            },
            Self::Respond { .. } => Key::UndoResponseChanged,
            // Both are edited on the Settings screen.
            Self::RootSetting { .. } | Self::TracePrototype { .. } => Key::UndoSettingChanged,
            Self::RulePrototype { before, after, .. } => {
                if before.weight != after.weight {
                    Key::UndoWeightChanged
                } else {
                    Key::UndoPriorityChanged
                }
            }
            Self::HeaderAdd { .. } => Key::UndoHeaderAdded,
            Self::HeaderUpdate { .. } => Key::UndoHeaderChanged,
            Self::HeaderRemove { .. } => Key::UndoHeaderDeleted,
            Self::HeadersClear { .. } => Key::UndoHeadersCleared,
            Self::BodyAdd { .. } => Key::UndoBodyAdded,
            Self::BodyUpdate { .. } => Key::UndoBodyChanged,
            Self::BodyRemove { .. } => Key::UndoBodyDeleted,
            Self::BodiesClear { .. } => Key::UndoBodiesCleared,
            // A subtree is one rule or a whole rule set.
            Self::AddedSubtree { archive, .. } => match archive.placement() {
                RestorePlacement::Rule { .. } => Key::UndoRuleAdded,
                RestorePlacement::RuleSetRoot { .. } => Key::UndoRuleSetAdded,
            },
            Self::RemovedSubtree { archive, .. } => match archive.placement() {
                RestorePlacement::Rule { .. } => Key::UndoRuleDeleted,
                RestorePlacement::RuleSetRoot { .. } => Key::UndoRuleSetDeleted,
            },
            Self::FallbackSave { files } => match files.len() {
                1 => Key::UndoFallbackSavedOne,
                _ => Key::UndoFallbackSavedMany,
            },
        }
    }
}

// ── App ───────────────────────────────────────────────────────────────────────

pub struct App {
    pub view: AppView,
    pub locale: Locale,
    pub theme_choice: ThemeChoice,

    pub wizard: WizardState,
    pub dash_search: String,
    /// The Dashboard workspaces the user has pinned (task 080, D-72). Seeded
    /// from the fixture's `pinned` flags and flipped by `DashPinToggle`.
    /// Session-scoped on purpose: this application has no storage, so a pin
    /// does not outlive the session — the same boundary as the fallback maps
    /// (D-63) and the trace flag.
    pub pinned_workspaces: std::collections::BTreeSet<String>,

    pub tab: WorkspaceTab,
    /// Transitional field name retained for screen/test compatibility. The
    /// value is the complete MK-053 session, not a mutable render snapshot.
    pub snapshot: Option<WorkspaceSession>,
    pub selection: RouteSelection,
    pub server_state: ServerState,
    pub runtime_in_flight: Option<RuntimeInFlight>,
    runtime_auto_complete: bool,
    next_session_generation: u64,

    pub dirty_count: usize,
    pub last_save_report: Option<GlobalSaveReport>,

    pub trace: Vec<apimokka_model::MatchTraceEvent>,
    pub selected_trace: Option<u64>,
    /// Whether the person pressed Pause on the Trace screen (task 077, D-69).
    ///
    /// **This flag holds nothing back, and that is on purpose.** The
    /// application receives no live events yet — `mock::sample_trace_events()`
    /// is a fixed list — so there is no stream to pause. It is read only
    /// through [`App::trace_is_paused`], for the Pause button's caption and
    /// the "paused" note on the Trace screen; **no list, filter, detail panel
    /// or counter consults it** (a test pins that). The live stream arrives
    /// with integration (R2), and Pause gets its meaning then. Until then it is
    /// neither a defect to fix nor a control to delete.
    ///
    /// With recording off there is nothing to pause either, so the button is
    /// disabled and this flag is ignored (`trace_is_paused`).
    pub trace_paused: bool,
    /// Live filter string for the trace event list. Empty = show all. (MK-042)
    pub trace_filter: String,

    pub workspace_menu_open: bool,
    pub command_palette: CommandPaletteState,
    pub confirm_dialog: Option<ConfirmDialogState>,
    pub test_rule: TestRuleState,
    pub path_assistant: PathAssistantState,
    pub drawer: Option<DrawerMode>,

    // ── Sidebar collapse/accordion state ─────────────────────────────────
    /// Which rule set is currently expanded (accordion: only one at a time).
    pub rule_set_open: Option<apimokka_model::RuleSetId>,
    /// Whether the "Fallback files" section is expanded in the sidebar.
    pub fallback_section_open: bool,
    /// Whether the "Middleware scripts" section is expanded in the sidebar.
    pub middleware_section_open: bool,

    // ── Fallback file editor state (MK-038 two-buffer lifecycle) ──────────
    //
    // These four maps are the session's own storage for a surface the
    // workspace port cannot express (D-63). `EditIntent` has no fallback
    // variant and `FileNodeView` carries no body, so a fallback file's content
    // AND its status exist only here, and "saved" means "committed to the
    // session's saved state" — the same thing it means everywhere else in this
    // application. Content and status are deliberately symmetric: both have a
    // draft and a saved side, both feed `is_fallback_dirty`, `fallback_commit`
    // (with `status_before` for undo), `discard_all_changes` and the global
    // save's fallback leg. Production (R2) must carry both together or not at
    // all; see MK-053 §7 and MK-063.
    /// Saved baseline per file path — what is "on disk" (see the note above:
    /// in this application, the session's saved state).
    pub fallback_saved: std::collections::HashMap<String, String>,
    /// Draft editor buffers per file path; created lazily on first open.
    /// `text_editor::Content` is stateful (rope) and intentionally not Clone.
    pub fallback_drafts: std::collections::HashMap<String, iced::widget::text_editor::Content>,
    /// Saved status code per file path (default "200 OK"). App-side, with
    /// `fallback_saved` — D-63.
    pub fallback_status_saved: std::collections::HashMap<String, String>,
    /// Draft status code per file path. App-side, with `fallback_drafts` —
    /// D-63.
    pub fallback_status_draft: std::collections::HashMap<String, String>,

    // ── MK-039: friendly feedback state ───────────────────────────────────
    /// A friendly error banner currently shown (None = no error).
    pub last_problem: Option<apimokka_model::FriendlyProblem>,
    pub transient_problem_kind: Option<TransientProblemKind>,
    transient_problem_operation: Option<TransientOperation>,
    pub show_problem_details: bool,
    pub audience_mode: Option<apimokka_model::AudienceMode>,
    /// Task 027 (MK-023 slice 2): the screen region currently holding the
    /// keyboard cursor, or `None` if the user has not yet pressed `Tab` or
    /// an arrow key since the current screen became reachable. Replaces
    /// task 014's `mode_picker_selected`, which this generalises — see
    /// `regions::Region`. Not trusted across a screen change without
    /// `valid_focused_region` re-checking it against
    /// `Region::order_for(self)`: no message here enumerates every
    /// transition that could make a screen's regions change.
    pub focused_region: Option<crate::regions::Region>,
    /// The cursor's position within `focused_region`'s current item list.
    /// `None` exactly when `focused_region` is `None` or that region is
    /// empty. Task 028 (MK-023 slice 3): an index for every region except
    /// `DashboardWorkspaces`, which stores the workspace's identity instead
    /// — see `regions::Cursor`.
    pub region_cursor: Option<crate::regions::Cursor>,
    // ── MK-041 layout density toggles ─────────────────────────────────────
    pub rule_when_more: bool,
    pub settings_advanced_more: bool,
    pub rule_set_config_more: bool,
    /// Transient success / info notice.
    pub notice: Option<String>,
    /// D-41: the undo banner's ✕ was pressed. Hides that banner until the
    /// next entry reaches the undo stack; the history itself is untouched.
    pub undo_banner_dismissed: bool,
    /// Task 073: the redo banner's ✕ was pressed. Hides that banner until the
    /// next undo puts something on the redo stack; the stack itself is untouched.
    pub redo_banner_dismissed: bool,
    /// MK-064 §4b: the notice standing now is a save outcome that names the
    /// field a standing rejection is about, so it takes that rejection's
    /// place (one statement per subject). It is only read while `notice` is
    /// set: when the notice goes, the rejection, still true, is back.
    pub notice_replaces_rejection: bool,
}

enum DiagnosticNavigation {
    RuleSet(RuleSetId),
    Rule {
        id: NodeId,
        parent: RuleSetId,
    },
    Condition {
        id: NodeId,
        rule: NodeId,
        parent: RuleSetId,
        family: ConditionFamily,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransientProblemKind {
    Operation,
    Save,
    Runtime,
    Admission,
    PostCommitContract,
    NonAdoptingReadContract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TransientOperation {
    Root(WorkspaceRootKey),
    /// One per rule: `map_rule_match` reads URL path, operator and method
    /// together, so a rejection belongs to the group, not to a field of it.
    RuleMatch {
        rule_id: NodeId,
    },
    /// One per rule, for the same reason: `map_response` reads all five.
    Respond {
        rule_id: NodeId,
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
}

impl App {
    pub fn new() -> (Self, iced::Task<Message>) {
        // MK-046: no snapshot on first launch — Welcome screen shows first.
        let snapshot: Option<WorkspaceSession> = None;
        let sel = RouteSelection::default();
        let initial_rule_set_open = None;

        let app = Self {
            view: AppView::Welcome, // MK-046: start at Welcome, not Workspace
            locale: Locale::En,
            theme_choice: ThemeChoice::Light,
            wizard: WizardState::default(),
            dash_search: String::new(),
            pinned_workspaces: apimokka_model::mock::recent_workspaces()
                .into_iter()
                .filter(|ws| ws.pinned)
                .map(|ws| ws.name)
                .collect(),
            tab: WorkspaceTab::Routes,
            snapshot,
            selection: sel,
            server_state: ServerState::Running,
            runtime_in_flight: None,
            runtime_auto_complete: true,
            next_session_generation: 1,
            dirty_count: 0,
            last_save_report: None,
            trace: mock::sample_trace_events(),
            selected_trace: None,
            trace_paused: false,
            trace_filter: String::new(),
            workspace_menu_open: false,
            command_palette: CommandPaletteState::default(),
            confirm_dialog: None,
            test_rule: TestRuleState::default(),
            path_assistant: PathAssistantState::default(),
            drawer: None,
            // Accordion: first rule set open by default (last added = first in list)
            rule_set_open: initial_rule_set_open,
            fallback_section_open: false,
            middleware_section_open: false,
            fallback_saved: std::collections::HashMap::new(),
            fallback_drafts: std::collections::HashMap::new(),
            fallback_status_saved: std::collections::HashMap::new(),
            fallback_status_draft: std::collections::HashMap::new(),
            last_problem: None,
            transient_problem_kind: None,
            transient_problem_operation: None,
            show_problem_details: false,
            audience_mode: None, // None → first-run picker shown
            focused_region: None,
            region_cursor: None,
            rule_when_more: false,
            settings_advanced_more: false,
            rule_set_config_more: false,
            notice: None,
            notice_replaces_rejection: false,
            undo_banner_dismissed: false,
            redo_banner_dismissed: false,
        };
        (app, iced::Task::none())
    }

    pub fn title(&self) -> String {
        match &self.snapshot {
            Some(s) => format!("{} — apimokka", s.identity.name),
            None => "apimokka".into(),
        }
    }

    pub fn theme(&self) -> Theme {
        self.theme_choice.iced()
    }

    pub fn t(&self, key: Key) -> &'static str {
        self.locale.t(key)
    }

    /// MK-040: whether explanatory scaffolding (expanded hints, plain glosses)
    /// should render inline. True only in Guided mode. Defaults to false until
    /// the first-run picker is answered (the picker covers the window anyway).
    pub fn shows_scaffolding(&self) -> bool {
        matches!(
            self.audience_mode,
            Some(apimokka_model::AudienceMode::Guided)
        )
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Update
    // ─────────────────────────────────────────────────────────────────────────

    /// Task 029: wraps the reducer with `reclamp_identity_cursor`, which must
    /// run after *every* message — including ones an early `return` inside
    /// the reducer skips past — so the wrapper, not the reducer body, is
    /// where it is guaranteed to happen. `update_reducer`'s own internal
    /// `self.update(...)` re-dispatches (confirm/revert chains, mostly) each
    /// pass back through here too; reclamping more than once per outer call
    /// is harmless; it is a no-op once the cursor is already valid.
    pub fn update(&mut self, msg: Message) {
        self.update_reducer(msg);
        // Task 089: after EVERY message, in the one place all of them pass
        // through, so a message that leaves the workspace (today the menu's
        // two exits; tomorrow any other) cannot forget it.
        self.enforce_overlay_scope();
        self.reclamp_identity_cursor();
    }

    /// Task 089 (D-75, D-85): an overlay belongs to the screen it was opened
    /// over. When `view` is not `Workspace`, no workspace-scoped overlay is
    /// open — they would otherwise wait, invisible (`topmost_overlay` is
    /// `None` off the workspace), and reappear over the next workspace.
    fn enforce_overlay_scope(&mut self) {
        if self.view == AppView::Workspace {
            return;
        }
        for overlay in Overlay::WORKSPACE_SCOPED {
            self.close_workspace_overlay(overlay);
        }
    }

    /// Closes one workspace-scoped overlay (and the state that only lives while
    /// it is open). No wildcard arm. The two that are not workspace-scoped
    /// are named and left alone, with the reason.
    fn close_workspace_overlay(&mut self, overlay: Overlay) {
        match overlay {
            // Raised over the Dashboard and the Wizard as well; closed by its
            // own two messages, never by a screen change.
            Overlay::ConfirmDialog => {}
            // Not a screen's overlay: it is the state before any screen.
            Overlay::ModePicker => {}
            Overlay::CommandPalette => {
                self.command_palette.open = false;
                self.command_palette.query = String::new();
                self.command_palette.selected = None;
            }
            Overlay::TestRule => self.test_rule.open = false,
            Overlay::PathAssistant => self.path_assistant.open = false,
            Overlay::WorkspaceMenu => self.workspace_menu_open = false,
            Overlay::Drawer => self.drawer = None,
        }
    }

    fn update_reducer(&mut self, msg: Message) {
        if self
            .snapshot
            .as_ref()
            .is_some_and(|session| session.faulted)
            && is_workspace_mutation(&msg)
        {
            self.enter_session_fault_if_any();
            return;
        }
        match msg {
            Message::Noop => {}

            // Sidebar section toggles
            Message::ToggleFallbackSection => {
                self.fallback_section_open = !self.fallback_section_open;
            }
            Message::ToggleMiddlewareSection => {
                self.middleware_section_open = !self.middleware_section_open;
            }

            // MK-039/045: undo / redo
            Message::UndoLast | Message::Undo => {
                self.apply_undo();
            }
            Message::Redo => {
                self.apply_redo();
            }
            Message::DismissNotice => {
                // The ✕ of both the undo and the success banner: it dismisses
                // the one on screen and nothing under it (D-41). The undo_stack
                // is NOT cleared — ⌘Z still works after the user dismisses the
                // "Deleted rule" banner (MK-049 audit).
                use crate::shell::view::{ActiveBanner, active_banner};
                if matches!(active_banner(self), Some(ActiveBanner::Undo)) {
                    self.undo_banner_dismissed = true;
                } else if matches!(active_banner(self), Some(ActiveBanner::Redo)) {
                    self.redo_banner_dismissed = true;
                } else {
                    self.notice = None;
                    self.notice_replaces_rejection = false;
                }
            }
            Message::DismissProblem => {
                self.clear_transient_problem();
            }
            Message::ProblemAction => {
                // Task 074 (D-54): the target belongs to the problem. The
                // handler used to open Settings whatever the button said.
                let action = self
                    .last_problem
                    .as_ref()
                    .and_then(|problem| problem.action);
                if let Some(action) = action {
                    self.clear_transient_problem();
                    match action {
                        apimokka_model::RecoveryAction::OpenSettings => {
                            self.tab = crate::selection::WorkspaceTab::Settings;
                        }
                        apimokka_model::RecoveryAction::Retry => {
                            // The only producer of a Retry is a failed save
                            // (`FriendlyProblem::save_failed`), so retrying
                            // is saving again.
                            self.update_reducer(Message::Save);
                        }
                    }
                }
            }

            // MK-040: audience modes
            Message::ChooseAudienceMode(mode) => {
                self.audience_mode = Some(mode);
                // Expert shows technical detail inline by default; Guided hides it.
                self.show_problem_details = mode == apimokka_model::AudienceMode::Expert;
                // MK-041: reset density toggles when entering Guided so advanced
                // sections start collapsed (as designed). Expert leaves them as-is
                // since they are not rendered differently in Expert mode.
                if mode == apimokka_model::AudienceMode::Guided {
                    self.rule_when_more = false;
                    self.settings_advanced_more = false;
                    self.rule_set_config_more = false;
                }
            }
            Message::ToggleProblemDetails => {
                self.show_problem_details = !self.show_problem_details;
            }

            Message::ToggleRuleSetConfigMore => {
                self.rule_set_config_more = !self.rule_set_config_more;
            }
            Message::ToggleRuleWhenMore => {
                self.rule_when_more = !self.rule_when_more;
            }

            // MK-043: strategy / weight / priority
            Message::RuleSetSetStrategy(strategy) => {
                self.update_root_setting(
                    WorkspaceRootKey::ServiceStrategy,
                    WorkspaceEditValue::Enum(strategy.label().into()),
                );
            }
            Message::RuleWeightChanged(s) => {
                self.update_per_rule_draft(PerRuleNumber::Weight, s);
            }
            Message::RulePriorityChanged(s) => {
                self.update_per_rule_draft(PerRuleNumber::Priority, s);
            }
            Message::ToggleSettingsAdvancedMore => {
                self.settings_advanced_more = !self.settings_advanced_more;
            }

            // Navigation
            Message::GoWelcome => {
                if self.requires_workspace_confirmation() {
                    self.update(Message::ConfirmRequest(ConfirmAction::LeaveWorkspace));
                } else {
                    self.leave_workspace();
                }
            }
            Message::GoDashboard => {
                self.view = AppView::Dashboard;
            }
            Message::GoWizard => {
                self.wizard = WizardState::default();
                self.view = AppView::Wizard;
            }
            Message::OpenWorkspace(name) => {
                self.workspace_menu_open = false;
                if self.requires_workspace_confirmation() {
                    self.update(Message::ConfirmRequest(ConfirmAction::SwitchWorkspace(
                        name,
                    )));
                } else {
                    self.open_workspace(name);
                }
            }
            Message::SwitchTab(t) => {
                self.tab = t;
            }

            // Locale / theme
            Message::ChangeLocale(l) => {
                self.locale = l;
            }
            Message::ToggleLocale => {
                use apimokka_i18n::Locale;
                self.locale = match self.locale {
                    Locale::En => Locale::Ja,
                    Locale::Ja => Locale::En,
                };
            }
            Message::ToggleTheme => {
                self.theme_choice = self.theme_choice.toggle();
            }
            Message::SetTheme(choice) => {
                self.theme_choice = choice;
            }
            Message::ToggleAudienceMode => {
                use apimokka_model::AudienceMode;
                // Palette-reachable only inside a workspace, which already
                // requires a mode to have been chosen (`Region::order_for`'s
                // own `audience_mode.is_none()` short-circuit) — `Guided` is
                // the fallback only in case that invariant is ever wrong,
                // not an expected path.
                self.audience_mode = Some(match self.audience_mode {
                    Some(AudienceMode::Expert) => AudienceMode::Guided,
                    _ => AudienceMode::Expert,
                });
            }

            // Keyboard
            // Task 034 (D-22): dismisses whichever overlay `topmost_overlay`
            // says is actually on top, rather than a second, hand-written
            // precedence that could drift from `order_for`'s own — the
            // drifted version this replaced had the workspace menu ranked
            // above the palette, so `Escape` closed the menu while the
            // palette sat above it, reachable (review finding F1 #3).
            // `ConfirmCancel`, not a direct `self.confirm_dialog = None`,
            // so `Escape` restores the cursor exactly as `Enter`-on-Cancel
            // already does (review answer 2) — one dismissal path, not two.
            Message::EscapePressed => match self.topmost_overlay() {
                Some(Overlay::ModePicker) | None => {}
                Some(Overlay::ConfirmDialog) => self.update(Message::ConfirmCancel),
                Some(Overlay::CommandPalette) => self.command_palette.open = false,
                Some(Overlay::TestRule) => self.test_rule.open = false,
                Some(Overlay::PathAssistant) => self.path_assistant.open = false,
                Some(Overlay::WorkspaceMenu) => self.workspace_menu_open = false,
                Some(Overlay::Drawer) => self.drawer = None,
            },
            Message::ToggleCommandPalette => {
                // D-4 (found executing M8's capture, 2026-09-05):
                // `screens::command_palette::view` renders in exactly one
                // place, inside `AppView::Workspace` (`shell/view.rs`). Off
                // that view, flipping `open` produced a silent no-op that
                // once looked like a failed keystroke. Task 014 §5 option 2:
                // make the toggle itself inert outside its one rendering
                // location, so the state can no longer go out of sync with
                // what renders.
                if self.audience_mode.is_some() && self.view == AppView::Workspace {
                    self.command_palette.open = !self.command_palette.open;
                    self.command_palette.query = String::new();
                    self.command_palette.selected = None;
                }
            }
            Message::PaletteQuery(q) => {
                self.command_palette.query = q;
                let filtered_len =
                    crate::palette_commands::filtered_indices(self, &self.command_palette.query)
                        .len();
                self.command_palette.selected =
                    clamp_selection(self.command_palette.selected, filtered_len);
            }
            Message::ArrowUp => {
                // Task 035 (review's smaller notes): reads
                // `topmost_overlay()` rather than `self.command_palette.open`
                // directly, same reasoning as `blocks_region_navigation`'s
                // own doc comment — a confirm dialog raised over an open
                // palette must move within its own `Cancel`/`Proceed` pair,
                // not the hidden palette's selection.
                if self.topmost_overlay() == Some(Overlay::CommandPalette) {
                    let filtered_len = crate::palette_commands::filtered_indices(
                        self,
                        &self.command_palette.query,
                    )
                    .len();
                    self.command_palette.selected =
                        move_selection(self.command_palette.selected, filtered_len, -1);
                } else if !self.blocks_region_navigation() {
                    // Task 027 (MK-023 slice 2): the command palette keeps
                    // its own pre-existing selection mechanism, untouched;
                    // every other screen's arrow handling goes through the
                    // general region/cursor model instead of a per-screen
                    // special case. A dialog on top of the screen must not
                    // let an arrow key reach through to it — see
                    // `blocks_region_navigation`.
                    self.move_region_cursor_or_cycle(-1);
                }
            }
            Message::ArrowDown => {
                if self.topmost_overlay() == Some(Overlay::CommandPalette) {
                    let filtered_len = crate::palette_commands::filtered_indices(
                        self,
                        &self.command_palette.query,
                    )
                    .len();
                    self.command_palette.selected =
                        move_selection(self.command_palette.selected, filtered_len, 1);
                } else if !self.blocks_region_navigation() {
                    self.move_region_cursor_or_cycle(1);
                }
            }
            Message::ArrowRight => {
                // Unlike ArrowUp/Down, the palette has no Left/Right
                // behaviour of its own — `blocks_region_navigation` already
                // covers "the palette is open" alongside dialogs and Test
                // Rule, so no separate palette branch is needed here.
                if !self.blocks_region_navigation() {
                    self.sidebar_arrow_right();
                }
            }
            Message::ArrowLeft => {
                if !self.blocks_region_navigation() {
                    self.sidebar_arrow_left();
                }
            }
            // Task 098 (D-92): the scroll is a `Task` (`update_and_dispatch`);
            // there is no state for the reducer to change.
            Message::PageUp | Message::PageDown => {}
            Message::TabPressed => {
                // Task 027: the dialog region (task 026) and the palette
                // keep their own existing mechanisms; `Tab` only moves
                // between the screen's *declared* regions, which neither of
                // those is in this slice.
                if !self.blocks_region_navigation() {
                    self.focus_adjacent_region(1);
                }
            }
            Message::ShiftTabPressed => {
                if !self.blocks_region_navigation() {
                    self.focus_adjacent_region(-1);
                }
            }
            Message::EnterPressed => {
                // Task 026 (D-6, and the Enter-in-dialog defect task 024's
                // audit found): both dialogs get a default action, on the
                // safe side. Test Rule's own default (`Run`) and the
                // confirm dialog's own (`Cancel`) are both reached through
                // the generic region-activation branch below now, not a
                // special case here — Test Rule's entry position is forced
                // by `Message::TestRuleOpen`/`ReplayAsTestInput` (task 034),
                // the same mechanism `ConfirmRequest` already used for
                // `ConfirmDialog`'s own `Cancel` (task 033).
                //
                // The palette is the one remaining special case, gated on
                // `self.topmost_overlay() == Some(Overlay::CommandPalette)`
                // rather than a separate `confirm_dialog.is_none()` check
                // (task 034, review answer 3): the palette has its own
                // activation mechanism entirely outside the region system
                // (it is not itself a `Region`), so it needs its own
                // branch regardless — but `topmost_overlay`'s own ranking
                // already puts `ConfirmDialog` above `CommandPalette`, so a
                // dialog raised over an open palette (a real sequence —
                // `ConfirmRequest` can fire while it is open) is excluded
                // by the same check that selects the palette branch, not a
                // second one next to it.
                //
                // Re-dispatches the selected row's own `Message`, exactly as
                // clicking it would (`GoWelcome`'s `ConfirmRequest`
                // re-dispatch above is the same idiom). This is why the
                // shared table matters: the message executed here is read
                // from the identical table and filter `view` used to render
                // the row the user is looking at, so the two can never
                // disagree about what "selected" points to.
                if self.topmost_overlay() == Some(Overlay::CommandPalette) {
                    if let Some(pos) = self.command_palette.selected {
                        let filtered = crate::palette_commands::filtered_indices(
                            self,
                            &self.command_palette.query,
                        );
                        if let Some(&table_index) = filtered.get(pos) {
                            let selected_message =
                                (crate::palette_commands::TABLE[table_index].message)();
                            self.update(selected_message);
                        }
                    }
                } else if let Some(region) = self.valid_focused_region()
                    && let Some(cursor) = self.region_cursor.clone()
                    && let Some(message) = region.activation_message(self, &cursor)
                {
                    // Task 027: activates whichever region currently holds
                    // the cursor — the mode picker's card or the tab bar's
                    // tab — read from the same table `view` renders, so
                    // `Enter` can never confirm something other than what is
                    // visibly highlighted (the D-9 lesson, applied here).
                    self.update(message);
                }
            }
            Message::RegionClicked(region) => {
                // D-18: reuses `enter_region` rather than setting
                // `focused_region`/`region_cursor` directly — every
                // text-field region this dispatches for is a one-item
                // region with no `active_index` of its own, so the result
                // is always `Cursor::Index(0)`, but going through the same
                // entry point `Tab` uses means a click and a `Tab` landing
                // on the same region can never disagree about what
                // "entering" it means.
                self.enter_region(region);
            }

            // Workspace menu
            Message::ToggleWorkspaceMenu => {
                // D-7: also reachable as a palette row ("Switch workspace");
                // closing the palette here matches what `AddRuleFromPalette`
                // already does for the same reason -- opening another
                // overlay while the palette stays open stacks the two with
                // a confusing z-order. Also dispatched from the top bar's
                // own button (`shell/top_bar.rs`), where the palette is
                // already closed, so this is a no-op there.
                self.command_palette.open = false;
                self.workspace_menu_open = !self.workspace_menu_open;
            }
            Message::CloseWorkspaceMenu => {
                self.workspace_menu_open = false;
            }

            // Server actions
            Message::StartStopServer => {
                let action = match self.server_state {
                    ServerState::Stopped | ServerState::Error => Some(RuntimeAction::Start),
                    ServerState::Running => Some(RuntimeAction::Stop),
                    ServerState::Starting => None,
                };
                if let Some(action) = action {
                    self.request_runtime(action);
                }
            }
            Message::ReloadConfig => {
                self.request_runtime(RuntimeAction::Reload);
            }
            Message::RestartServer => {
                self.request_runtime(RuntimeAction::Restart);
            }
            Message::RuntimeSucceeded(token) => {
                self.complete_runtime_success(token);
            }
            Message::RuntimeFailed { token, technical } => {
                self.complete_runtime_failure(token, technical);
            }

            // Save
            Message::Save | Message::SaveAll => {
                if self.save_workspace_and_fallbacks() == Some(GlobalSaveCompletion::Complete) {
                    self.present_save_outcome();
                }
            }
            Message::DiscardChanges => {
                self.discard_all_changes();
            }

            // Drawer
            Message::OpenValidationDrawer => {
                // D-7: only reachable in production UI via the palette row
                // today (no other button dispatches this); close it for the
                // same reason `AddRuleFromPalette` does.
                self.command_palette.open = false;
                self.drawer = Some(DrawerMode::Validation);
                if let Some(session) = self.snapshot.as_mut()
                    && !session.faulted
                    && matches!(
                        session.validate(),
                        workspace_session::SessionValidationResult::ContractFault
                    )
                {
                    self.enter_session_fault_if_any();
                }
            }
            Message::OpenSaveDiffDrawer => {
                // D-7: same reasoning as `OpenValidationDrawer` above --
                // only reachable in production UI via the palette row today.
                self.command_palette.open = false;
                self.drawer = Some(DrawerMode::SaveDiff);
            }
            Message::CloseDrawer => {
                self.drawer = None;
            }

            // Dashboard
            Message::DashSearch(q) => {
                self.dash_search = q;
                // Task 028 §3.2's reclamp now happens generically, in
                // `update`'s wrapper (`reclamp_identity_cursor`) after every
                // message — see task 029's generalisation of it.
            }
            Message::DashPinToggle(name) => {
                // Flip: insert reports whether the name was new.
                if !self.pinned_workspaces.insert(name.clone()) {
                    self.pinned_workspaces.remove(&name);
                }
            }

            // Wizard
            Message::WizardSetName(v) => {
                self.wizard.name = v;
            }
            Message::WizardSetStarter(s) => {
                self.wizard.starter = s;
            } // MK-048
            Message::WizardSetFolder(v) => {
                self.wizard.folder = v;
            }
            Message::WizardSetHost(v) => {
                self.wizard.host = v;
            }
            Message::WizardSetPort(v) => {
                self.wizard.port = v;
                self.wizard.port_problem = None;
            }
            Message::WizardSetTls(v) => {
                self.wizard.tls = v;
            }
            Message::WizardToggleSection(i) => {
                if i < 2 {
                    self.wizard.section_open[i] = !self.wizard.section_open[i];
                }
            }
            Message::WizardCreate => {
                // D-47: a refusal comes before the discard prompt — a user
                // must not be asked to discard work for a workspace that
                // will not be made.
                if self.wizard_port_or_refuse().is_none() {
                    return;
                }
                if self.requires_workspace_confirmation() {
                    self.update(Message::ConfirmRequest(ConfirmAction::CreateWorkspace));
                } else {
                    self.create_workspace_from_wizard();
                }
            }
            Message::WizardCancel => {
                self.view = if self.snapshot.is_some() {
                    AppView::Workspace
                } else {
                    AppView::Welcome
                };
            }

            // Selection
            Message::SelectRuleSet(id) => {
                self.selection.select_rule_set(id);
                if let Some(session) = self.snapshot.as_mut() {
                    session.clear_condition_focus_unless_rule(None);
                }
                // Accordion: opening a rule set closes others
                self.rule_set_open = Some(id);
            }
            Message::SelectRule(id) => {
                let parent = self
                    .snapshot
                    .as_ref()
                    .and_then(|snapshot| snapshot.find_rule(id).map(|(rule_set, _)| rule_set.id));
                if let Some(parent) = parent {
                    self.selection.select_rule(id, parent);
                    self.rule_set_open = Some(parent);
                    if let Some(session) = self.snapshot.as_mut() {
                        session.clear_condition_focus_unless_rule(Some(id));
                    }
                }
            }
            Message::SelectFileRoute(s) => {
                // MK-038: opening a file the first time creates its draft
                // from the saved baseline (Untracked → Clean).
                if !self.fallback_drafts.contains_key(&s) {
                    let saved = self.fallback_saved.get(&s).cloned().unwrap_or_default();
                    self.fallback_drafts.insert(
                        s.clone(),
                        iced::widget::text_editor::Content::with_text(&saved),
                    );
                }
                if !self.fallback_status_draft.contains_key(&s) {
                    let saved = self
                        .fallback_status_saved
                        .get(&s)
                        .cloned()
                        .unwrap_or_else(|| "200 OK".into());
                    self.fallback_status_draft.insert(s.clone(), saved);
                }
                self.selection.select_fallback(s);
                if let Some(session) = self.snapshot.as_mut() {
                    session.clear_condition_focus_unless_rule(None);
                }
            }
            Message::SelectScript(s) => {
                self.selection.select_script(s);
                if let Some(session) = self.snapshot.as_mut() {
                    session.clear_condition_focus_unless_rule(None);
                }
            }
            Message::AddRuleSet => {
                let Some(session) = self.snapshot.as_mut() else {
                    return;
                };
                let n = session.rule_sets.len() + 1;
                let path = format!("rules/rule-set-{n}.toml");
                let key = session.creation_key("rule-set");
                let path = match parse_rule_set_path(&path) {
                    Ok(path) => path,
                    Err(error) => {
                        self.present_workspace_problem(
                            Key::ProblemTitleRuleSetCreation,
                            error.to_string(),
                        );
                        return;
                    }
                };
                if let Some(outcome) =
                    self.apply_workspace_intent(EditIntent::AddRuleSet { path, key })
                    && let Some(receipt) = outcome
                        .creations
                        .iter()
                        .find(|receipt| receipt.kind == WorkspaceNodeKind::RuleSet)
                {
                    let id = RuleSetId(receipt.new_id);
                    self.selection.select_rule_set(id);
                    self.rule_set_open = Some(id);
                    if let Some(archive) = self.archive_rule_set(id) {
                        let prototypes = self.subtree_prototypes(&archive);
                        let bindings = subtree_bindings(&archive);
                        self.push_undo(HistoryEntry::AddedSubtree {
                            archive,
                            current_root: id.0,
                            bindings,
                            prototypes,
                        });
                    }
                }
            }
            Message::AddRule(rs_id) => {
                let Some(session) = self.snapshot.as_mut() else {
                    return;
                };
                let Some(insertion_index) = session
                    .rule_sets
                    .iter()
                    .find(|rs| rs.id == rs_id)
                    .map(|rs| rs.rules.len())
                else {
                    return;
                };
                let key = session.creation_key("rule");
                let rule = RuleEditPayload {
                    rule_match: map_rule_match("", None, "").expect("blank rule is valid"),
                    headers: CollectionEdit::Preserve,
                    body: CollectionEdit::Preserve,
                    respond: map_response(ResponseMode::Inline, "", "", "", "")
                        .expect("blank response is valid"),
                };
                if let Some(outcome) = self.apply_workspace_intent(EditIntent::AddRule {
                    parent: rs_id,
                    insertion_index,
                    rule,
                    key,
                }) && let Some(receipt) = outcome
                    .creations
                    .iter()
                    .find(|receipt| receipt.kind == WorkspaceNodeKind::Rule)
                {
                    let new_id = receipt.new_id;
                    self.selection.select_rule(new_id, rs_id);
                    self.rule_set_open = Some(rs_id);
                    if let Some(archive) = self.archive_rule(new_id) {
                        let prototypes = self.subtree_prototypes(&archive);
                        let bindings = subtree_bindings(&archive);
                        self.push_undo(HistoryEntry::AddedSubtree {
                            archive,
                            current_root: new_id,
                            bindings,
                            prototypes,
                        });
                    }
                }
            }
            Message::MoveRuleUp(id) => {
                let index = self
                    .snapshot
                    .as_ref()
                    .and_then(|snapshot| snapshot.find_rule(id))
                    .and_then(|(set, _)| set.rules.iter().position(|rule| rule.id == id));
                if let Some(index) = index.filter(|index| *index > 0)
                    && self
                        .apply_workspace_intent(EditIntent::MoveRule {
                            id,
                            new_index: index - 1,
                        })
                        .is_some()
                {
                    self.push_undo(HistoryEntry::MoveRule {
                        rule_id: id,
                        before_index: index,
                        after_index: index - 1,
                    });
                }
            }
            Message::MoveRuleDown(id) => {
                let target = self
                    .snapshot
                    .as_ref()
                    .and_then(|snapshot| snapshot.find_rule(id))
                    .and_then(|(set, _)| {
                        let index = set.rules.iter().position(|rule| rule.id == id)?;
                        (index + 1 < set.rules.len()).then_some(index + 1)
                    });
                if let Some(new_index) = target
                    && self
                        .apply_workspace_intent(EditIntent::MoveRule { id, new_index })
                        .is_some()
                {
                    self.push_undo(HistoryEntry::MoveRule {
                        rule_id: id,
                        before_index: new_index - 1,
                        after_index: new_index,
                    });
                }
            }
            Message::DeleteRuleSet(id) => {
                self.update(Message::ConfirmRequest(ConfirmAction::DeleteRuleSet(id)));
            }
            Message::DeleteRule(id) => {
                let archive = self.archive_rule(id);
                let prototypes = archive
                    .as_ref()
                    .map(|archive| self.subtree_prototypes(archive))
                    .unwrap_or_default();
                let deleted = self
                    .apply_workspace_intent(EditIntent::DeleteRule { id })
                    .is_some();
                if deleted && let Some(archive) = archive {
                    self.push_undo(HistoryEntry::RemovedSubtree {
                        bindings: subtree_bindings(&archive),
                        archive,
                        current_root: id,
                        prototypes,
                    });
                }
            }
            Message::DuplicateRule(id) => {
                let Some(session) = self.snapshot.as_mut() else {
                    return;
                };
                let Some((parent, insertion_index, source)) =
                    session.find_rule(id).and_then(|(set, _)| {
                        let index = set.rules.iter().position(|rule| rule.id == id)?;
                        let source = session.latest().rule(id)?.clone();
                        Some((set.id, index + 1, source))
                    })
                else {
                    return;
                };
                let headers = source
                    .conditions()
                    .headers
                    .iter()
                    .map(|condition| ConditionEdit::Create {
                        key: session.creation_key("header"),
                        condition: condition.condition.clone(),
                    })
                    .collect();
                let body = source
                    .conditions()
                    .body
                    .iter()
                    .map(|condition| ConditionEdit::Create {
                        key: session.creation_key("body"),
                        condition: condition.condition.clone(),
                    })
                    .collect();
                let key = session.creation_key("rule");
                let rule = RuleEditPayload {
                    rule_match: source.rule_match().clone(),
                    headers: CollectionEdit::Replace(headers),
                    body: CollectionEdit::Replace(body),
                    respond: source.respond().clone(),
                };
                if let Some(outcome) = self.apply_workspace_intent(EditIntent::AddRule {
                    parent,
                    insertion_index,
                    rule,
                    key,
                }) && let Some(receipt) = outcome
                    .creations
                    .iter()
                    .find(|receipt| receipt.kind == WorkspaceNodeKind::Rule)
                {
                    let new_id = receipt.new_id;
                    self.selection.select_rule(new_id, parent);
                    if let Some(extra) = self
                        .snapshot
                        .as_ref()
                        .and_then(|session| session.prototype.rule_extras.get(&id))
                        .cloned()
                        && let Some(session) = self.snapshot.as_mut()
                    {
                        session.prototype.rule_extras.insert(new_id, extra);
                    }
                    if let Some(archive) = self.archive_rule(new_id) {
                        let prototypes = self.subtree_prototypes(&archive);
                        let bindings = subtree_bindings(&archive);
                        self.push_undo(HistoryEntry::AddedSubtree {
                            archive,
                            current_root: new_id,
                            bindings,
                            prototypes,
                        });
                    }
                }
            }
            // Rule edits are draft-first and port-backed.
            Message::RuleSetUrlPath(v) => {
                self.update_rule_core(RuleMatchDraftField::UrlPath, |payload| {
                    payload.url_path = v;
                    if payload.url_path.is_empty() {
                        payload.url_path_op = None;
                    } else if payload.url_path_op.is_none() {
                        payload.url_path_op = Some(apimokka_model::UrlPathOp::Equal);
                    }
                });
            }
            Message::RuleSetUrlPathOp(op) => {
                self.update_rule_core(RuleMatchDraftField::UrlPathOp, |payload| {
                    payload.url_path_op = Some(op);
                });
            }
            Message::RuleSetUrlPathEnabled(v) => {
                self.update_rule_core(RuleMatchDraftField::UrlPathOp, |r| {
                    if !v {
                        r.url_path.clear();
                        r.url_path_op = None;
                    }
                });
            }
            Message::RuleSetMethod(m) => {
                self.update_rule_core(RuleMatchDraftField::Method, |payload| payload.method = m);
            }
            Message::HeaderAdd => {
                self.add_header_draft();
            }
            Message::HeaderRemove(i) => {
                self.remove_header_draft(i);
            }
            Message::HeaderSetName { index, value } => {
                self.update_header_draft(index, |condition| condition.name = value);
            }
            Message::HeaderSetOp { index, op } => {
                self.update_header_draft(index, |condition| condition.op = op);
            }
            Message::HeaderSetValue { index, value } => {
                self.update_header_draft(index, |condition| condition.value = value);
            }
            Message::HeaderClearAll => {
                self.clear_header_drafts();
            }
            Message::BodyAdd => {
                self.add_body_draft();
            }
            Message::BodyRemove(i) => {
                self.remove_body_draft(i);
            }
            Message::BodySetPath { index, value } => {
                self.update_body_draft(index, |condition| condition.path = value);
            }
            Message::BodySetOp { index, op } => {
                self.update_body_draft(index, |condition| condition.op = op);
            }
            Message::BodySetValue { index, value } => {
                self.update_body_draft(index, |condition| condition.value = value);
            }
            Message::BodyClearAll => {
                self.clear_body_drafts();
            }
            Message::BodyOpenPathAssistant(i) => {
                self.path_assistant.open = true;
                self.path_assistant.target_index = i;
                self.path_assistant.json_input = String::new();
                self.path_assistant.selected_path = String::new();
            }
            Message::RespondSetMode(m) => {
                self.update_response_draft(|respond| respond.mode = m);
            }
            Message::RespondSetText(v) => {
                self.update_response_draft(|respond| respond.text = v);
            }
            Message::RespondSetFilePath(v) => {
                self.update_response_draft(|respond| {
                    respond.file_path = v;
                });
            }
            Message::RespondSetStatus(v) => {
                self.update_response_draft(|respond| respond.status = v);
            }
            Message::RespondSetDelay(v) => {
                self.update_response_delay_draft(v);
            }
            Message::RuleSetWeight(v) => {
                self.update_per_rule_draft(PerRuleNumber::Weight, v);
            }
            Message::RuleSetPriority(v) => {
                self.update_per_rule_draft(PerRuleNumber::Priority, v);
            }

            // Trace
            Message::JumpToTraceEvent(eid) => {
                // Switch to Trace tab and select the specific event.
                self.tab = crate::selection::WorkspaceTab::Trace;
                self.selected_trace = Some(eid);
            }
            Message::ViewAllInTrace => {
                self.tab = crate::selection::WorkspaceTab::Trace;
            }
            Message::TracePauseToggle => {
                // Task 077 (D-69): with recording off the button is disabled
                // and the region is not in the focus order; this guard is the
                // same rule for any path that still sends the message.
                if !self.trace_recording_off() {
                    self.trace_paused = !self.trace_paused;
                }
            }
            Message::TraceClear => {
                self.trace.clear();
                self.selected_trace = None;
            }
            Message::SelectTraceEvent(id) => {
                self.selected_trace = Some(id);
            }
            Message::TraceFilterChanged(s) => {
                self.trace_filter = s;
            }
            Message::AddRuleFromPalette => {
                self.command_palette.open = false;
                self.tab = crate::selection::WorkspaceTab::Routes;
                let rs_id = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.rule_sets.first())
                    .map(|rs| rs.id);
                if let Some(id) = rs_id {
                    self.update(Message::SelectRuleSet(id));
                    self.update(Message::AddRule(id));
                }
            }
            Message::AddRuleForPath(path) => {
                self.tab = crate::selection::WorkspaceTab::Routes;
                let rs_id = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.rule_sets.first())
                    .map(|rs| rs.id);
                if let Some(id) = rs_id {
                    self.update(Message::AddRule(id));
                }
                self.update(Message::RuleSetUrlPath(path));
            }
            Message::JumpToRule(id) => {
                self.tab = crate::selection::WorkspaceTab::Routes;
                self.drawer = None; // MK-044: close drawer when navigating
                self.update(Message::SelectRule(id));
            }
            Message::JumpToFile(path) => {
                self.tab = crate::selection::WorkspaceTab::Routes;
                self.update(Message::SelectFileRoute(path));
            }
            Message::JumpToDiagnostic(id) => {
                self.navigate_to_diagnostic(id);
            }

            // Test rule
            Message::TestRuleOpen => {
                // D-7: also a palette row ("Test current rule"); close the
                // palette for the same reason `AddRuleFromPalette` does.
                // Also dispatched from the rule editor's own action button
                // (`screens/routes/rule_editor.rs`), where the palette is
                // already closed, so this is a no-op there.
                self.command_palette.open = false;
                let (method, url_path) = self
                    .selected_rule()
                    .map(|r| {
                        let method = if r.payload.method.is_empty() {
                            "GET".to_owned()
                        } else {
                            r.payload.method.clone()
                        };
                        (method, r.payload.url_path.clone())
                    })
                    .unwrap_or_default();
                self.test_rule.method = method;
                self.test_rule.url_path = url_path;
                self.test_rule.result = None;
                self.test_rule.open = true;
                self.focus_test_rule_entry();
            }
            Message::TestRuleClose => {
                self.test_rule.open = false;
            }
            Message::ReplayAsTestInput(eid) => {
                if let Some(ev) = self.trace.iter().find(|e| e.event_id == eid) {
                    let method = ev.request.method.clone();
                    let url_path = ev.request.url_path.clone();
                    let headers_text = ev
                        .request
                        .headers
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let body = ev.request.body_preview.clone().unwrap_or_default();
                    self.test_rule.method = method;
                    self.test_rule.url_path = url_path;
                    self.test_rule.headers_text = headers_text;
                    self.test_rule.body = body;
                }
                self.test_rule.result = None;
                self.test_rule.open = true;
                self.focus_test_rule_entry();
            }
            Message::TestRuleSetMethod(v) => {
                self.test_rule.method = v;
                self.test_rule.result = None;
            }
            Message::TestRuleSetPath(v) => {
                self.test_rule.url_path = v;
                self.test_rule.result = None;
            }
            Message::TestRuleSetHeaders(v) => {
                self.test_rule.headers_text = v;
                self.test_rule.result = None;
            }
            Message::TestRuleSetBody(v) => {
                self.test_rule.body = v;
                self.test_rule.result = None;
            }
            Message::TestRuleRun => {
                self.test_rule.result = Some(crate::match_test::evaluate(
                    self.selected_rule_payload(),
                    TestRequest {
                        method: &self.test_rule.method,
                        url_path: &self.test_rule.url_path,
                        headers: &self.test_rule.headers_text,
                        body: &self.test_rule.body,
                    },
                ));
            }

            // Dotted-path assistant
            Message::PathAssistantOpen(i) => {
                self.path_assistant.open = true;
                self.path_assistant.target_index = i;
                self.path_assistant.json_input = String::new();
                self.path_assistant.selected_path = String::new();
            }
            Message::PathAssistantClose => {
                self.path_assistant.open = false;
            }
            Message::PathAssistantSetJson(v) => {
                self.path_assistant.json_input = v;
            }
            Message::PathAssistantSelectPath(p) => {
                self.path_assistant.selected_path = p;
            }
            Message::PathAssistantInsert => {
                let path = self.path_assistant.selected_path.clone();
                let index = self.path_assistant.target_index;
                self.path_assistant.open = false;
                self.update(Message::BodySetPath { index, value: path });
            }

            // Confirm dialog
            Message::ConfirmRequest(action) => {
                let (title, body) = match &action {
                    ConfirmAction::DeleteRuleSet(_) => {
                        (Key::ConfirmDeleteRuleSet, Key::ConfirmDeleteRuleSetBody)
                    }
                    ConfirmAction::DiscardChanges => {
                        (Key::ConfirmDiscardChanges, Key::ConfirmDiscardChangesBody)
                    }
                    ConfirmAction::SwitchWorkspace(_) => {
                        (Key::ConfirmSwitchWorkspace, Key::ConfirmSwitchWorkspaceBody)
                    }
                    ConfirmAction::LeaveWorkspace => {
                        (Key::ConfirmSwitchWorkspace, Key::ConfirmSwitchWorkspaceBody)
                    }
                    // D-25 (task 036): was `ConfirmSwitchWorkspace` — right
                    // in substance (the open workspace is being left), but
                    // naming the wrong action for a press of "Create
                    // workspace".
                    ConfirmAction::CreateWorkspace => {
                        (Key::ConfirmCreateWorkspace, Key::ConfirmCreateWorkspaceBody)
                    }
                    ConfirmAction::RevertFile(_) => {
                        (Key::ConfirmRevertFile, Key::ConfirmRevertFileBody)
                    }
                };
                self.confirm_dialog = Some(ConfirmDialogState {
                    action,
                    title,
                    body,
                    // Task 034 (review answer 2): captured before the two
                    // lines below overwrite them, so both `ConfirmCancel`
                    // and `ConfirmProceed` can put the screen back where it
                    // was rather than stranding the cursor at the tab bar.
                    restore_region: self.focused_region,
                    restore_cursor: self.region_cursor.clone(),
                });
                // Task 033: `Region::order_for` overrides to
                // `vec![Region::ConfirmDialog]` the moment this is `Some`,
                // but `focused_region`/`region_cursor` are only ever moved
                // by a `Tab`/arrow message, not by opening a dialog — so a
                // bare `Enter` right after this, with no `Tab` at all,
                // would otherwise find `valid_focused_region()` empty (the
                // screen's prior region is not in the dialog's own
                // single-region order) and do *nothing*, not cancel. Set
                // explicitly here instead, to `Cursor::Index(0)` (`Cancel`)
                // — task 026 §4.2's safety property, preserved exactly.
                self.focused_region = Some(crate::regions::Region::ConfirmDialog);
                self.region_cursor = Some(crate::regions::Cursor::Index(0));
            }
            Message::ConfirmCancel => {
                if let Some(d) = self.confirm_dialog.take() {
                    self.focused_region = d.restore_region;
                    self.region_cursor = d.restore_cursor;
                }
            }
            Message::ConfirmProceed => {
                if let Some(d) = self.confirm_dialog.take() {
                    let (restore_region, restore_cursor) = (d.restore_region, d.restore_cursor);
                    match d.action {
                        ConfirmAction::DeleteRuleSet(id) => {
                            let archive = self.archive_rule_set(id);
                            let prototypes = archive
                                .as_ref()
                                .map(|archive| self.subtree_prototypes(archive))
                                .unwrap_or_default();
                            let removed = self
                                .apply_workspace_intent(EditIntent::RemoveRuleSet { id })
                                .is_some();
                            if removed && let Some(archive) = archive {
                                self.push_undo(HistoryEntry::RemovedSubtree {
                                    bindings: subtree_bindings(&archive),
                                    archive,
                                    current_root: id.0,
                                    prototypes,
                                });
                            }
                        }
                        ConfirmAction::DiscardChanges => {
                            self.discard_all_changes();
                        }
                        ConfirmAction::SwitchWorkspace(name) => {
                            self.open_workspace(name);
                        }
                        ConfirmAction::LeaveWorkspace => {
                            self.leave_workspace();
                        }
                        ConfirmAction::CreateWorkspace => {
                            self.create_workspace_from_wizard();
                        }
                        ConfirmAction::RevertFile(path) => {
                            // MK-038: draft ← saved (Dirty → Clean)
                            let saved = self.fallback_saved.get(&path).cloned().unwrap_or_default();
                            self.fallback_drafts.insert(
                                path.clone(),
                                iced::widget::text_editor::Content::with_text(&saved),
                            );
                            let status = self
                                .fallback_status_saved
                                .get(&path)
                                .cloned()
                                .unwrap_or_else(|| "200 OK".into());
                            self.fallback_status_draft.insert(path, status);
                            self.recompute_dirty();
                        }
                    }
                    self.focused_region = restore_region;
                    self.region_cursor = restore_cursor;
                }
            }

            // Settings
            Message::SettingsSetHost(v) => {
                if let Some(session) = self.snapshot.as_mut() {
                    session.root_drafts.listener_ip = v.clone();
                }
                self.update_root_setting(
                    WorkspaceRootKey::ListenerIpAddress,
                    WorkspaceEditValue::String(v),
                );
            }
            Message::SettingsSetLogFile(v) => {
                if let Some(session) = self.snapshot.as_mut() {
                    session.root_drafts.log_file = v.clone();
                }
                self.update_root_setting(WorkspaceRootKey::LogFile, WorkspaceEditValue::String(v));
            }
            Message::SettingsSetPort(v) => {
                if let Some(session) = self.snapshot.as_mut() {
                    session.root_drafts.listener_port = v.clone();
                }
                let value = match v.parse::<i64>() {
                    Ok(value) => value,
                    Err(error) => {
                        // The text is not a number at all: the sentence is the
                        // port's, the technical line is the parser's own.
                        self.present_operation_problem(
                            TransientOperation::Root(WorkspaceRootKey::ListenerPort),
                            Key::ProblemTitleListenerPort,
                            &FieldError::new("root_value", FieldErrorKind::InvalidInteger),
                            error.to_string(),
                        );
                        return;
                    }
                };
                self.update_root_setting(
                    WorkspaceRootKey::ListenerPort,
                    WorkspaceEditValue::Integer(value),
                );
            }
            Message::SettingsSetTls(v) => {
                self.update_root_setting(
                    WorkspaceRootKey::TlsEnabled,
                    WorkspaceEditValue::Boolean(v),
                );
            }
            Message::SettingsSetLogLevel(v) => {
                self.update_root_setting(WorkspaceRootKey::LogLevel, WorkspaceEditValue::Enum(v));
            }
            Message::SettingsSetStrategy(st) => {
                self.update_root_setting(
                    WorkspaceRootKey::ServiceStrategy,
                    WorkspaceEditValue::Enum(st.label().into()),
                );
            }
            Message::SettingsSetTraceEnabled(v) => {
                if let Some(trace) = self
                    .snapshot
                    .as_mut()
                    .and_then(|session| session.prototype.trace.as_mut())
                {
                    let before = trace.clone();
                    trace.enabled = v;
                    let after = trace.clone();
                    if before != after {
                        self.push_undo(HistoryEntry::TracePrototype { before, after });
                    }
                }
            }

            // ── Fallback file editor (MK-038) ─────────────────────────────────
            Message::FallbackEditorAction(action) => {
                if let Some(path) = self.selection.file_route.clone() {
                    if let Some(content) = self.fallback_drafts.get_mut(&path) {
                        content.perform(action);
                    }
                    self.recompute_dirty();
                }
            }
            Message::FallbackFileSetStatus(v) => {
                if let Some(path) = self.selection.file_route.clone() {
                    self.fallback_status_draft.insert(path, v);
                    self.recompute_dirty();
                }
            }
            Message::FallbackFileFormat => {
                if let Some(path) = self.selection.file_route.clone()
                    && let Some(content) = self.fallback_drafts.get(&path)
                {
                    let raw = content.text();
                    // Pretty-print only if the draft parses; otherwise keep as-is.
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
                        && let Ok(pretty) = serde_json::to_string_pretty(&val)
                    {
                        self.fallback_drafts
                            .insert(path, iced::widget::text_editor::Content::with_text(&pretty));
                        self.recompute_dirty();
                    }
                }
            }
            Message::FallbackFileSave => {
                if let Some(path) = self.selection.file_route.clone() {
                    if self.is_fallback_dirty(&path) {
                        let commit = self.fallback_commit(&path);
                        self.commit_fallback_values(
                            &path,
                            commit.content_after.clone(),
                            commit.status_after.clone(),
                        );
                        self.push_undo(HistoryEntry::FallbackSave {
                            files: vec![commit],
                        });
                    }
                    self.recompute_dirty();
                }
            }
            Message::FallbackFileRevert => {
                if self.selection.file_route.is_some()
                    && let Some(path) = self.selection.file_route.clone()
                    && self.is_fallback_dirty(&path)
                {
                    self.update(Message::ConfirmRequest(ConfirmAction::RevertFile(path)));
                }
            }
        }
    }

    /// Runtime entry point (wired in `main.rs`): `update`, plus the `Task`s
    /// iced's own runtime needs that `update` itself cannot issue.
    ///
    /// `update` above is a pure reducer — every one of this codebase's
    /// app-level tests calls it directly and relies on that purity, per
    /// task 014's own verification guidance. Moving a widget's focus
    /// (MK-033 lines 38, 95, 118: the search field must focus when the
    /// palette opens) or its scroll position (task 017 D-5: keep the
    /// selection visible as arrow keys move it) are not state mutations
    /// `update` can express; both only happen through a `Task` returned to
    /// iced's runtime. Rather than making `update` return `Task<Message>` —
    /// which would force all 486+ existing `.update(...)` call sites in
    /// tests to handle a `#[must_use]` value they have no runtime to poll —
    /// both genuine side effects are isolated here, in the thin wrapper
    /// only `main.rs` calls.
    pub fn update_and_dispatch(&mut self, msg: Message) -> iced::Task<Message> {
        let opening_palette =
            matches!(msg, Message::ToggleCommandPalette) && !self.command_palette.open;
        let is_arrow_key = matches!(msg, Message::ArrowUp | Message::ArrowDown);
        let is_navigation_key =
            is_arrow_key || matches!(msg, Message::ArrowLeft | Message::ArrowRight);
        // Task 032 (D-20): broader than `is_navigation_key` — every region
        // this slice wires scroll-into-view for is reached by `Tab`, not an
        // arrow, since each field is its own one-item region rather than a
        // sibling within one shared region (the shape `is_navigation_key`'s
        // three pre-existing call sites below were written for). A `Tab`
        // that lands on a region this far down the screen must scroll it
        // into view exactly as an arrow move within a group already does.
        let could_move_cursor =
            is_navigation_key || matches!(msg, Message::TabPressed | Message::ShiftTabPressed);
        let before_region = self.focused_region;
        // Task 098: decided from the model before the message is consumed; none
        // of the keys it reads changes the focused region.
        let body_scroll = self.body_scroll_request(&msg);
        self.update(msg);
        let after_region = self.focused_region;

        if opening_palette && self.command_palette.open {
            return iced::widget::operation::focus(screens::command_palette::SEARCH_INPUT_ID);
        }

        // Task 032 (D-20 fix): every block below used to `return` its own
        // `Task` the moment it applied, which silently assumed at most one
        // could ever apply to the same message. That was true before this
        // slice — `focus_release_decision` only ever fired on a *region*
        // transition, and the three pre-existing scroll blocks only ever
        // fired on an arrow move *within* one (`before == after`, so
        // `focus_release_decision` is always `None` there) — but this
        // slice's own scroll targets (editor/Settings/Wizard fields) are
        // each reached by exactly the region transition that
        // `focus_release_decision` also reacts to, so both can legitimately
        // apply to the same `Tab` (release native focus *and* scroll the
        // newly-entered region into view). Collecting into a `Vec` and
        // `Task::batch`-ing is what a first version's sequential early
        // returns got wrong — caught live (D-20's own scroll never fired on
        // `Tab` at all, masked by the unfocus `Task` it was racing against,
        // not reported by a test, since a test only checked `units() > 0`,
        // true of either task alone).
        let mut tasks: Vec<iced::Task<Message>> = Vec::new();

        // Task 028 §3.1, generalised in task 029 §5: entering a region
        // without a text field must release any text field that still holds
        // native keyboard focus — not only `DashboardSearch` leaving, but
        // *any* transition landing on a region `Region::focus_id` says has
        // none. D-18 is why this had to generalise: a rule-editor field
        // can hold native focus (reachable today only by clicking it, since
        // the rule editor is not itself a region) while `focused_region`
        // moves elsewhere via `Tab`/`Shift+Tab`/an arrow-driven entry, and
        // without this, `ArrowLeft`/`ArrowRight` on the sidebar would be
        // silently swallowed — captured by the still-focused field before
        // `global_key_message` ever sees them (§5's key-budget point).
        // Compares before/after rather than naming regions one by one, the
        // same reasoning `valid_focused_region` and task 028 §3.1 already
        // apply. `focusable::unfocus` has no `Task`-returning wrapper in
        // `iced::widget::operation` (unlike `focus`); `iced::advanced::
        // widget::operate` is the general "run this `Operation`" entry point
        // the `focus`/`focus_next` helpers are themselves built from,
        // reached through the `advanced` feature.
        //
        // Honest limit: this only fires on a *transition* (`after_region !=
        // before_region`), because that is the only point `update_and_dispatch`
        // itself runs again after a stray click. A click that lands directly
        // in a rule-editor field without any subsequent region transition is
        // D-18 itself (recorded, not this slice's to fix) — iced 0.14 has no
        // `on_focus` for `text_input` to react to the click the moment it
        // happens, so no transition-independent fix is expressible with the
        // operations iced gives us. The very next region transition (a Tab,
        // or any arrow that lands on a different region) clears it, which is
        // the earliest point this mechanism can observe.
        match focus_release_decision(before_region, after_region) {
            Some(FocusRelease::Focus(id)) => {
                tasks.push(iced::widget::operation::focus(id));
            }
            Some(FocusRelease::Unfocus) => {
                tasks.push(iced::advanced::widget::operate(
                    iced::advanced::widget::operation::focusable::unfocus(),
                ));
            }
            None => {}
        }

        // Task 032 (D-20), folded into one pattern in task 033 per slice 7's
        // review: every scroll dispatch — the palette's results list, the
        // Dashboard workspace list, and the sidebar (all three
        // pre-existing), plus the six `scroll_snap_target` itself already
        // covered — now goes through `scroll_snap_target`'s one match
        // rather than three separate inline blocks beside it. Two patterns
        // side by side meant the next person would pick one by coin flip,
        // and D-20 reached live exactly because the old sequential
        // early-return shape raced against this one's own `Task` and lost
        // silently. `scroll_snap_target` is a pure method, unlike an inline
        // block beside `tasks.push` — `iced::Task` has no way to inspect
        // *which* id or offset it carries, so the decision has to live
        // somewhere testable, which none of the three ever were (D-20
        // passed two reviews unnoticed, including the one that introduced
        // the second and third of them).
        if let Some((id, y)) = self.scroll_snap_target(could_move_cursor) {
            tasks.push(iced::widget::operation::snap_to(
                id,
                iced::widget::scrollable::RelativeOffset { x: 0.0, y },
            ));
        }

        if let Some((id, dy)) = body_scroll {
            tasks.push(iced::widget::operation::scroll_by(
                id,
                iced::widget::scrollable::AbsoluteOffset { x: 0.0, y: dy },
            ));
        }

        if tasks.is_empty() {
            iced::Task::none()
        } else {
            iced::Task::batch(tasks)
        }
    }

    /// Task 098 (D-92): the scrollable id and the distance (logical px, down
    /// positive) `update_and_dispatch` should `scroll_by` for this key, or
    /// `None`. Only the Test Rule dialog's result stop scrolls on keys: with
    /// the cursor there, `ArrowUp`/`ArrowDown` move by a line and `PageUp`/
    /// `PageDown` by a page of the bounded body. **Fixed distances, no
    /// measurement**: the scrollable clamps at both ends, so this needs no
    /// state and `Region::order_for` stays a pure function of the model.
    /// Pure, because `iced::Task` cannot be inspected and a decision that only
    /// lives inside one cannot be tested (the reason `scroll_snap_target` is
    /// a method).
    pub(crate) fn body_scroll_request(&self, msg: &Message) -> Option<(&'static str, f32)> {
        use crate::screens::test_rule::{BODY_SCROLLABLE_ID, LINE_SCROLL, PAGE_SCROLL};
        if self.topmost_overlay() != Some(Overlay::TestRule) {
            return None;
        }
        if self.valid_focused_region()
            != Some(crate::regions::Region::TestRule(
                crate::regions::TestRuleField::Results,
            ))
        {
            return None;
        }
        let dy = match msg {
            Message::ArrowUp => -LINE_SCROLL,
            Message::ArrowDown => LINE_SCROLL,
            Message::PageUp => -PAGE_SCROLL,
            Message::PageDown => PAGE_SCROLL,
            _ => return None,
        };
        Some((BODY_SCROLLABLE_ID, dy))
    }

    /// Task 032 (D-20): the scrollable id and relative y offset
    /// `update_and_dispatch` should `snap_to` right now, or `None` if the
    /// focused region either does not scroll or has nothing to clamp to.
    /// D-5 approximation throughout (linear position in the live list, not
    /// a measured pixel position — iced 0.14 still exposes no "scroll this
    /// child into view" operation for a specific child).
    ///
    /// Task 033 folds in the three pre-existing call sites
    /// `update_and_dispatch` used to carry beside this method (palette
    /// results, Dashboard workspaces, sidebar), per slice 7's review.
    /// `could_move_cursor` is broader than the `is_arrow_key`/
    /// `is_navigation_key` those three gated on individually — see its own
    /// doc comment for why `Tab`/`Shift+Tab` must be included here. The
    /// extra breadth is never wrong, only occasionally redundant: the
    /// palette and the sidebar are each either unaffected by the wider key
    /// set (`Tab` is a no-op while the palette blocks region navigation —
    /// `Message::TabPressed`'s own early return — so it only re-snaps to
    /// the same, already-correct offset) or self-correcting (`Tab` moves
    /// `focused_region` off the sidebar entirely, so the sidebar's own arm
    /// below simply stops matching).
    fn scroll_snap_target(&self, could_move_cursor: bool) -> Option<(&'static str, f32)> {
        if !could_move_cursor {
            return None;
        }

        fn offset(pos: usize, len: usize) -> f32 {
            pos as f32 / (len.saturating_sub(1).max(1) as f32)
        }

        // The palette's own results list is not a `Region` — it keeps its
        // own `selected`/`query` mechanism entirely outside
        // `focused_region` — so it is checked here directly rather than by
        // matching on `self.focused_region` the way every branch below
        // does.
        if self.command_palette.open
            && let Some(selected) = self.command_palette.selected
        {
            let filtered_len =
                crate::palette_commands::filtered_indices(self, &self.command_palette.query).len();
            return Some((
                screens::command_palette::RESULTS_SCROLLABLE_ID,
                offset(selected, filtered_len),
            ));
        }

        match self.focused_region {
            // Task 028 §3.3: the Dashboard workspace list.
            Some(
                crate::regions::Region::DashboardWorkspaces | crate::regions::Region::DashboardPins,
            ) => {
                let (crate::regions::Cursor::WorkspaceName(name)
                | crate::regions::Cursor::WorkspacePin(name)) = self.region_cursor.as_ref()?
                else {
                    return None;
                };
                let names: Vec<String> = crate::regions::dashboard_filtered_workspaces(self)
                    .into_iter()
                    .map(|ws| ws.name)
                    .collect();
                let pos = names.iter().position(|n| n == name)?;
                Some((
                    screens::dashboard::WORKSPACES_SCROLLABLE_ID,
                    offset(pos, names.len()),
                ))
            }
            // Task 029 §4 edge case 4: the sidebar.
            Some(crate::regions::Region::Sidebar) => {
                let crate::regions::Cursor::Sidebar(row) = self.region_cursor.as_ref()? else {
                    return None;
                };
                let rows = crate::regions::sidebar_rows(self);
                let pos = rows.iter().position(|r| r == row)?;
                Some((
                    screens::routes::SIDEBAR_SCROLLABLE_ID,
                    offset(pos, rows.len()),
                ))
            }
            // A region belongs to exactly one of the editor's two
            // independently-scrolling columns (`regions::is_respond_field`);
            // filtering `editor_fields` by that predicate gives each
            // column's own field list, in the same reading order
            // `editor_fields` already establishes, so the id and the
            // position list are both picked for the matching column, not
            // always the WHEN one.
            Some(crate::regions::Region::Editor(field)) => {
                let is_respond = crate::regions::is_respond_field(field);
                let column: Vec<_> = crate::regions::editor_fields(self)
                    .into_iter()
                    .filter(|&f| crate::regions::is_respond_field(f) == is_respond)
                    .collect();
                let pos = column.iter().position(|&f| f == field)?;
                let id = if is_respond {
                    screens::routes::RESPOND_SCROLLABLE_ID
                } else {
                    screens::routes::WHEN_SCROLLABLE_ID
                };
                Some((id, offset(pos, column.len())))
            }
            // The trace event list — the sharpest case named (it grows
            // while the server runs, so the cursor will leave the viewport
            // in ordinary use, not only on a long form).
            Some(crate::regions::Region::TraceEvents) => {
                let crate::regions::Cursor::TraceEvent(id) = self.region_cursor.as_ref()? else {
                    return None;
                };
                let events = crate::regions::filtered_trace_events(self);
                let pos = events.iter().position(|ev| ev.event_id == *id)?;
                Some((
                    screens::trace::EVENTS_SCROLLABLE_ID,
                    offset(pos, events.len()),
                ))
            }
            // The match-detail panel's own scrollable —
            // `TraceOutcomeAction`/`TraceReplay` are at most 2 items,
            // declared in that order whenever either exists, so this is a
            // coarser version of the same idea rather than a different one.
            Some(
                region @ (crate::regions::Region::TraceOutcomeAction
                | crate::regions::Region::TraceReplay),
            ) => {
                let detail_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::TraceOutcomeAction
                                | crate::regions::Region::TraceReplay
                        )
                    })
                    .collect();
                let pos = detail_regions.iter().position(|&r| r == region)?;
                Some((
                    screens::trace::DETAIL_SCROLLABLE_ID,
                    offset(pos, detail_regions.len()),
                ))
            }
            // Settings' one page-level scrollable — every `SettingsField`
            // region is a stop in it.
            Some(crate::regions::Region::Settings(field)) => {
                let settings_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| matches!(r, crate::regions::Region::Settings(_)))
                    .collect();
                let pos = settings_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::Settings(field))?;
                Some((
                    screens::settings::SCROLLABLE_ID,
                    offset(pos, settings_regions.len()),
                ))
            }
            // The Wizard's one form-level scrollable. `Cancel`/`Create` sit
            // in the action bar below it, not inside it
            // (`screens::wizard::view`'s own layout), so they are excluded
            // from the position list rather than skewing it.
            Some(crate::regions::Region::Wizard(field))
                if !matches!(
                    field,
                    crate::regions::WizardField::Cancel | crate::regions::WizardField::Create
                ) =>
            {
                let wizard_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::Wizard(f)
                                if !matches!(
                                    f,
                                    crate::regions::WizardField::Cancel
                                        | crate::regions::WizardField::Create
                                )
                        )
                    })
                    .collect();
                let pos = wizard_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::Wizard(field))?;
                Some((
                    screens::wizard::SCROLLABLE_ID,
                    offset(pos, wizard_regions.len()),
                ))
            }
            // Task 033: the rule-set configuration pane's one scrollable.
            // `Delete` sits in the header above it, not inside it
            // (`rule_set_config`'s own layout), so it is excluded from the
            // position list rather than skewing it — the same reason
            // Wizard excludes `Cancel`/`Create` above.
            Some(crate::regions::Region::RuleSetConfig(field))
                if field != crate::regions::RuleSetConfigField::Delete =>
            {
                let config_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::RuleSetConfig(f)
                                if *f != crate::regions::RuleSetConfigField::Delete
                        )
                    })
                    .collect();
                let pos = config_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::RuleSetConfig(field))?;
                Some((
                    screens::routes::RULE_SET_CONFIG_SCROLLABLE_ID,
                    offset(pos, config_regions.len()),
                ))
            }
            // Task 033: the bottom drawer's one scrollable. `Close` sits in
            // `drawer_header`, above it, not inside it, excluded the same
            // way. D-27 (task 036): `Discard`/`SaveAll` moved out of the
            // scrollable too (`bottom_drawer::save_diff_actions`), so they
            // are excluded here the same way — snapping to an offset for a
            // field that is never inside the scrollable was exactly D-27's
            // defect, not a visibility guarantee.
            Some(crate::regions::Region::Drawer(field))
                if !matches!(
                    field,
                    crate::regions::DrawerField::Close
                        | crate::regions::DrawerField::Discard
                        | crate::regions::DrawerField::SaveAll
                ) =>
            {
                let drawer_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::Drawer(f)
                                if !matches!(
                                    f,
                                    crate::regions::DrawerField::Close
                                        | crate::regions::DrawerField::Discard
                                        | crate::regions::DrawerField::SaveAll
                                )
                        )
                    })
                    .collect();
                let pos = drawer_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::Drawer(field))?;
                Some((
                    crate::shell::bottom_drawer::SCROLLABLE_ID,
                    offset(pos, drawer_regions.len()),
                ))
            }
            // Task 094/098: the Test Rule dialog's one scrollable body. The
            // header (`Dismiss`) and the footer (`Close`, `Run`) sit outside it
            // (`screens::test_rule::view`), so they are excluded from the
            // position list, as the drawer's are. `Results` is the last stop,
            // so entering it lands at the end of the body: the result's own
            // ring and its last lines are in view, and `PageUp`/`ArrowUp`
            // read upward from there. The same D-5 approximation (linear
            // position, never a measured one) the cases above use.
            Some(crate::regions::Region::TestRule(field))
                if !matches!(
                    field,
                    crate::regions::TestRuleField::Dismiss
                        | crate::regions::TestRuleField::Close
                        | crate::regions::TestRuleField::Run
                ) =>
            {
                let body_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::TestRule(f)
                                if !matches!(
                                    f,
                                    crate::regions::TestRuleField::Dismiss
                                        | crate::regions::TestRuleField::Close
                                        | crate::regions::TestRuleField::Run
                                )
                        )
                    })
                    .collect();
                let pos = body_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::TestRule(field))?;
                Some((
                    screens::test_rule::BODY_SCROLLABLE_ID,
                    offset(pos, body_regions.len()),
                ))
            }
            // Task 034: the dotted-path assistant's one leaf-tree
            // scrollable. `Close`/`Json`/`Cancel`/`Insert` all sit outside
            // it; only `UseLeaf` rows are inside.
            Some(crate::regions::Region::PathAssistant(
                field @ crate::regions::PathAssistantField::UseLeaf(_),
            )) => {
                let leaf_regions: Vec<_> = crate::regions::Region::order_for(self)
                    .into_iter()
                    .filter(|r| {
                        matches!(
                            r,
                            crate::regions::Region::PathAssistant(
                                crate::regions::PathAssistantField::UseLeaf(_)
                            )
                        )
                    })
                    .collect();
                let pos = leaf_regions
                    .iter()
                    .position(|&r| r == crate::regions::Region::PathAssistant(field))?;
                Some((
                    crate::screens::dotted_path::TREE_SCROLLABLE_ID,
                    offset(pos, leaf_regions.len()),
                ))
            }
            _ => None,
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Helpers
    // ─────────────────────────────────────────────────────────────────────────

    fn apply_workspace_intent(&mut self, intent: EditIntent) -> Option<EditOutcome> {
        self.apply_workspace_transaction(vec![intent])
    }

    fn apply_workspace_operation(
        &mut self,
        operation: TransientOperation,
        intent: EditIntent,
    ) -> Option<EditOutcome> {
        let outcome = self.apply_workspace_intent(intent);
        if outcome.is_none() && self.transient_problem_kind == Some(TransientProblemKind::Operation)
        {
            self.transient_problem_operation = Some(operation);
        }
        outcome
    }

    fn apply_workspace_transaction(&mut self, intents: Vec<EditIntent>) -> Option<EditOutcome> {
        if self
            .snapshot
            .as_ref()
            .is_some_and(|session| session.faulted)
        {
            self.enter_session_fault_if_any();
            return None;
        }
        let transaction = match EditTransaction::new(intents) {
            Ok(transaction) => transaction,
            Err(error) => {
                self.present_workspace_problem(
                    Key::ProblemTitleConfigurationEdit,
                    error.to_string(),
                );
                return None;
            }
        };
        let selection_target = self.capture_selection_target();
        let result = self.snapshot.as_mut()?.apply(transaction);
        match result {
            workspace_session::SessionApplyResult::Validated(outcome) => {
                self.reconcile_selection(selection_target);
                self.recompute_dirty();
                Some(*outcome)
            }
            workspace_session::SessionApplyResult::ApplyFailure(failure) => {
                self.present_workspace_problem(
                    Key::ProblemTitleConfigurationEdit,
                    failure.diagnostic.message,
                );
                None
            }
            workspace_session::SessionApplyResult::ContractFault => {
                self.reconcile_selection(selection_target);
                self.enter_session_fault_if_any();
                None
            }
        }
    }

    fn capture_selection_target(&self) -> RouteTarget {
        self.snapshot
            .as_ref()
            .map(|session| self.selection.capture(session))
            .unwrap_or(RouteTarget::None)
    }

    fn navigate_to_diagnostic(&mut self, id: NodeId) {
        let target = self.snapshot.as_ref().and_then(|session| {
            if let Some(rule_set) = session.find_rule_set(RuleSetId(id)) {
                return Some(DiagnosticNavigation::RuleSet(rule_set.id));
            }
            if let Some((rule_set, _)) = session.find_rule(id) {
                return Some(DiagnosticNavigation::Rule {
                    id,
                    parent: rule_set.id,
                });
            }
            for rule in session.latest().rules() {
                if rule
                    .conditions()
                    .headers
                    .iter()
                    .any(|condition| condition.id == id)
                {
                    let parent = session.find_rule(rule.rule_id())?.0.id;
                    return Some(DiagnosticNavigation::Condition {
                        id,
                        rule: rule.rule_id(),
                        parent,
                        family: ConditionFamily::Header,
                    });
                }
                if rule
                    .conditions()
                    .body
                    .iter()
                    .any(|condition| condition.id == id)
                {
                    let parent = session.find_rule(rule.rule_id())?.0.id;
                    return Some(DiagnosticNavigation::Condition {
                        id,
                        rule: rule.rule_id(),
                        parent,
                        family: ConditionFamily::Body,
                    });
                }
            }
            None
        });
        match target {
            Some(DiagnosticNavigation::RuleSet(id)) => {
                self.selection.select_rule_set(id);
                self.rule_set_open = Some(id);
            }
            Some(DiagnosticNavigation::Rule { id, parent }) => {
                self.selection.select_rule(id, parent);
                self.rule_set_open = Some(parent);
            }
            Some(DiagnosticNavigation::Condition {
                id,
                rule,
                parent,
                family,
            }) => {
                self.selection.select_rule(rule, parent);
                self.rule_set_open = Some(parent);
                if let Some(session) = self.snapshot.as_mut() {
                    session.focus_condition(rule, family, DraftBinding::Existing(id));
                }
            }
            None => return,
        }
        self.tab = WorkspaceTab::Routes;
        self.drawer = None;
    }

    fn reconcile_selection(&mut self, target: RouteTarget) {
        if let Some(session) = self.snapshot.as_mut() {
            self.selection.reconcile(session, target);
            session.clear_condition_focus_unless_rule(self.selection.rule);
            self.rule_set_open = self.selection.rule_set;
        } else {
            self.selection = RouteSelection::default();
            self.rule_set_open = None;
        }
    }

    /// A refusal with no field to name: the configuration-edit arms and the
    /// rule-set creation. The detail is the generic one.
    fn present_workspace_problem(&mut self, title: Key, technical: String) {
        let detail = self.t(Key::ProblemDetailFieldRejected).to_owned();
        self.show_rejection(title, detail, technical);
    }

    fn show_rejection(&mut self, title: Key, detail: String, technical: String) {
        self.transient_problem_kind = Some(TransientProblemKind::Operation);
        self.transient_problem_operation = None;
        self.last_problem = Some(
            apimokka_model::FriendlyProblem::new(self.t(title), detail, None)
                .with_technical(technical),
        );
    }

    /// A field's own refusal (MK-065 task 056): the detail says why, from the
    /// same table the save report reads, and the technical line stays the raw
    /// text it was handed.
    fn present_operation_problem(
        &mut self,
        operation: TransientOperation,
        title: Key,
        error: &FieldError,
        technical: String,
    ) {
        let reason = self.rejection_sentence(
            rejection_text::ReasonSubject::of_operation(operation),
            error,
        );
        let detail = self
            .t(Key::ProblemDetailRejected)
            .replace("{reason}", &reason);
        self.show_rejection(title, detail, technical);
        self.transient_problem_operation = Some(operation);
    }

    fn clear_operation_problem(&mut self, operation: TransientOperation) {
        if self.transient_problem_kind == Some(TransientProblemKind::Operation)
            && self.transient_problem_operation == Some(operation)
        {
            self.clear_transient_problem();
        }
    }

    fn clear_transient_problem(&mut self) {
        self.last_problem = None;
        self.transient_problem_kind = None;
        self.transient_problem_operation = None;
    }

    fn present_adopted_workspace_problem(&mut self, title: Key, technical: String) {
        self.transient_problem_kind = Some(TransientProblemKind::PostCommitContract);
        self.transient_problem_operation = None;
        self.last_problem = Some(
            apimokka_model::FriendlyProblem::new(
                self.t(title),
                self.t(Key::ProblemDetailEditContract),
                None,
            )
            .with_technical(technical),
        );
    }

    fn present_cached_workspace_problem(&mut self, title: Key, technical: String) {
        self.transient_problem_kind = Some(TransientProblemKind::NonAdoptingReadContract);
        self.transient_problem_operation = None;
        self.last_problem = Some(
            apimokka_model::FriendlyProblem::new(
                self.t(title),
                self.t(Key::ProblemDetailCachedContract),
                None,
            )
            .with_technical(technical),
        );
    }

    // Semantic history compensation is implemented through the workspace port.
    fn push_undo(&mut self, command: HistoryEntry) {
        let Some(session) = self.snapshot.as_mut() else {
            return;
        };
        session.redo_stack.clear();
        // Task 071: a run of edits to one field of one node is one entry. It
        // extends the entry on top only while the run is open, which any
        // other push, undo, redo, save, revert or fault closes.
        let extended = session.undo_run_open
            && session
                .undo_stack
                .last_mut()
                .is_some_and(|last| last.try_extend(&command));
        if extended {
            // Typing that ends where it began leaves nothing to undo.
            if session
                .undo_stack
                .last()
                .is_some_and(|last| last.is_net_zero())
            {
                session.undo_stack.pop();
                session.undo_run_open = false;
            }
        } else {
            session.undo_run_open = command.run_field().is_some();
            session.undo_stack.push(command);
            if session.undo_stack.len() > UNDO_STACK_DEPTH {
                session.undo_stack.remove(0);
            }
        }
        self.undo_banner_dismissed = false;
    }

    fn apply_undo(&mut self) {
        if let Some(session) = self.snapshot.as_mut() {
            session.undo_run_open = false;
        }
        let Some(mut command) = self
            .snapshot
            .as_mut()
            .and_then(|session| session.undo_stack.pop())
        else {
            return;
        };
        let success = match &mut command {
            HistoryEntry::MoveRule {
                rule_id,
                before_index,
                ..
            } => self
                .apply_workspace_intent(EditIntent::MoveRule {
                    id: *rule_id,
                    new_index: *before_index,
                })
                .is_some(),
            HistoryEntry::RuleMatch {
                rule_id, before, ..
            } => self.apply_rule_match_compensation(*rule_id, before.clone()),
            HistoryEntry::Respond {
                rule_id, before, ..
            } => self
                .apply_workspace_intent(EditIntent::UpdateRespond {
                    id: *rule_id,
                    respond: before.clone(),
                })
                .is_some(),
            HistoryEntry::RootSetting { before, .. } => self
                .apply_workspace_intent(EditIntent::UpdateRootSetting(before.clone()))
                .is_some(),
            // Restore `saved` and its status; `draft` is not touched, so each
            // file is Dirty again by derivation and keeps the user's typing.
            HistoryEntry::FallbackSave { files } => {
                for file in files.iter() {
                    self.commit_fallback_values(
                        &file.path,
                        file.content_before.clone(),
                        file.status_before.clone(),
                    );
                }
                self.recompute_dirty();
                true
            }
            HistoryEntry::RulePrototype {
                rule_id, before, ..
            } => {
                if let Some(session) = self.snapshot.as_mut() {
                    session
                        .prototype
                        .rule_extras
                        .insert(*rule_id, before.clone());
                    true
                } else {
                    false
                }
            }
            HistoryEntry::TracePrototype { before, .. } => {
                if let Some(session) = self.snapshot.as_mut() {
                    session.prototype.trace = Some(before.clone());
                    true
                } else {
                    false
                }
            }
            HistoryEntry::HeaderAdd { current_id, .. } => self
                .apply_workspace_intent(EditIntent::RemoveHeaderCondition { id: *current_id })
                .is_some(),
            HistoryEntry::HeaderUpdate {
                current_id, before, ..
            } => self
                .apply_workspace_intent(EditIntent::UpdateHeaderCondition {
                    id: *current_id,
                    condition: before.clone(),
                })
                .is_some(),
            HistoryEntry::HeaderRemove {
                rule_id,
                index,
                key,
                condition,
                current_id,
            } => {
                let mut entries = vec![(*index, key.clone(), condition.clone(), *current_id)];
                let success = self.restore_headers(*rule_id, &mut entries);
                *current_id = entries[0].3;
                success
            }
            HistoryEntry::HeadersClear { rule_id, entries } => {
                self.restore_headers(*rule_id, entries)
            }
            HistoryEntry::BodyAdd { current_id, .. } => self
                .apply_workspace_intent(EditIntent::RemoveBodyCondition { id: *current_id })
                .is_some(),
            HistoryEntry::BodyUpdate {
                current_id, before, ..
            } => self
                .apply_workspace_intent(EditIntent::UpdateBodyCondition {
                    id: *current_id,
                    condition: before.clone(),
                })
                .is_some(),
            HistoryEntry::BodyRemove {
                rule_id,
                index,
                key,
                condition,
                current_id,
            } => {
                let mut entries = vec![(*index, key.clone(), condition.clone(), *current_id)];
                let success = self.restore_bodies(*rule_id, &mut entries);
                *current_id = entries[0].3;
                success
            }
            HistoryEntry::BodiesClear { rule_id, entries } => {
                self.restore_bodies(*rule_id, entries)
            }
            HistoryEntry::AddedSubtree {
                archive,
                current_root,
                ..
            } => {
                let intent = match archive
                    .nodes()
                    .iter()
                    .find(|node| node.old_id == archive.former_root())
                    .map(|node| node.payload.kind())
                {
                    Some(WorkspaceNodeKind::RuleSet) => EditIntent::RemoveRuleSet {
                        id: RuleSetId(*current_root),
                    },
                    Some(WorkspaceNodeKind::Rule) => EditIntent::DeleteRule { id: *current_root },
                    _ => return,
                };
                self.apply_workspace_intent(intent).is_some()
            }
            HistoryEntry::RemovedSubtree {
                archive,
                current_root,
                bindings,
                prototypes,
            } => self.restore_history_subtree(archive.clone(), current_root, bindings, prototypes),
        };
        if success {
            self.sync_history_drafts(&command);
        }
        if let Some(session) = self.snapshot.as_mut() {
            if success {
                session.redo_stack.push(command);
                // Task 073: something new is waiting to be redone, so the
                // banner that offers it is shown afresh.
                self.redo_banner_dismissed = false;
            } else if !session.faulted {
                session.undo_stack.push(command);
            }
        }
    }

    fn apply_redo(&mut self) {
        if let Some(session) = self.snapshot.as_mut() {
            session.undo_run_open = false;
        }
        let Some(mut command) = self
            .snapshot
            .as_mut()
            .and_then(|session| session.redo_stack.pop())
        else {
            return;
        };
        let success = match &mut command {
            HistoryEntry::MoveRule {
                rule_id,
                after_index,
                ..
            } => self
                .apply_workspace_intent(EditIntent::MoveRule {
                    id: *rule_id,
                    new_index: *after_index,
                })
                .is_some(),
            HistoryEntry::RuleMatch { rule_id, after, .. } => {
                self.apply_rule_match_compensation(*rule_id, after.clone())
            }
            // The entry's own content, not whatever the draft holds now.
            HistoryEntry::FallbackSave { files } => {
                for file in files.iter() {
                    self.commit_fallback_values(
                        &file.path,
                        file.content_after.clone(),
                        file.status_after.clone(),
                    );
                }
                self.recompute_dirty();
                true
            }
            HistoryEntry::Respond { rule_id, after, .. } => self
                .apply_workspace_intent(EditIntent::UpdateRespond {
                    id: *rule_id,
                    respond: after.clone(),
                })
                .is_some(),
            HistoryEntry::RootSetting { after, .. } => self
                .apply_workspace_intent(EditIntent::UpdateRootSetting(after.clone()))
                .is_some(),
            HistoryEntry::RulePrototype { rule_id, after, .. } => {
                if let Some(session) = self.snapshot.as_mut() {
                    session
                        .prototype
                        .rule_extras
                        .insert(*rule_id, after.clone());
                    true
                } else {
                    false
                }
            }
            HistoryEntry::TracePrototype { after, .. } => {
                if let Some(session) = self.snapshot.as_mut() {
                    session.prototype.trace = Some(after.clone());
                    true
                } else {
                    false
                }
            }
            HistoryEntry::HeaderAdd {
                rule_id,
                key,
                condition,
                current_id,
            } => {
                let outcome = self.apply_workspace_intent(EditIntent::AddHeaderCondition {
                    rule_id: *rule_id,
                    condition: condition.clone(),
                    key: key.clone(),
                });
                if let Some(receipt) = outcome.and_then(|outcome| {
                    outcome
                        .creations
                        .into_iter()
                        .find(|receipt| receipt.kind == WorkspaceNodeKind::HeaderCondition)
                }) {
                    let old_id = *current_id;
                    *current_id = receipt.new_id;
                    self.apply_history_id_map(&std::collections::HashMap::from([(
                        old_id,
                        receipt.new_id,
                    )]));
                    true
                } else {
                    false
                }
            }
            HistoryEntry::HeaderUpdate {
                current_id, after, ..
            } => self
                .apply_workspace_intent(EditIntent::UpdateHeaderCondition {
                    id: *current_id,
                    condition: after.clone(),
                })
                .is_some(),
            HistoryEntry::HeaderRemove { current_id, .. } => self
                .apply_workspace_intent(EditIntent::RemoveHeaderCondition { id: *current_id })
                .is_some(),
            HistoryEntry::HeadersClear { entries, .. } => self
                .apply_workspace_transaction(
                    entries
                        .iter()
                        .map(|entry| EditIntent::RemoveHeaderCondition { id: entry.3 })
                        .collect(),
                )
                .is_some(),
            HistoryEntry::BodyAdd {
                rule_id,
                key,
                condition,
                current_id,
            } => {
                let outcome = self.apply_workspace_intent(EditIntent::AddBodyCondition {
                    rule_id: *rule_id,
                    condition: condition.clone(),
                    key: key.clone(),
                });
                if let Some(receipt) = outcome.and_then(|outcome| {
                    outcome
                        .creations
                        .into_iter()
                        .find(|receipt| receipt.kind == WorkspaceNodeKind::BodyCondition)
                }) {
                    let old_id = *current_id;
                    *current_id = receipt.new_id;
                    self.apply_history_id_map(&std::collections::HashMap::from([(
                        old_id,
                        receipt.new_id,
                    )]));
                    true
                } else {
                    false
                }
            }
            HistoryEntry::BodyUpdate {
                current_id, after, ..
            } => self
                .apply_workspace_intent(EditIntent::UpdateBodyCondition {
                    id: *current_id,
                    condition: after.clone(),
                })
                .is_some(),
            HistoryEntry::BodyRemove { current_id, .. } => self
                .apply_workspace_intent(EditIntent::RemoveBodyCondition { id: *current_id })
                .is_some(),
            HistoryEntry::BodiesClear { entries, .. } => self
                .apply_workspace_transaction(
                    entries
                        .iter()
                        .map(|entry| EditIntent::RemoveBodyCondition { id: entry.3 })
                        .collect(),
                )
                .is_some(),
            HistoryEntry::AddedSubtree {
                archive,
                current_root,
                bindings,
                prototypes,
            } => self.restore_history_subtree(archive.clone(), current_root, bindings, prototypes),
            HistoryEntry::RemovedSubtree {
                archive,
                current_root,
                ..
            } => {
                let intent = match archive
                    .nodes()
                    .iter()
                    .find(|node| node.old_id == archive.former_root())
                    .map(|node| node.payload.kind())
                {
                    Some(WorkspaceNodeKind::RuleSet) => EditIntent::RemoveRuleSet {
                        id: RuleSetId(*current_root),
                    },
                    Some(WorkspaceNodeKind::Rule) => EditIntent::DeleteRule { id: *current_root },
                    _ => return,
                };
                self.apply_workspace_intent(intent).is_some()
            }
        };
        if success {
            self.sync_history_drafts(&command);
        }
        if let Some(session) = self.snapshot.as_mut() {
            if success {
                session.undo_stack.push(command);
                self.undo_banner_dismissed = false;
            } else if !session.faulted {
                session.redo_stack.push(command);
            }
        }
    }

    fn apply_rule_match_compensation(
        &mut self,
        id: NodeId,
        rule_match: apimokka_model::RuleMatch,
    ) -> bool {
        let Some(mut rule) = self.current_rule_edit(id) else {
            return false;
        };
        rule.rule_match = rule_match;
        self.apply_workspace_intent(EditIntent::UpdateRule { id, rule })
            .is_some()
    }

    fn sync_root_setting_draft(&mut self, key: WorkspaceRootKey) {
        let Some(session) = self.snapshot.as_mut() else {
            return;
        };
        match key {
            WorkspaceRootKey::ListenerIpAddress => {
                session.root_drafts.listener_ip = session.root_settings.listener_ip.clone();
            }
            WorkspaceRootKey::ListenerPort => {
                session.root_drafts.listener_port = session.root_settings.listener_port.to_string();
            }
            WorkspaceRootKey::LogFile => {
                session.root_drafts.log_file = session.root_settings.log_file.clone();
            }
            _ => {}
        }
    }

    /// Undo and redo restore the whole group the entry carries, so every field
    /// of it is re-rendered and the group's rejection goes with the text it
    /// was about. It takes no field: a re-render that cannot be narrowed
    /// cannot leave a sibling stale (task 052, D-51).
    fn sync_rule_match_draft(&mut self, rule_id: NodeId) {
        let projected = self.snapshot.as_ref().and_then(|session| {
            let canonical = session.latest().rule(rule_id)?.rule_match();
            Some((
                canonical.url_path().unwrap_or_default().to_owned(),
                canonical.url_path_op(),
                canonical.method().unwrap_or_default().to_owned(),
            ))
        });
        if let (Some((url_path, url_path_op, method)), Some(draft)) = (
            projected,
            self.snapshot
                .as_mut()
                .and_then(|session| session.rule_drafts.get_mut(&rule_id)),
        ) {
            draft.payload.url_path = url_path;
            draft.payload.url_path_op = url_path_op;
            draft.payload.method = method;
        }
        self.clear_operation_problem(TransientOperation::RuleMatch { rule_id });
    }

    /// The respond group, whole, for the reason `sync_rule_match_draft` gives.
    fn sync_respond_draft(&mut self, rule_id: NodeId) {
        let projected = self.snapshot.as_ref().and_then(|session| {
            let respond = session.latest().rule(rule_id)?.respond();
            let mode = if respond.file_path().is_some() {
                apimokka_model::snapshot::RespondMode::ServeFile
            } else {
                apimokka_model::snapshot::RespondMode::InlineText
            };
            Some((
                apimokka_model::respond::RespondPayload {
                    mode,
                    text: respond.text().unwrap_or_default().to_owned(),
                    file_path: respond
                        .file_path()
                        .map(|path| path.as_str().to_owned())
                        .unwrap_or_default(),
                    status: respond.status().unwrap_or_default().to_owned(),
                    delay_milliseconds: respond.delay_milliseconds().unwrap_or_default(),
                },
                respond
                    .delay_milliseconds()
                    .map(|delay| delay.to_string())
                    .unwrap_or_default(),
            ))
        });
        if let (Some((respond, delay)), Some(draft)) = (
            projected,
            self.snapshot
                .as_mut()
                .and_then(|session| session.rule_drafts.get_mut(&rule_id)),
        ) {
            draft.payload.respond.mode = respond.mode;
            draft.payload.respond.text = respond.text;
            draft.payload.respond.file_path = respond.file_path;
            draft.payload.respond.status = respond.status;
            draft.payload.respond.delay_milliseconds = respond.delay_milliseconds;
            draft.response_delay = delay;
        }
        self.clear_operation_problem(TransientOperation::Respond { rule_id });
    }

    /// Undo and redo restore a stored number, so the text typed over it goes,
    /// and with it the message about that text. The other field keeps its own.
    fn sync_per_rule_draft(
        &mut self,
        rule_id: NodeId,
        before: &RulePrototype,
        after: &RulePrototype,
    ) {
        let field = if before.weight != after.weight {
            PerRuleNumber::Weight
        } else {
            PerRuleNumber::Priority
        };
        if let Some(draft) = self
            .snapshot
            .as_mut()
            .and_then(|session| session.rule_drafts.get_mut(&rule_id))
        {
            match field {
                PerRuleNumber::Weight => draft.weight_text = None,
                PerRuleNumber::Priority => draft.priority_text = None,
            }
        }
        self.clear_operation_problem(TransientOperation::PerRule { rule_id, field });
    }

    fn header_parent(&self, condition_id: NodeId) -> Option<NodeId> {
        self.snapshot
            .as_ref()?
            .latest()
            .rules()
            .iter()
            .find_map(|rule| {
                rule.conditions()
                    .headers
                    .iter()
                    .any(|condition| condition.id == condition_id)
                    .then_some(rule.rule_id())
            })
    }

    fn body_parent(&self, condition_id: NodeId) -> Option<NodeId> {
        self.snapshot
            .as_ref()?
            .latest()
            .rules()
            .iter()
            .find_map(|rule| {
                rule.conditions()
                    .body
                    .iter()
                    .any(|condition| condition.id == condition_id)
                    .then_some(rule.rule_id())
            })
    }

    fn sync_header_history_item(
        &mut self,
        rule_id: NodeId,
        condition_id: NodeId,
        preferred_index: Option<usize>,
    ) {
        let projected = self.snapshot.as_ref().and_then(|session| {
            let canonical = session.latest().rule(rule_id)?;
            let position = canonical
                .conditions()
                .headers
                .iter()
                .position(|condition| condition.id == condition_id)?;
            let payload = session
                .find_rule(rule_id)?
                .1
                .payload
                .headers
                .get(position)?
                .clone();
            Some((position, payload))
        });
        let Some(draft) = self
            .snapshot
            .as_mut()
            .and_then(|session| session.rule_drafts.get_mut(&rule_id))
        else {
            return;
        };
        let draft_position = draft
            .header_bindings
            .iter()
            .position(|binding| *binding == DraftBinding::Existing(condition_id));
        match (projected, draft_position) {
            (Some((_, payload)), Some(index)) => draft.payload.headers[index] = payload,
            (Some((canonical_index, payload)), None) => {
                let index = preferred_index
                    .unwrap_or(canonical_index)
                    .min(draft.payload.headers.len());
                draft.payload.headers.insert(index, payload);
                draft
                    .header_bindings
                    .insert(index, DraftBinding::Existing(condition_id));
            }
            (None, Some(index)) => {
                draft.payload.headers.remove(index);
                draft.header_bindings.remove(index);
            }
            (None, None) => {}
        }
    }

    fn sync_body_history_item(
        &mut self,
        rule_id: NodeId,
        condition_id: NodeId,
        preferred_index: Option<usize>,
    ) {
        let projected = self.snapshot.as_ref().and_then(|session| {
            let canonical = session.latest().rule(rule_id)?;
            let position = canonical
                .conditions()
                .body
                .iter()
                .position(|condition| condition.id == condition_id)?;
            let payload = session
                .find_rule(rule_id)?
                .1
                .payload
                .body
                .get(position)?
                .clone();
            Some((position, payload))
        });
        let Some(draft) = self
            .snapshot
            .as_mut()
            .and_then(|session| session.rule_drafts.get_mut(&rule_id))
        else {
            return;
        };
        let draft_position = draft
            .body_bindings
            .iter()
            .position(|binding| *binding == DraftBinding::Existing(condition_id));
        match (projected, draft_position) {
            (Some((_, payload)), Some(index)) => draft.payload.body[index] = payload,
            (Some((canonical_index, payload)), None) => {
                let index = preferred_index
                    .unwrap_or(canonical_index)
                    .min(draft.payload.body.len());
                draft.payload.body.insert(index, payload);
                draft
                    .body_bindings
                    .insert(index, DraftBinding::Existing(condition_id));
            }
            (None, Some(index)) => {
                draft.payload.body.remove(index);
                draft.body_bindings.remove(index);
            }
            (None, None) => {}
        }
    }

    fn sync_history_drafts(&mut self, command: &HistoryEntry) {
        match command {
            HistoryEntry::RuleMatch { rule_id, .. } => {
                self.sync_rule_match_draft(*rule_id);
            }
            HistoryEntry::Respond { rule_id, .. } => {
                self.sync_respond_draft(*rule_id);
            }
            HistoryEntry::RootSetting { before, .. } => {
                self.sync_root_setting_draft(before.key());
            }
            HistoryEntry::HeaderAdd {
                rule_id,
                current_id,
                ..
            } => self.sync_header_history_item(*rule_id, *current_id, None),
            HistoryEntry::HeaderUpdate { current_id, .. } => {
                if let Some(rule_id) = self.header_parent(*current_id) {
                    self.sync_header_history_item(rule_id, *current_id, None);
                }
            }
            HistoryEntry::HeaderRemove {
                rule_id,
                index,
                current_id,
                ..
            } => self.sync_header_history_item(*rule_id, *current_id, Some(*index)),
            HistoryEntry::HeadersClear { rule_id, entries } => {
                for (index, _, _, current_id) in entries {
                    self.sync_header_history_item(*rule_id, *current_id, Some(*index));
                }
            }
            HistoryEntry::BodyAdd {
                rule_id,
                current_id,
                ..
            } => self.sync_body_history_item(*rule_id, *current_id, None),
            HistoryEntry::BodyUpdate { current_id, .. } => {
                if let Some(rule_id) = self.body_parent(*current_id) {
                    self.sync_body_history_item(rule_id, *current_id, None);
                }
            }
            HistoryEntry::BodyRemove {
                rule_id,
                index,
                current_id,
                ..
            } => self.sync_body_history_item(*rule_id, *current_id, Some(*index)),
            HistoryEntry::BodiesClear { rule_id, entries } => {
                for (index, _, _, current_id) in entries {
                    self.sync_body_history_item(*rule_id, *current_id, Some(*index));
                }
            }
            HistoryEntry::RulePrototype {
                rule_id,
                before,
                after,
            } => self.sync_per_rule_draft(*rule_id, before, after),
            // No draft follows a fallback save: undo restores `saved` only,
            // and the user's typing stays exactly as typed.
            HistoryEntry::FallbackSave { .. }
            | HistoryEntry::MoveRule { .. }
            | HistoryEntry::TracePrototype { .. }
            | HistoryEntry::AddedSubtree { .. }
            | HistoryEntry::RemovedSubtree { .. } => {}
        }
    }

    fn restore_headers(
        &mut self,
        rule_id: NodeId,
        entries: &mut [(
            usize,
            apimokka_model::SemanticCreationKey,
            apimokka_model::HeaderCondition,
            NodeId,
        )],
    ) -> bool {
        let Some(canonical) = self
            .snapshot
            .as_ref()
            .and_then(|session| session.latest().rule(rule_id))
            .cloned()
        else {
            return false;
        };
        let mut headers = canonical
            .conditions()
            .headers
            .iter()
            .map(|condition| ConditionEdit::Existing {
                id: condition.id,
                condition: condition.condition.clone(),
            })
            .collect::<Vec<_>>();
        for (index, key, condition, _) in entries.iter() {
            headers.insert(
                (*index).min(headers.len()),
                ConditionEdit::Create {
                    key: key.clone(),
                    condition: condition.clone(),
                },
            );
        }
        let Some(mut rule) = self.current_rule_edit(rule_id) else {
            return false;
        };
        rule.headers = CollectionEdit::Replace(headers);
        let Some(outcome) =
            self.apply_workspace_intent(EditIntent::UpdateRule { id: rule_id, rule })
        else {
            return false;
        };
        let mut rebound = std::collections::HashMap::new();
        for (_, key, _, current_id) in entries.iter_mut() {
            let Some(receipt) = outcome.creations.iter().find(|receipt| {
                receipt.key == *key && receipt.kind == WorkspaceNodeKind::HeaderCondition
            }) else {
                return false;
            };
            rebound.insert(*current_id, receipt.new_id);
            *current_id = receipt.new_id;
        }
        self.apply_history_id_map(&rebound);
        true
    }

    fn restore_history_subtree(
        &mut self,
        archive: apimokka_model::ArchivedSubtree,
        current_root: &mut NodeId,
        bindings: &mut [(NodeId, NodeId)],
        prototypes: &[(NodeId, workspace_session::RulePrototype)],
    ) -> bool {
        let former_root = archive.former_root();
        let root_kind = archive
            .nodes()
            .iter()
            .find(|node| node.old_id == former_root)
            .map(|node| node.payload.kind());
        let Some(outcome) = self.apply_workspace_intent(EditIntent::RestoreSubtree { archive })
        else {
            return false;
        };
        let Some(root) = outcome
            .rebound_nodes
            .iter()
            .find(|rebind| rebind.old_id == former_root)
        else {
            return false;
        };
        let rebound_current = bindings
            .iter()
            .filter_map(|(archive_id, current_id)| {
                outcome
                    .rebound_nodes
                    .iter()
                    .find(|rebind| rebind.old_id == *archive_id)
                    .map(|rebind| (*current_id, rebind.new_id))
            })
            .collect::<std::collections::HashMap<_, _>>();
        for (archive_id, current_id) in bindings.iter_mut() {
            if let Some(new_id) = outcome
                .rebound_nodes
                .iter()
                .find(|rebind| rebind.old_id == *archive_id)
                .map(|rebind| rebind.new_id)
            {
                *current_id = new_id;
            }
        }
        *current_root = root.new_id;
        match root_kind {
            Some(WorkspaceNodeKind::Rule) => {
                if let Some(parent) = self.snapshot.as_ref().and_then(|session| {
                    session
                        .find_rule(root.new_id)
                        .map(|(rule_set, _)| rule_set.id)
                }) {
                    self.selection.select_rule(root.new_id, parent);
                }
            }
            Some(WorkspaceNodeKind::RuleSet) => {
                self.selection.select_rule_set(RuleSetId(root.new_id));
            }
            _ => {}
        }
        self.apply_history_id_map(&rebound_current);
        if let Some(session) = self.snapshot.as_mut() {
            for (old_id, prototype) in prototypes {
                if let Some(new_id) = outcome
                    .rebound_nodes
                    .iter()
                    .find(|rebind| rebind.old_id == *old_id)
                    .map(|rebind| rebind.new_id)
                {
                    session
                        .prototype
                        .rule_extras
                        .insert(new_id, prototype.clone());
                }
            }
        }
        true
    }

    fn apply_history_id_map(&mut self, map: &std::collections::HashMap<NodeId, NodeId>) {
        let Some(session) = self.snapshot.as_mut() else {
            return;
        };
        if let Some(rule) = self.selection.rule.and_then(|id| map.get(&id).copied()) {
            self.selection.rule = Some(rule);
        }
        if let Some(set) = self
            .selection
            .rule_set
            .and_then(|id| map.get(&id.0).copied())
        {
            self.selection.rule_set = Some(RuleSetId(set));
        }
        let old_drafts = std::mem::take(&mut session.rule_drafts);
        session.rule_drafts = old_drafts
            .into_iter()
            .map(|(id, mut draft)| {
                for binding in draft
                    .header_bindings
                    .iter_mut()
                    .chain(draft.body_bindings.iter_mut())
                {
                    if let DraftBinding::Existing(id) = binding
                        && let Some(new_id) = map.get(id)
                    {
                        *id = *new_id;
                    }
                }
                (map.get(&id).copied().unwrap_or(id), draft)
            })
            .collect();
        let old_extras = std::mem::take(&mut session.prototype.rule_extras);
        session.prototype.rule_extras = old_extras
            .into_iter()
            .map(|(id, value)| (map.get(&id).copied().unwrap_or(id), value))
            .collect();
        for command in session
            .undo_stack
            .iter_mut()
            .chain(session.redo_stack.iter_mut())
        {
            rebind_command(command, map);
        }
    }

    fn restore_bodies(
        &mut self,
        rule_id: NodeId,
        entries: &mut [(
            usize,
            apimokka_model::SemanticCreationKey,
            apimokka_model::BodyCondition,
            NodeId,
        )],
    ) -> bool {
        let Some(canonical) = self
            .snapshot
            .as_ref()
            .and_then(|session| session.latest().rule(rule_id))
            .cloned()
        else {
            return false;
        };
        let mut body = canonical
            .conditions()
            .body
            .iter()
            .map(|condition| ConditionEdit::Existing {
                id: condition.id,
                condition: condition.condition.clone(),
            })
            .collect::<Vec<_>>();
        for (index, key, condition, _) in entries.iter() {
            body.insert(
                (*index).min(body.len()),
                ConditionEdit::Create {
                    key: key.clone(),
                    condition: condition.clone(),
                },
            );
        }
        let Some(mut rule) = self.current_rule_edit(rule_id) else {
            return false;
        };
        rule.body = CollectionEdit::Replace(body);
        let Some(outcome) =
            self.apply_workspace_intent(EditIntent::UpdateRule { id: rule_id, rule })
        else {
            return false;
        };
        let mut rebound = std::collections::HashMap::new();
        for (_, key, _, current_id) in entries.iter_mut() {
            let Some(receipt) = outcome.creations.iter().find(|receipt| {
                receipt.key == *key && receipt.kind == WorkspaceNodeKind::BodyCondition
            }) else {
                return false;
            };
            rebound.insert(*current_id, receipt.new_id);
            *current_id = receipt.new_id;
        }
        self.apply_history_id_map(&rebound);
        true
    }

    fn archive_rule(&mut self, rule_id: NodeId) -> Option<apimokka_model::ArchivedSubtree> {
        let (parent, insertion_index, canonical) = {
            let session = self.snapshot.as_ref()?;
            let (set, _) = session.find_rule(rule_id)?;
            let index = set.rules.iter().position(|rule| rule.id == rule_id)?;
            (set.id, index, session.latest().rule(rule_id)?.clone())
        };
        let session = self.snapshot.as_mut()?;
        let mut nodes = vec![apimokka_model::ArchivedNode {
            old_id: rule_id,
            parent: None,
            key: session.creation_key("archive-rule"),
            payload: apimokka_model::ArchivedNodePayload::Rule(RuleEditPayload {
                rule_match: canonical.rule_match().clone(),
                headers: CollectionEdit::Preserve,
                body: CollectionEdit::Preserve,
                respond: canonical.respond().clone(),
            }),
        }];
        nodes.extend(canonical.conditions().headers.iter().map(|condition| {
            apimokka_model::ArchivedNode {
                old_id: condition.id,
                parent: Some(rule_id),
                key: session.creation_key("archive-header"),
                payload: apimokka_model::ArchivedNodePayload::HeaderCondition(
                    condition.condition.clone(),
                ),
            }
        }));
        nodes.extend(canonical.conditions().body.iter().map(|condition| {
            apimokka_model::ArchivedNode {
                old_id: condition.id,
                parent: Some(rule_id),
                key: session.creation_key("archive-body"),
                payload: apimokka_model::ArchivedNodePayload::BodyCondition(
                    condition.condition.clone(),
                ),
            }
        }));
        apimokka_model::ArchivedSubtree::new(
            rule_id,
            apimokka_model::RestorePlacement::Rule {
                parent,
                insertion_index,
            },
            nodes,
        )
        .ok()
    }

    fn subtree_prototypes(
        &self,
        archive: &apimokka_model::ArchivedSubtree,
    ) -> Vec<(NodeId, workspace_session::RulePrototype)> {
        let Some(session) = self.snapshot.as_ref() else {
            return Vec::new();
        };
        archive
            .nodes()
            .iter()
            .filter(|node| node.payload.kind() == WorkspaceNodeKind::Rule)
            .filter_map(|node| {
                session
                    .prototype
                    .rule_extras
                    .get(&node.old_id)
                    .cloned()
                    .map(|prototype| (node.old_id, prototype))
            })
            .collect()
    }

    fn archive_rule_set(&mut self, set_id: RuleSetId) -> Option<apimokka_model::ArchivedSubtree> {
        let (insertion_index, path, rules) = {
            let session = self.snapshot.as_ref()?;
            let index = session.rule_sets.iter().position(|set| set.id == set_id)?;
            let set = &session.rule_sets[index];
            let rules = set
                .rules
                .iter()
                .map(|rule| session.latest().rule(rule.id).cloned())
                .collect::<Option<Vec<_>>>()?;
            (index, parse_rule_set_path(&set.file.path).ok()?, rules)
        };
        let session = self.snapshot.as_mut()?;
        let mut nodes = vec![apimokka_model::ArchivedNode {
            old_id: set_id.0,
            parent: None,
            key: session.creation_key("archive-rule-set"),
            payload: apimokka_model::ArchivedNodePayload::RuleSet { path },
        }];
        for canonical in rules {
            let rule_id = canonical.rule_id();
            nodes.push(apimokka_model::ArchivedNode {
                old_id: rule_id,
                parent: Some(set_id.0),
                key: session.creation_key("archive-rule"),
                payload: apimokka_model::ArchivedNodePayload::Rule(RuleEditPayload {
                    rule_match: canonical.rule_match().clone(),
                    headers: CollectionEdit::Preserve,
                    body: CollectionEdit::Preserve,
                    respond: canonical.respond().clone(),
                }),
            });
            nodes.extend(canonical.conditions().headers.iter().map(|condition| {
                apimokka_model::ArchivedNode {
                    old_id: condition.id,
                    parent: Some(rule_id),
                    key: session.creation_key("archive-header"),
                    payload: apimokka_model::ArchivedNodePayload::HeaderCondition(
                        condition.condition.clone(),
                    ),
                }
            }));
            nodes.extend(canonical.conditions().body.iter().map(|condition| {
                apimokka_model::ArchivedNode {
                    old_id: condition.id,
                    parent: Some(rule_id),
                    key: session.creation_key("archive-body"),
                    payload: apimokka_model::ArchivedNodePayload::BodyCondition(
                        condition.condition.clone(),
                    ),
                }
            }));
        }
        apimokka_model::ArchivedSubtree::new(
            set_id.0,
            apimokka_model::RestorePlacement::RuleSetRoot { insertion_index },
            nodes,
        )
        .ok()
    }

    /// Global save runs the workspace port first, then commits fallback
    /// drafts in canonical byte order only after workspace success.
    fn save_workspace_and_fallbacks(&mut self) -> Option<GlobalSaveCompletion> {
        self.save_workspace_and_fallbacks_with(|_, _, _| Ok(()))
    }

    fn save_workspace_and_fallbacks_with<F>(
        &mut self,
        mut write_fallback: F,
    ) -> Option<GlobalSaveCompletion>
    where
        F: FnMut(&str, &str, &str) -> Result<(), FallbackSaveError>,
    {
        if self
            .snapshot
            .as_ref()
            .is_some_and(|session| session.faulted)
        {
            self.enter_session_fault_if_any();
            return None;
        }
        self.notice = None;
        self.notice_replaces_rejection = false;
        let mut dirty_fallback_keys: Vec<String> = self
            .fallback_drafts
            .keys()
            .filter(|path| self.is_fallback_dirty(path))
            .cloned()
            .collect();
        dirty_fallback_keys.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
        let selection_target = self.capture_selection_target();
        let session = self.snapshot.as_mut()?;
        // Task 071: a save ends the run of typing it interrupts.
        session.undo_run_open = false;
        // MK-064: read before the save, from the one predicate. The save
        // writes what is stored and leaves every draft alone, so the list is
        // the same after it.
        let unapplied = session.unapplied_fields();
        let mut entry_pushed = false;
        let result = session.save();
        let (workspace, fallback) = match result {
            workspace_session::SessionSaveResult::Saved(workspace) => {
                self.reconcile_selection(selection_target);
                if self.transient_problem_kind == Some(TransientProblemKind::Save) {
                    self.clear_transient_problem();
                }
                let mut written_keys = Vec::new();
                let mut commits = Vec::new();
                let mut fallback_failure = None;
                for (index, key) in dirty_fallback_keys.iter().enumerate() {
                    let commit = self.fallback_commit(key);
                    match write_fallback(key, &commit.content_after, &commit.status_after) {
                        Ok(()) => {
                            self.commit_fallback_values(
                                key,
                                commit.content_after.clone(),
                                commit.status_after.clone(),
                            );
                            written_keys.push(key.clone());
                            commits.push(commit);
                        }
                        Err(cause) => {
                            fallback_failure = Some((index, cause));
                            break;
                        }
                    }
                }
                // One entry for the whole save, and only for what was written.
                entry_pushed = !commits.is_empty();
                if entry_pushed {
                    self.push_undo(HistoryEntry::FallbackSave { files: commits });
                }
                let fallback = if let Some((index, cause)) = fallback_failure {
                    FallbackSaveReport::Failed {
                        written_keys,
                        failure: FallbackSaveFailure {
                            key: dirty_fallback_keys[index].clone(),
                            cause,
                        },
                        remaining_keys: dirty_fallback_keys[index..].to_vec(),
                    }
                } else {
                    FallbackSaveReport::Completed { written_keys }
                };
                (workspace, fallback)
            }
            workspace_session::SessionSaveResult::SaveFailure(workspace) => {
                self.reconcile_selection(selection_target);
                (
                    workspace,
                    FallbackSaveReport::NotEntered {
                        reason: FallbackSkipReason::WorkspaceFailed,
                        remaining_keys: dirty_fallback_keys,
                    },
                )
            }
            workspace_session::SessionSaveResult::ContractFault(workspace) => {
                self.reconcile_selection(selection_target);
                self.enter_session_fault_if_any();
                (
                    workspace,
                    FallbackSaveReport::NotEntered {
                        reason: FallbackSkipReason::WorkspaceContractFault,
                        remaining_keys: dirty_fallback_keys,
                    },
                )
            }
            workspace_session::SessionSaveResult::AlreadyFaulted => {
                self.enter_session_fault_if_any();
                return None;
            }
        };
        let report = GlobalSaveReport {
            workspace,
            fallback,
            unapplied,
            entry_pushed,
        };
        let completion = report.completion();
        let integrity_fault = matches!(
            &report.workspace.integrity,
            SaveIntegrity::ContractFault { .. }
        );
        self.last_save_report = Some(report);
        if completion != GlobalSaveCompletion::Complete {
            self.drawer = Some(DrawerMode::SaveDiff);
            if integrity_fault {
                self.present_save_integrity_problem();
            } else {
                self.present_global_save_problem(completion);
            }
        }
        self.recompute_dirty();
        Some(completion)
    }

    fn present_save_integrity_problem(&mut self) {
        let SaveIntegrity::ContractFault {
            reason,
            progress_trust,
        } = &self
            .last_save_report
            .as_ref()
            .expect("save integrity problem requires a stored report")
            .workspace
            .integrity
        else {
            return;
        };
        let recovery = match progress_trust {
            ProgressTrust::Verified => Key::ProblemDetailSaveContractVerified,
            ProgressTrust::Unverified => Key::ProblemDetailSaveContractUnverified,
        };
        self.transient_problem_kind = Some(TransientProblemKind::PostCommitContract);
        self.transient_problem_operation = None;
        self.last_problem = Some(
            apimokka_model::FriendlyProblem::new(
                self.t(Key::ProblemTitleWorkspaceReload),
                self.t(recovery),
                None,
            )
            .with_technical(reason.clone()),
        );
    }

    fn present_global_save_problem(&mut self, completion: GlobalSaveCompletion) {
        let (summary, recovery, technical) = match self
            .last_save_report
            .as_ref()
            .expect("save problem requires a stored report")
        {
            GlobalSaveReport {
                workspace:
                    WorkspaceSaveReport {
                        progress: WorkspaceSaveProgress::Failed { cause, .. },
                        ..
                    },
                ..
            } => (
                Key::ProblemTitleWorkspaceSave,
                Key::ProblemDetailWorkspaceSave,
                cause.detail().to_owned(),
            ),
            GlobalSaveReport {
                fallback: FallbackSaveReport::Failed { failure, .. },
                ..
            } => (
                Key::ProblemTitleFallbackSave,
                Key::ProblemDetailFallbackSave,
                failure.cause.detail().to_owned(),
            ),
            _ => (
                Key::ProblemTitleSaveIncomplete,
                Key::ProblemDetailSaveIncomplete,
                format!("global save completion: {completion:?}"),
            ),
        };
        self.transient_problem_kind = Some(TransientProblemKind::Save);
        self.transient_problem_operation = None;
        self.last_problem = Some(
            apimokka_model::FriendlyProblem::new(self.t(summary), self.t(recovery), None)
                .with_technical(technical),
        );
    }

    // ── MK-038 fallback lifecycle helpers ─────────────────────────────────

    /// Normalised text comparison: trailing newline differences are not edits.
    fn normalize(s: &str) -> &str {
        s.strip_suffix('\n').unwrap_or(s)
    }

    /// dirty(path) := draft != saved (content or status code).
    pub fn is_fallback_dirty(&self, path: &str) -> bool {
        let content_dirty = match (
            self.fallback_drafts.get(path),
            self.fallback_saved.get(path),
        ) {
            (Some(draft), Some(saved)) => Self::normalize(&draft.text()) != Self::normalize(saved),
            (Some(draft), None) => !draft.text().trim().is_empty(),
            _ => false,
        };
        let status_dirty = match (
            self.fallback_status_draft.get(path),
            self.fallback_status_saved.get(path),
        ) {
            (Some(d), Some(s)) => d != s,
            (Some(d), None) => d != "200 OK",
            _ => false,
        };
        content_dirty || status_dirty
    }

    /// json_valid(path) := the draft parses as JSON. Warns, never blocks.
    pub fn fallback_json_valid(&self, path: &str) -> bool {
        self.fallback_drafts
            .get(path)
            .map(|c| serde_json::from_str::<serde_json::Value>(&c.text()).is_ok())
            .unwrap_or(true)
    }

    /// What saving `path` now would change: `saved ← draft`, with what it
    /// overwrites kept for undo. Takes effect on next request; no server
    /// reload required for fallback files.
    fn fallback_commit(&self, path: &str) -> FallbackCommit {
        let content_after = self
            .fallback_drafts
            .get(path)
            .map(|draft| draft.text())
            .unwrap_or_default();
        let status_after = self
            .fallback_status_draft
            .get(path)
            .cloned()
            .or_else(|| self.fallback_status_saved.get(path).cloned())
            .unwrap_or_else(|| "200 OK".into());
        FallbackCommit {
            path: path.to_owned(),
            content_before: self.fallback_saved.get(path).cloned().unwrap_or_default(),
            status_before: self
                .fallback_status_saved
                .get(path)
                .cloned()
                .unwrap_or_else(|| "200 OK".into()),
            content_after,
            status_after,
        }
    }

    fn commit_fallback_values(&mut self, path: &str, content: String, status: String) {
        self.fallback_saved.insert(path.to_string(), content);
        self.fallback_status_saved.insert(path.to_string(), status);
    }

    /// Recompute the top-bar dirty counter: dirty rule files + dirty
    /// fallback files. Derived, never event-counted.
    fn recompute_dirty(&mut self) {
        let rule_dirty = self
            .snapshot
            .as_ref()
            .map(|s| s.latest().dirty_files().len())
            .unwrap_or(0);
        let fallback_dirty = self
            .fallback_drafts
            .keys()
            .filter(|p| self.is_fallback_dirty(p))
            .count();
        self.dirty_count = rule_dirty + fallback_dirty;
    }

    /// Discard what the drawer lists (task 070, D-24): the workspace files
    /// through the port's revert, and the fallback drafts to their saved
    /// baselines. One action, both kinds of change, so the button means what
    /// the list above it says.
    fn discard_all_changes(&mut self) {
        let selection_target = self.capture_selection_target();
        if let Some(session) = self.snapshot.as_mut() {
            if session.revert_unsaved() {
                self.reconcile_selection(selection_target);
                // A refusal that was about a draft the revert just dropped
                // would now be pointing at nothing.
                if self.transient_problem_kind == Some(TransientProblemKind::Operation) {
                    self.clear_transient_problem();
                }
            } else {
                self.enter_session_fault_if_any();
            }
        }
        let dirty_paths: Vec<String> = self
            .fallback_drafts
            .keys()
            .filter(|p| self.is_fallback_dirty(p))
            .cloned()
            .collect();
        for path in dirty_paths {
            let saved = self.fallback_saved.get(&path).cloned().unwrap_or_default();
            self.fallback_drafts.insert(
                path.clone(),
                iced::widget::text_editor::Content::with_text(&saved),
            );
            let status = self
                .fallback_status_saved
                .get(&path)
                .cloned()
                .unwrap_or_else(|| "200 OK".into());
            self.fallback_status_draft.insert(path, status);
        }
        self.recompute_dirty();
    }

    fn trigger_reload(&mut self) {
        self.recompute_dirty();
    }

    fn trigger_restart(&mut self) {
        self.recompute_dirty();
    }

    /// The wizard's port text as a port, by the one definition of a valid
    /// listener port: the mapping the Settings field and the save already use.
    fn wizard_port_checked(&self) -> Result<u16, FieldError> {
        let value = self
            .wizard
            .port
            .trim()
            .parse::<i64>()
            .map_err(|_| FieldError::new("root_value", FieldErrorKind::InvalidInteger))?;
        map_root_setting(
            WorkspaceRootKey::ListenerPort,
            WorkspaceEditValue::Integer(value),
        )?;
        u16::try_from(value)
            .map_err(|_| FieldError::new("root_value", FieldErrorKind::ValueOutOfRange))
    }

    /// D-47: the port that will create the workspace, or `None`. When it
    /// cannot, the Server section opens and the port's own sentence stands
    /// under the field; nothing is created and nothing is substituted.
    fn wizard_port_or_refuse(&mut self) -> Option<u16> {
        match self.wizard_port_checked() {
            Ok(port) => {
                self.wizard.port_problem = None;
                Some(port)
            }
            Err(error) => {
                self.wizard.port_problem = Some(rejection_text::reason_key(
                    rejection_text::ReasonSubject::Root(WorkspaceRootKey::ListenerPort),
                    &error.kind,
                ));
                self.wizard.section_open[0] = true;
                None
            }
        }
    }

    fn create_workspace_from_wizard(&mut self) {
        let name = if self.wizard.name.trim().is_empty() {
            "my-mock".to_string()
        } else {
            self.wizard.name.trim().to_string()
        };
        let host = if self.wizard.host.trim().is_empty() {
            "127.0.0.1".to_string()
        } else {
            self.wizard.host.trim().to_string()
        };
        // D-47: there is no fallback port. The Create handler has already
        // refused a bad one; this is the same check at the point of use, so a
        // route that skips the handler (the confirm dialog) cannot create on
        // a port the user did not type.
        let Some(port) = self.wizard_port_or_refuse() else {
            return;
        };
        let tls = self.wizard.tls;
        let seed = match self.wizard.starter {
            WizardStarter::Empty => mock::blank_workspace(&name, &host, port, tls),
            WizardStarter::Minimal => mock::minimal_workspace(&name, &host, port, tls),
            WizardStarter::ShopApi => {
                let mut workspace = mock::shop_api_canonical_seed();
                workspace.meta.name = name.clone();
                workspace.meta.path = format!("~/{name}/apimock.toml");
                workspace.root_settings.listener_ip = host;
                workspace.root_settings.listener_port = port;
                workspace.root_settings.tls_enabled = tls;
                workspace
            }
        };
        // D-61: the folder the user typed is where the workspace is, so it is
        // the path every screen shows. One place, after the seed is built, so
        // the three starters cannot disagree. Text only: nothing is opened,
        // resolved, expanded or checked (we open no files).
        let mut seed = seed;
        if let Some(path) = wizard_config_path(&self.wizard.folder) {
            seed.meta.path = path;
        }
        if !self.install_workspace(seed) {
            return;
        }
        self.view = AppView::Workspace;
        self.tab = WorkspaceTab::Routes;
        self.server_state = ServerState::Stopped;
        self.notice_replaces_rejection = false;
        // One key with two named placeholders, so a translation can reorder
        // them (MK-036); the starter clause is a key of its own.
        let starter = self.t(match self.wizard.starter {
            WizardStarter::Empty => Key::WizardCreatedStarterEmpty,
            WizardStarter::Minimal => Key::WizardCreatedStarterMinimal,
            WizardStarter::ShopApi => Key::WizardCreatedStarterShopApi,
        });
        self.notice = Some(
            self.t(Key::WizardCreatedNotice)
                .replace("{name}", &name)
                .replace("{starter}", starter),
        );
    }

    // ── MK-023 slice 2 (task 027): the region/cursor keyboard model ────────

    /// Whether a surface with its own, higher-priority keyboard mechanism is
    /// currently on top of the screen. Only the palette is left here now
    /// (task 034): Test Rule moved to `Overlay`/`topmost_overlay` below,
    /// the same way the confirm dialog did in task 033 ("a dialog is a
    /// region"). The palette keeps its own pre-existing mechanism
    /// (arrow-driven filtered list, no `Region` of its own), so `Tab`/
    /// `Shift+Tab` and the arrows must still not reach through it to the
    /// screen underneath. Its own `ArrowUp`/`ArrowDown` arms check
    /// `topmost_overlay() == Some(Overlay::CommandPalette)` first and only
    /// fall through to `move_region_cursor` otherwise, but
    /// `TabPressed`/`ShiftTabPressed` have no such arm of their own —
    /// without it here, `Tab` would move the tab bar's cursor, unseen,
    /// behind an open palette (review finding F1, task 027).
    ///
    /// Task 035 (review's smaller notes): reads `topmost_overlay()` rather
    /// than `self.command_palette.open` directly — not merely cosmetic.
    /// The two agree except when a confirm dialog is raised over an open
    /// palette (`ConfirmDialog` outranks `CommandPalette`); the direct
    /// read would still block on the palette there, so an `ArrowLeft`/
    /// `ArrowRight` could not move within the dialog's own `Cancel`/
    /// `Proceed` pair while it visibly sits on top — the same latent gap
    /// `topmost_overlay`'s own ranking already closed for `Tab`.
    fn blocks_region_navigation(&self) -> bool {
        self.topmost_overlay() == Some(Overlay::CommandPalette)
    }

    /// Every surface that can sit on top of the normal screen at once, in
    /// one fixed precedence (task 034 / D-22): before this, `shell/view.rs`'s
    /// z-order, `regions::order_for`'s override chain, and `EscapePressed`'s
    /// dismissal chain each wrote this precedence out by hand, and they had
    /// drifted — `order_for` ranked the drawer above the path assistant,
    /// the view did not, and the workspace menu had no override at all in
    /// either. This is the one source all three now read.
    ///
    /// `ModePicker` is unconditional and exclusive — nothing else can be
    /// open before an audience mode is chosen. `ConfirmDialog` outranks
    /// everything else: it can be raised over the palette, Test Rule, or
    /// the drawer (`Message::ConfirmRequest` sets it regardless of what
    /// else is open), and it is a safety-critical decision gate (task 026),
    /// not a surface that should ever be left unreachable underneath
    /// something else. `CommandPalette`/`TestRule`/`PathAssistant` keep the
    /// relative order the pre-existing code already used (the palette can
    /// be raised over either of the other two — `Ctrl+K` is a global
    /// accelerator, gated on nothing — and already ranked above both).
    /// `WorkspaceMenu` ranks below every dialog-shaped overlay (its own
    /// menu backdrop — `shell/view.rs`'s `on_close_menus` — already blocks
    /// a click reaching anything behind a dialog, so the two structurally
    /// cannot coexist in the first place) but above `Drawer`: the drawer is
    /// reachable from the palette regardless of what else is open
    /// (`OpenValidationDrawer`/`OpenSaveDiffDrawer` close the palette but
    /// touch nothing else), so opening it from underneath the menu is a
    /// real, deliberate action, and the most recently, deliberately opened
    /// surface is what should win.
    ///
    /// `shell::view::view` renders *only* the topmost overlay's own
    /// construct (dialog, sheet, or header menu) — everything below it
    /// stays open in state but is not drawn this frame — specifically so
    /// this ordering can never disagree with what is visually on top: there
    /// is no second question of which of a `Dialog` and a `Sheet` paints
    /// above the other when both could be populated at once (`snora`'s own
    /// fixed layer order, `header_menu` below `dialog` below `sheet`, would
    /// otherwise make the *last*-opened overlay visually dominant
    /// regardless of this function's own ranking — not reachable once only
    /// one construct is ever attached per frame).
    ///
    /// **Task 035 (D-22, the view dimension).** Slice 9's own version
    /// answered *which overlay state is set*, not *which overlay is
    /// drawn* — and those differ, because `App::view` routes only
    /// `AppView::Workspace` through `shell::view` at all. `TestRule`,
    /// `PathAssistant`, `WorkspaceMenu` and `Drawer` are workspace-only
    /// surfaces (`shell::view::view` is the only place any of their four
    /// `screens::*::view`/`shell::bottom_drawer::view` calls happen), so
    /// reporting one while `self.view` is `Welcome`/`Dashboard`/`Wizard`
    /// named a region nothing on screen shows — MK-023's own central
    /// sentence ("at any moment exactly one region holds the keyboard
    /// cursor") failing, not a rough edge around it. Gated on
    /// `self.view == AppView::Workspace` below, the identical check
    /// `App::view`'s own match already makes to decide whether to call
    /// `shell::view::view` at all — not a second, separately-maintained
    /// list of "which views host these" that could drift from it: there is
    /// exactly one `AppView` variant that does, so one equality test
    /// against the same field covers all four at once, and the only way
    /// this could ever need to change is a new `AppView` variant also
    /// hosting them, at which point `App::view`'s own match needs a new
    /// arm regardless — the same decision, visible in both places, not an
    /// enumerable risk in either alone. `CommandPalette` is included in the
    /// same gate for uniformity, though it is already structurally inert
    /// off the workspace (`Message::ToggleCommandPalette`'s own handler
    /// checks `self.view == AppView::Workspace` before flipping `open` at
    /// all, D-4 option 2), so the gate is redundant-but-harmless for it
    /// specifically, stated here rather than left for a reader to re-derive.
    ///
    /// `ConfirmDialog` is deliberately **not** gated: it is the one overlay
    /// legitimately raised from outside the workspace (`ConfirmRequest`
    /// fires from Dashboard/Wizard row activations too), and `App::view`
    /// now draws it over whichever screen is showing — see
    /// `shell::view::with_confirm_dialog_if_raised`.
    pub(crate) fn topmost_overlay(&self) -> Option<Overlay> {
        if self.audience_mode.is_none() {
            return Some(Overlay::ModePicker);
        }
        if self.confirm_dialog.is_some() {
            return Some(Overlay::ConfirmDialog);
        }
        if self.view != AppView::Workspace {
            return None;
        }
        if self.command_palette.open {
            Some(Overlay::CommandPalette)
        } else if self.test_rule.open {
            Some(Overlay::TestRule)
        } else if self.path_assistant.open {
            Some(Overlay::PathAssistant)
        } else if self.workspace_menu_open {
            Some(Overlay::WorkspaceMenu)
        } else if self.drawer.is_some() {
            Some(Overlay::Drawer)
        } else {
            None
        }
    }

    /// Forces the keyboard cursor onto Test Rule's own entry position
    /// (`Run`) the instant the dialog opens — the same mechanism
    /// `ConfirmRequest` uses for `ConfirmDialog`'s own `Cancel` (see that
    /// handler's own comment for why a forced set is necessary rather
    /// than relying on a later `Tab`). Preserves task 026's oldest
    /// behaviour in this cycle: a bare `Enter` with no prior `Tab` still
    /// runs the dry run.
    fn focus_test_rule_entry(&mut self) {
        self.focused_region = Some(crate::regions::Region::TestRule(
            crate::regions::TestRuleField::Run,
        ));
        self.region_cursor = Some(crate::regions::Cursor::Index(0));
    }

    /// The region actually holding the cursor, re-derived against the
    /// current screen rather than trusted — see `regions` module docs on why
    /// `focused_region` is never read directly outside this function.
    fn valid_focused_region(&self) -> Option<crate::regions::Region> {
        let order = crate::regions::Region::order_for(self);
        self.focused_region.filter(|region| order.contains(region))
    }

    /// Set `region` as focused and place the cursor per task 027 §3.1: on
    /// the region's active item if it has one, otherwise its first item: an
    /// empty region gets no cursor at all. Task 028: for an identity-cursored
    /// region (`uses_identity_cursor`), the computed index is translated into
    /// the identity at that position (`identity_at`) rather than stored
    /// directly — entry always goes through an index first because
    /// `active_index`'s "which item is active" question is answered the same
    /// way regardless of how the result is stored.
    fn enter_region(&mut self, region: crate::regions::Region) {
        let len = region.len(self);
        self.focused_region = Some(region);
        self.region_cursor = if len == 0 {
            None
        } else {
            let index = region.active_index(self).unwrap_or(0).min(len - 1);
            if region.uses_identity_cursor() {
                region.identity_at(self, index)
            } else {
                Some(crate::regions::Cursor::Index(index))
            }
        };
    }

    /// `ArrowUp`/`ArrowDown`'s entry point: a `pick_list` region (task 030
    /// §3) cycles its value in place instead of moving the cursor — the
    /// cursor stays put (the region is always one item) while the
    /// dispatched message changes the underlying data, the only behaviour
    /// iced 0.14 gives a `pick_list` with no keyboard-openable popup. Every
    /// other region moves the cursor as before.
    fn move_region_cursor_or_cycle(&mut self, delta: isize) {
        if let Some(region) = self.valid_focused_region()
            && region.is_value_cycler()
        {
            if let Some(msg) = region.cycle_value(self, delta) {
                self.update(msg);
            }
            return;
        }
        self.move_region_cursor(delta);
    }

    /// `ArrowUp`/`ArrowDown` outside the command palette: moves the cursor
    /// within the currently focused region, saturating at both ends (never
    /// wrapping — matches task 014's mode-picker behaviour exactly, which
    /// this generalises). The first arrow press with no region focused yet
    /// focuses the screen's first region instead of also applying `delta`,
    /// reproducing M9's "the first press selects index 0, in either
    /// direction" behaviour (`palette_keyboard.rs`'s
    /// `mode_picker_arrow_keys_move_between_the_two_options`).
    ///
    /// Task 028: an identity-cursored region re-derives its current position
    /// by searching the *live* list for the stored identity rather than
    /// trusting a remembered index — this is task 027 §3.2's clamp-on-
    /// shortening edge case, expressed as "the search simply does not find a
    /// filtered-away identity" rather than a bounds check on a stale number.
    fn move_region_cursor(&mut self, delta: isize) {
        use crate::regions::Cursor;

        match self.valid_focused_region() {
            Some(region) if region.uses_identity_cursor() => {
                let items = region.identity_list(self);
                if items.is_empty() {
                    self.region_cursor = None;
                    return;
                }
                let current = self
                    .region_cursor
                    .as_ref()
                    .and_then(|c| items.iter().position(|i| i == c));
                let next = match current {
                    Some(i) => (i as isize + delta).clamp(0, items.len() as isize - 1) as usize,
                    None => 0,
                };
                self.region_cursor = Some(items[next].clone());
            }
            Some(region) => {
                let len = region.len(self);
                if len == 0 {
                    self.region_cursor = None;
                    return;
                }
                let current = match self.region_cursor {
                    Some(Cursor::Index(i)) => i as isize,
                    _ => 0,
                };
                self.region_cursor = Some(Cursor::Index(
                    (current + delta).clamp(0, len as isize - 1) as usize,
                ));
            }
            None => {
                if let Some(&region) = crate::regions::Region::order_for(self).first() {
                    self.enter_region(region);
                }
            }
        }
    }

    /// Re-derive the cursor against the *current* identity list right after
    /// any message that could have changed it, rather than waiting for the
    /// next arrow press to discover the stored identity is gone. Originated
    /// in task 028 §3.2 (typing a character that filters the cursor's
    /// workspace away), generalised in task 029 (closing a rule set via the
    /// accordion, or a section toggle, while the cursor sits on one of its
    /// now-hidden children — task 029 §7's accordion-clamp edge case).
    ///
    /// Called from `App::update` after *every* message (see its wrapper),
    /// not from each message that could invalidate a cursor individually —
    /// enumerating "every message that can change `rule_set_open`, the two
    /// section bools, or the snapshot's own rule/file/script lists" would be
    /// exactly the per-transition special-casing the design warns against
    /// (the same reasoning `valid_focused_region` already applies to region
    /// validity itself). Cheap and a no-op when the cursor is already valid,
    /// so running it unconditionally costs nothing observable.
    ///
    /// `view` reads `region_cursor` every frame, not only after
    /// `move_region_cursor` runs, so the clamp must be immediate rather than
    /// lazy — the same reasoning task 028 §3.2 gave for the search field.
    fn reclamp_identity_cursor(&mut self) {
        let Some(region) = self.valid_focused_region() else {
            return;
        };
        if !region.uses_identity_cursor() {
            return;
        }
        let items = region.identity_list(self);
        let still_present = self
            .region_cursor
            .as_ref()
            .is_some_and(|c| items.contains(c));
        if !still_present {
            self.region_cursor = items.into_iter().next();
        }
    }

    /// `ArrowRight` (task 029 §4): on a collapsed expandable row (a rule-set,
    /// fallback, or middleware header), activates it — `SelectRuleSet`
    /// already expands and selects in one message, so this and `Enter`
    /// coincide there, stated plainly rather than designed in; the two
    /// section headers get the same expand via their own toggle message. On
    /// an *already* expanded header, moves to the first child by reusing
    /// `move_region_cursor`'s own identity-list walk — the header's children
    /// are already the next rows in `sidebar_rows` once it is open, so
    /// "move to the first child" and "move the cursor forward by one" are
    /// the same operation here, not two things to keep in sync. A no-op
    /// everywhere else (no row has children to expand into).
    fn sidebar_arrow_right(&mut self) {
        use crate::regions::{Cursor, Region, SidebarRow};

        if self.valid_focused_region() != Some(Region::Sidebar) {
            return;
        }
        let Some(Cursor::Sidebar(row)) = self.region_cursor.clone() else {
            return;
        };
        match row {
            SidebarRow::RuleSetHeader(id) => {
                if self.rule_set_open == Some(id) {
                    self.move_region_cursor(1);
                } else {
                    self.update(Message::SelectRuleSet(id));
                }
            }
            SidebarRow::FallbackHeader => {
                if self.fallback_section_open {
                    self.move_region_cursor(1);
                } else {
                    self.update(Message::ToggleFallbackSection);
                }
            }
            SidebarRow::MiddlewareHeader => {
                if self.middleware_section_open {
                    self.move_region_cursor(1);
                } else {
                    self.update(Message::ToggleMiddlewareSection);
                }
            }
            SidebarRow::Rule(_)
            | SidebarRow::AddRule(_)
            | SidebarRow::AddRuleSet
            | SidebarRow::FallbackFile(_)
            | SidebarRow::AddFallbackFile
            | SidebarRow::MiddlewareScript(_)
            | SidebarRow::AddScript => {}
        }
    }

    /// `ArrowLeft` (task 029 §4): on an *expanded* header, collapses it — the
    /// keyboard-only collapse path task 029 §4 adds for rule sets, since no
    /// message does this on its own (`rule_set_open` only ever changes via
    /// `SelectRuleSet`, which opens one and implicitly closes any other; the
    /// two section bools already have `Toggle*Section` for this). On a
    /// *collapsed* header there is no parent to move to (every header is
    /// top-level) — a no-op, same as a leaf row's own section header being
    /// collapsed already. On a child row (a rule, its "+ Add rule" row, a
    /// fallback file, or a middleware script), moves to its parent header
    /// without also collapsing it — a second `ArrowLeft` on the header,
    /// landed on by this first one, does that, the same two-step a file
    /// tree's Left key usually takes. A no-op on `AddRuleSet` (top-level, no
    /// parent, nothing to collapse).
    fn sidebar_arrow_left(&mut self) {
        use crate::regions::{Cursor, Region, SidebarRow};

        if self.valid_focused_region() != Some(Region::Sidebar) {
            return;
        }
        let Some(Cursor::Sidebar(row)) = self.region_cursor.clone() else {
            return;
        };
        match row {
            SidebarRow::RuleSetHeader(id) => {
                if self.rule_set_open == Some(id) {
                    self.rule_set_open = None;
                }
            }
            SidebarRow::FallbackHeader => {
                if self.fallback_section_open {
                    self.update(Message::ToggleFallbackSection);
                }
            }
            SidebarRow::MiddlewareHeader => {
                if self.middleware_section_open {
                    self.update(Message::ToggleMiddlewareSection);
                }
            }
            SidebarRow::AddRuleSet => {}
            SidebarRow::Rule(id) => {
                if let Some(rs_id) = self
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.find_rule(id))
                    .map(|(rule_set, _)| rule_set.id)
                {
                    self.region_cursor = Some(Cursor::Sidebar(SidebarRow::RuleSetHeader(rs_id)));
                }
            }
            SidebarRow::AddRule(rs_id) => {
                self.region_cursor = Some(Cursor::Sidebar(SidebarRow::RuleSetHeader(rs_id)));
            }
            SidebarRow::FallbackFile(_) | SidebarRow::AddFallbackFile => {
                self.region_cursor = Some(Cursor::Sidebar(SidebarRow::FallbackHeader));
            }
            SidebarRow::MiddlewareScript(_) | SidebarRow::AddScript => {
                self.region_cursor = Some(Cursor::Sidebar(SidebarRow::MiddlewareHeader));
            }
        }
    }

    /// `Tab`/`Shift+Tab`: moves the cursor to the next (`delta = 1`) or
    /// previous (`delta = -1`) region in the current screen's declared
    /// order, wrapping at both ends (task 027 §6: "cycle the declared order
    /// and wrap" — unlike `move_region_cursor`'s saturation *within* a
    /// region, movement *between* regions wraps).
    fn focus_adjacent_region(&mut self, delta: isize) {
        let order = crate::regions::Region::order_for(self);
        let Some(&first) = order.first() else {
            self.focused_region = None;
            self.region_cursor = None;
            return;
        };
        let current_pos = self
            .valid_focused_region()
            .and_then(|region| order.iter().position(|&r| r == region));
        let next_pos = match current_pos {
            Some(pos) => {
                let len = order.len() as isize;
                (((pos as isize + delta) % len) + len) as usize % order.len()
            }
            None => {
                self.enter_region(first);
                return;
            }
        };
        self.enter_region(order[next_pos]);
    }

    fn requires_workspace_confirmation(&self) -> bool {
        self.snapshot
            .as_ref()
            .is_some_and(|session| self.dirty_count > 0 || session.has_pending_drafts())
    }

    fn open_workspace(&mut self, _name: String) {
        if self.install_workspace(mock::shop_api_canonical_seed()) {
            self.view = AppView::Workspace;
            self.tab = WorkspaceTab::Routes;
        }
    }

    fn leave_workspace(&mut self) {
        self.view = AppView::Welcome;
        self.snapshot = None;
        self.runtime_in_flight = None;
        self.last_save_report = None;
        self.selection = RouteSelection::default();
        self.reset_fallback_state(
            std::collections::HashMap::new(),
            std::collections::HashMap::new(),
        );
        self.dirty_count = 0;
        self.clear_transient_problem();
    }

    fn reset_fallback_state(
        &mut self,
        saved: std::collections::HashMap<String, String>,
        status_saved: std::collections::HashMap<String, String>,
    ) {
        self.fallback_saved = saved;
        self.fallback_drafts.clear();
        self.fallback_status_saved = status_saved;
        self.fallback_status_draft.clear();
        self.fallback_section_open = false;
    }

    pub(crate) fn install_workspace(&mut self, seed: apimokka_model::WorkspaceSnapshot) -> bool {
        let generation = SessionGeneration(self.next_session_generation);
        let session = match WorkspaceSession::new_with_generation(seed, generation) {
            Ok(session) => session,
            Err(error) => {
                self.transient_problem_kind = Some(TransientProblemKind::Admission);
                self.transient_problem_operation = None;
                self.last_problem = Some(
                    apimokka_model::FriendlyProblem::new(
                        self.t(Key::ProblemTitleWorkspaceOpen),
                        self.t(Key::ProblemDetailAdmission),
                        None,
                    )
                    .with_technical(error.to_string()),
                );
                return false;
            }
        };
        self.next_session_generation = self
            .next_session_generation
            .checked_add(1)
            .expect("session generation overflow");
        let content_catalog = mock_fallback_content();
        let fallback_saved = session
            .fallback_files
            .iter()
            .map(|file| {
                (
                    file.path.clone(),
                    content_catalog.get(&file.path).cloned().unwrap_or_default(),
                )
            })
            .collect();
        let fallback_status_saved = session
            .fallback_files
            .iter()
            .map(|file| (file.path.clone(), "200 OK".to_string()))
            .collect();
        self.snapshot = Some(session);
        self.last_save_report = None;
        self.reset_fallback_state(fallback_saved, fallback_status_saved);
        self.selection = RouteSelection::default();
        self.rule_set_open = None;
        self.runtime_in_flight = None;
        self.server_state = ServerState::Running;
        self.clear_transient_problem();
        self.recompute_dirty();
        true
    }

    pub(crate) fn selected_rule(&self) -> Option<&apimokka_model::snapshot::RuleView> {
        let id = self.selection.rule?;
        self.snapshot.as_ref()?.find_rule(id).map(|(_, r)| r)
    }

    pub(crate) fn selected_rule_payload(&self) -> Option<&apimokka_model::RulePayload> {
        let id = self.selection.rule?;
        if let Some(draft) = self.snapshot.as_ref()?.rule_draft(id) {
            return Some(&draft.payload);
        }
        self.selected_rule().map(|rule| &rule.payload)
    }

    /// Task 076 (D-62): the Settings switch for trace recording is off.
    ///
    /// Off stops **new** events; it never erases or hides what was observed.
    /// With no workspace open there is no switch to read, which is the default
    /// path (recording on), so the answer is `false`.
    pub(crate) fn trace_recording_off(&self) -> bool {
        self.snapshot
            .as_ref()
            .and_then(|session| session.prototype.trace.as_ref())
            .is_some_and(|trace| !trace.enabled)
    }

    /// Task 077 (D-69): Pause can be pressed only while trace recording is on.
    pub(crate) fn trace_pause_available(&self) -> bool {
        !self.trace_recording_off()
    }

    /// Task 077 (D-69): what the Trace screen shows as paused. A flag left
    /// over from before recording was switched off does not count: nothing
    /// is being recorded, so nothing is paused.
    pub(crate) fn trace_is_paused(&self) -> bool {
        self.trace_paused && self.trace_pause_available()
    }

    pub(crate) fn undo_stack(&self) -> &[HistoryEntry] {
        self.snapshot
            .as_ref()
            .map(|session| session.undo_stack.as_slice())
            .unwrap_or(&[])
    }

    pub(crate) fn redo_stack(&self) -> &[HistoryEntry] {
        self.snapshot
            .as_ref()
            .map(|session| session.redo_stack.as_slice())
            .unwrap_or(&[])
    }
}

fn rebind_command(command: &mut HistoryEntry, map: &std::collections::HashMap<NodeId, NodeId>) {
    let rebind = |id: &mut NodeId| {
        if let Some(new_id) = map.get(id) {
            *id = *new_id;
        }
    };
    match command {
        // Paths, not node ids: nothing to rebind.
        HistoryEntry::FallbackSave { .. } => {}
        HistoryEntry::MoveRule { rule_id, .. }
        | HistoryEntry::RuleMatch { rule_id, .. }
        | HistoryEntry::Respond { rule_id, .. }
        | HistoryEntry::RulePrototype { rule_id, .. } => rebind(rule_id),
        HistoryEntry::HeaderUpdate { current_id, .. }
        | HistoryEntry::BodyUpdate { current_id, .. } => rebind(current_id),
        HistoryEntry::HeaderAdd {
            rule_id,
            current_id,
            ..
        }
        | HistoryEntry::HeaderRemove {
            rule_id,
            current_id,
            ..
        }
        | HistoryEntry::BodyAdd {
            rule_id,
            current_id,
            ..
        }
        | HistoryEntry::BodyRemove {
            rule_id,
            current_id,
            ..
        } => {
            rebind(rule_id);
            rebind(current_id);
        }
        HistoryEntry::HeadersClear { rule_id, entries } => {
            rebind(rule_id);
            for entry in entries {
                rebind(&mut entry.3);
            }
        }
        HistoryEntry::BodiesClear { rule_id, entries } => {
            rebind(rule_id);
            for entry in entries {
                rebind(&mut entry.3);
            }
        }
        HistoryEntry::AddedSubtree {
            archive,
            current_root,
            bindings,
            ..
        }
        | HistoryEntry::RemovedSubtree {
            archive,
            current_root,
            bindings,
            ..
        } => {
            rebind(current_root);
            for (_, current_id) in bindings {
                rebind(current_id);
            }
            if let apimokka_model::RestorePlacement::Rule {
                parent,
                insertion_index,
            } = archive.placement()
                && let Some(new_parent) = map.get(&parent.0)
                && let Ok(rebuilt) = apimokka_model::ArchivedSubtree::new(
                    archive.former_root(),
                    apimokka_model::RestorePlacement::Rule {
                        parent: RuleSetId(*new_parent),
                        insertion_index,
                    },
                    archive.nodes().to_vec(),
                )
            {
                *archive = rebuilt;
            }
        }
        HistoryEntry::RootSetting { .. } | HistoryEntry::TracePrototype { .. } => {}
    }
}

/// D-61: the config-file path a new workspace is created with, from the
/// folder the wizard collected. `None` when the field is empty, so the
/// starter's own default stands. Joined as text with exactly one separator;
/// nothing is normalised, resolved, expanded (`~`) or canonicalised.
fn wizard_config_path(folder: &str) -> Option<String> {
    let folder = folder.trim();
    if folder.is_empty() {
        return None;
    }
    let separator = if folder.ends_with(['/', '\\']) {
        ""
    } else {
        "/"
    };
    Some(format!("{folder}{separator}apimock.toml"))
}

/// Task 014 §3/§4 — the selected-row-plus-arrow-keys idiom shared by the
/// command palette and the mode picker. Clamps a selection index to a list
/// that may have shrunk (typing narrows the palette's filter): never selects
/// out of range, and an empty list always clears the selection.
fn clamp_selection(selected: Option<usize>, list_len: usize) -> Option<usize> {
    if list_len == 0 {
        return None;
    }
    selected.map(|i| i.min(list_len - 1))
}

/// Moves a selection index up (`delta < 0`) or down (`delta > 0`) within a
/// list of `list_len` rows. From no selection, either direction selects the
/// first row. Saturates at both ends rather than wrapping — MK-033 does not
/// specify wraparound, and this task does not add it to the mode picker
/// either.
fn move_selection(selected: Option<usize>, list_len: usize, delta: isize) -> Option<usize> {
    if list_len == 0 {
        return None;
    }
    let next = match selected {
        None => 0,
        Some(i) => (i as isize + delta).clamp(0, list_len as isize - 1) as usize,
    };
    Some(next)
}

fn is_workspace_mutation(message: &Message) -> bool {
    matches!(
        message,
        Message::UndoLast
            | Message::Undo
            | Message::Redo
            | Message::Save
            | Message::SaveAll
            | Message::DiscardChanges
            | Message::AddRuleSet
            | Message::AddRule(_)
            | Message::MoveRuleUp(_)
            | Message::MoveRuleDown(_)
            | Message::DeleteRuleSet(_)
            | Message::DeleteRule(_)
            | Message::DuplicateRule(_)
            | Message::RuleSetUrlPath(_)
            | Message::RuleSetUrlPathOp(_)
            | Message::RuleSetUrlPathEnabled(_)
            | Message::RuleSetMethod(_)
            | Message::HeaderAdd
            | Message::HeaderRemove(_)
            | Message::HeaderSetName { .. }
            | Message::HeaderSetOp { .. }
            | Message::HeaderSetValue { .. }
            | Message::HeaderClearAll
            | Message::BodyAdd
            | Message::BodyRemove(_)
            | Message::BodySetPath { .. }
            | Message::BodySetOp { .. }
            | Message::BodySetValue { .. }
            | Message::BodyClearAll
            | Message::RespondSetMode(_)
            | Message::RespondSetText(_)
            | Message::RespondSetFilePath(_)
            | Message::RespondSetStatus(_)
            | Message::RespondSetDelay(_)
            | Message::RuleWeightChanged(_)
            | Message::RulePriorityChanged(_)
            | Message::RuleSetWeight(_)
            | Message::RuleSetPriority(_)
            | Message::RuleSetSetStrategy(_)
            | Message::SettingsSetHost(_)
            | Message::SettingsSetPort(_)
            | Message::SettingsSetTls(_)
            | Message::SettingsSetLogLevel(_)
            | Message::SettingsSetStrategy(_)
            | Message::SettingsSetTraceEnabled(_)
    )
}

fn subtree_bindings(archive: &apimokka_model::ArchivedSubtree) -> Vec<(NodeId, NodeId)> {
    archive
        .nodes()
        .iter()
        .map(|node| (node.old_id, node.old_id))
        .collect()
}

#[cfg(test)]
#[path = "app/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "app/discard_tests.rs"]
mod discard_tests;

#[cfg(test)]
#[path = "app/history_run_tests.rs"]
mod history_run_tests;

#[cfg(test)]
#[path = "app/density.rs"]
mod tests_mk041;

#[cfg(test)]
#[path = "app/trace.rs"]
mod tests_mk042;

#[cfg(test)]
#[path = "app/strategy.rs"]
mod tests_mk043;

#[cfg(test)]
#[path = "app/drawers.rs"]
mod tests_mk044;

#[cfg(test)]
#[path = "app/history.rs"]
mod tests_mk045;

#[cfg(test)]
#[path = "app/workspace_session_tests.rs"]
mod workspace_session_tests;

#[cfg(test)]
#[path = "app/runtime_tests.rs"]
mod runtime_tests;

#[cfg(test)]
#[path = "app/global_save_tests.rs"]
mod global_save_tests;

#[cfg(test)]
#[path = "app/fallback_save_history_tests.rs"]
mod fallback_save_history_tests;

#[cfg(test)]
#[path = "app/key_census.rs"]
mod key_census;
#[cfg(test)]
#[path = "app/localised_problems_tests.rs"]
mod localised_problems_tests;
#[cfg(test)]
#[path = "app/rejection_text_tests.rs"]
mod rejection_text_tests;

#[cfg(test)]
#[path = "app/navigation.rs"]
mod tests_mk046;

#[cfg(test)]
#[path = "app/workspace_creation.rs"]
mod tests_mk047;

#[cfg(test)]
#[path = "app/rule_set_creation.rs"]
mod tests_mk048;

#[cfg(test)]
#[path = "app/rule_duplication.rs"]
mod tests_mk049;

#[cfg(test)]
#[path = "app/themes.rs"]
mod tests_mk050;

#[cfg(test)]
#[path = "app/palette_keyboard.rs"]
mod tests_mk033;

#[cfg(test)]
#[path = "app/dialog_default_action.rs"]
pub(crate) mod tests_mk023;

#[cfg(test)]
#[path = "app/key_presses.rs"]
mod tests_d75_key_presses;

#[cfg(test)]
#[path = "app/region_cursor.rs"]
mod tests_mk023_slice2;

#[cfg(test)]
#[path = "app/control_census.rs"]
mod tests_mk023_slice9;

#[cfg(test)]
#[path = "app/headless_matrix.rs"]
mod tests_headless;

#[cfg(test)]
#[path = "app/rig_premise.rs"]
mod tests_rig_premise;

#[cfg(test)]
#[path = "app/headless_tab_cycle.rs"]
mod tests_tab_cycle;

#[cfg(test)]
#[path = "app/filled_control_text_tests.rs"]
mod filled_control_text_tests;

#[cfg(test)]
#[path = "app/banner_labels.rs"]
mod tests_banner_labels;

#[cfg(test)]
mod dashboard_pin_tests;
#[cfg(test)]
mod top_bar_name_tests;

// ── App view / subscription (not in the impl block above) ─────────────────────

impl App {
    // ─────────────────────────────────────────────────────────────────────────
    // View and subscription
    // ─────────────────────────────────────────────────────────────────────────

    pub fn view(&self) -> Element<'_, Message> {
        // MK-046: If no audience mode has been chosen yet (first launch or
        // session), render the mode picker as a full-screen. This ensures the
        // user always sees the picker before any workspace content.
        if self.audience_mode.is_none() {
            return screens::mode_picker::view(self);
        }
        // Task 035 (D-22's view dimension): `ConfirmRequest` can fire from
        // any of these three non-workspace screens (switching workspace,
        // creating one), so each one's bare screen is wrapped with the
        // confirm dialog if one is raised — `shell::view::view` already
        // does the equivalent for `AppView::Workspace` as part of its own
        // overlay composition, so that arm is left to it rather than
        // wrapped a second time here.
        match self.view {
            AppView::Welcome => {
                shell::view::with_confirm_dialog_if_raised(self, screens::welcome::view(self))
            }
            AppView::Dashboard => {
                shell::view::with_confirm_dialog_if_raised(self, screens::dashboard::view(self))
            }
            AppView::Wizard => {
                shell::view::with_confirm_dialog_if_raised(self, screens::wizard::view(self))
            }
            AppView::Workspace => shell::view::view(self),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        // Deliberately `event::listen_with`, not `keyboard::listen()` — and,
        // since task 026 (D-6), deliberately **reading** the `status` it
        // reports, with one named exception.
        //
        // Found live, driving the app with `wtype` for task 014's own
        // acceptance evidence, not by reading the code: `keyboard::listen()`
        // only ever sees events no widget has already captured
        // (`iced_futures::keyboard::listen` filters to
        // `event::Status::Ignored`). `iced_widget::text_input` captures
        // `Escape` unconditionally whenever it is focused, as its own
        // default unfocus behaviour (`text_input.rs`, `shell.capture_event()`
        // on `Named::Escape`) — regardless of whether this application sets
        // `.on_submit`. Once MK-033's auto-focus (this task, §1) put a
        // stable focus target inside the palette, that made `Esc` need two
        // presses to actually close it: one press for `text_input`'s own
        // capture, a second to reach `EscapePressed` here. A global
        // "close whatever is open" shortcut must not depend on which widget
        // happens to hold focus, so `Escape` alone is let through regardless
        // of status.
        //
        // Everything else is now gated on `Status::Ignored`. Task 024's audit
        // found that nothing here depended on the opposite: the only overlap
        // between this global key set and any `text_input`'s captured set was
        // `Escape` itself (D-6's own analysis), so admitting captured events
        // for `ArrowUp`/`ArrowDown`/`Enter`/the accelerator table was already
        // dead latitude, not a behaviour anything relied on. Closing it now
        // is what stops `Enter` double-firing the moment a `text_input` ever
        // captures it (`.on_submit` is permanently forbidden — see
        // `theme/tests.rs`'s `no_text_input_sets_on_submit` — but this is the
        // structural fix, not a promise nothing will add one later).
        iced::event::listen_with(|event, status, _window| global_key_message(&event, status))
    }
}

/// What `update_and_dispatch` should do about native text-field focus after a
/// region transition (task 028 §3.1, generalised task 029 §5, generalised
/// again task 030 §5 to carry *which* id — the editor has many text-field
/// regions, not one fixed one).
#[derive(Debug, Clone, PartialEq, Eq)]
enum FocusRelease {
    /// Entered a region with a text field: focus the given `Id` string.
    Focus(String),
    /// Entered a region without one: release whatever still holds native
    /// focus, if anything (a no-op if nothing does).
    Unfocus,
}

/// The pure decision behind the `Task` `update_and_dispatch` returns for a
/// focus transition, factored out so it is unit-testable without an `App` or
/// a running `Task` — the same reasoning `global_key_message` below is
/// factored out for. `None` when `before == after`: no transition occurred,
/// so there is nothing to do (critically, this is *not* the same as "do
/// nothing" meaning "unfocus" — repeatedly dispatching `unfocus()` on every
/// message regardless of a transition would kill typing in any text field
/// outside the region model entirely, e.g. the command palette's search
/// field, which has no region at all. Corrected at task 113: this used to
/// say *"e.g. Trace's filter field"*, which is not outside the model —
/// `Region::TraceFilter` is one of the eight arms of `Region::focus_id`,
/// which is the list of every text field that does have a region).
fn focus_release_decision(
    before: Option<crate::regions::Region>,
    after: Option<crate::regions::Region>,
) -> Option<FocusRelease> {
    if before == after {
        return None;
    }
    match after {
        Some(region) => match region.focus_id() {
            Some(id) => Some(FocusRelease::Focus(id)),
            None => Some(FocusRelease::Unfocus),
        },
        None => None,
    }
}

/// The pure decision behind `App::subscription`'s `listen_with` closure,
/// factored out so task 026's capture-status gating is unit-testable without
/// a running `Subscription` — `listen_with`'s closure itself cannot be called
/// from a test.
fn global_key_message(event: &iced::Event, status: iced::event::Status) -> Option<Message> {
    global_key_message_on(event, status, crate::accelerator::Platform::current())
}

/// [`global_key_message`] for an explicit [`crate::accelerator::Platform`]:
/// the accelerator table already takes one so both branches are reachable
/// from any host (`accelerator::match_key`); this is the same parameter on
/// the path a key press travels, so a test can press ⌘K and Ctrl+K from one
/// machine instead of exercising whichever platform runs it (task 093, D-89).
fn global_key_message_on(
    event: &iced::Event,
    status: iced::event::Status,
    platform: crate::accelerator::Platform,
) -> Option<Message> {
    use iced::keyboard::key::Named;

    let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    if *key == iced::keyboard::Key::Named(Named::Escape) {
        return Some(Message::EscapePressed);
    }
    if status == iced::event::Status::Captured {
        return None;
    }
    // Task 014 §3/§4: dispatched unconditionally — `update` decides
    // whether the palette or the mode picker (or neither) is
    // listening.
    if *key == iced::keyboard::Key::Named(Named::ArrowUp) {
        return Some(Message::ArrowUp);
    }
    if *key == iced::keyboard::Key::Named(Named::ArrowDown) {
        return Some(Message::ArrowDown);
    }
    // Task 098 (D-92): not captured by a `text_input`, and only the Test Rule
    // result stop gives them a meaning (`App::body_scroll_request`).
    if *key == iced::keyboard::Key::Named(Named::PageUp) {
        return Some(Message::PageUp);
    }
    if *key == iced::keyboard::Key::Named(Named::PageDown) {
        return Some(Message::PageDown);
    }
    // Task 029 §5: `ArrowLeft`/`ArrowRight` ARE captured by a focused
    // `text_input` (unlike `ArrowUp`/`ArrowDown`/`Tab` above) — the
    // `status == Captured` check already above this point is what drops
    // them in that case; nothing further to special-case here.
    if *key == iced::keyboard::Key::Named(Named::ArrowRight) {
        return Some(Message::ArrowRight);
    }
    if *key == iced::keyboard::Key::Named(Named::ArrowLeft) {
        return Some(Message::ArrowLeft);
    }
    if *key == iced::keyboard::Key::Named(Named::Enter) {
        // Task 089 (D-84): activation takes the FIRST event of a press only.
        // A held Return is `repeat: true` at 25 Hz from 600 ms in, and each
        // repeat used to be a full activation — the confirm dialog blinked
        // open and shut, and whether it was up when the finger lifted was the
        // parity of the repeat count. Repeat exists for text and for moving
        // (arrows, Tab below keep it); holding a key to press a button again
        // is not an idiom. (Space is not mapped globally; if it ever is, it
        // takes this same rule — `an_activation_key_ignores_repeat…` names it.)
        if *repeat {
            return None;
        }
        return Some(Message::EnterPressed);
    }
    if *key == iced::keyboard::Key::Named(Named::Tab) {
        // Task 027 (MK-023 slice 2): never captured by a focused field — the
        // design's own key-budget table confirms it, so this needs no
        // special-casing the way `Escape` does above.
        return Some(if modifiers.shift() {
            Message::ShiftTabPressed
        } else {
            Message::TabPressed
        });
    }
    // Dev-team handoff 002: key/modifier matching lives in the
    // accelerator table, not inline arms, so it cannot drift from
    // the palette's displayed shortcuts.
    crate::accelerator::match_key(key, *modifiers, platform)
}

// ── Mock fallback content (seeded for the mockup) ─────────────────────────────

fn mock_fallback_content() -> std::collections::HashMap<String, String> {
    let mut m = std::collections::HashMap::new();
    m.insert(
        "responses/health.json".into(),
        r#"{
  "status": "ok",
  "uptime": 99.97,
  "version": "1.4.2"
}"#
        .into(),
    );
    m.insert(
        "responses/users.json".into(),
        r#"[
  {
    "id": 1,
    "name": "Alice Kato",
    "email": "alice@example.com",
    "role": "admin"
  },
  {
    "id": 2,
    "name": "Bob Tanaka",
    "email": "bob@example.com",
    "role": "member"
  }
]"#
        .into(),
    );
    m.insert(
        "responses/order-created.json".into(),
        r#"{
  "id": "ord-001",
  "status": "created",
  "total": 99.50,
  "currency": "USD",
  "items": [
    { "sku": "widget-x", "qty": 2, "price": 49.75 }
  ]
}"#
        .into(),
    );
    m
}

/// The locale key for the words on a recovery button (task 074, D-54). The
/// model names the action; the application names it in the user's language.
pub(crate) fn recovery_label(action: apimokka_model::RecoveryAction) -> Key {
    match action {
        apimokka_model::RecoveryAction::Retry => Key::ErrorActionRetry,
        apimokka_model::RecoveryAction::OpenSettings => Key::ErrorActionOpenSettings,
    }
}

#[cfg(test)]
#[path = "app/headless_reach.rs"]
mod tests_reach;
