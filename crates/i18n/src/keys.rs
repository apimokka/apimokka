//! MK-036 — Canonical string key enum.
//!
//! Every user-visible string has a variant here. The exhaustive match in
//! `en.rs` and `ja.rs` guarantees no key is ever missing a translation.
//!
//! Boundary decision: single-responsibility — the one enum of every UI string
//! key. Splitting it would split the exhaustive match both locales rely on.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    // ── Shared / global ──────────────────────────────────────────────────
    AppName,
    Tagline,
    EmptyNoWorkspaceOpen, // "No workspace open." — routes sidebar + save-diff drawer
    DisabledNoFileIo,     // reason shown beside a control this mockup's no-I/O boundary blocks
    BtnClose,
    BtnCancel,
    BtnCreate,
    BtnSave,
    BtnDiscard,
    BtnAdd,
    BtnDelete,
    BtnDuplicate,
    BtnMoveUp,
    BtnMoveDown,
    BtnReplay,
    BtnRunTest,
    BtnCopyPath,
    BtnOpenRule,
    BtnInsertPath,
    BtnJumpToIssue,
    BtnSaveAll,
    BtnReload,
    BtnRestart,
    BtnStartServer,
    BtnStopServer,
    BtnOpenWorkspace,
    BtnCreateWorkspace,

    // ── Status chips ──────────────────────────────────────────────────────
    StatusRunning,
    StatusStopped,
    StatusStarting,
    StatusReloadPending,
    StatusRestartRequired,
    StatusReloadOnStart,
    StatusRestartOnStart,
    StatusError,
    StatusSaved,
    StatusUnsaved, // "Unsaved (N)" — caller appends count
    StatusSaving,
    StatusSaveError,
    StatusTracePaused,
    StatusTraceConnecting,
    StatusTraceError,

    // ── Left rail ─────────────────────────────────────────────────────────
    NavRoutes,
    NavTrace,
    NavScripts,
    NavSettings,

    // ── Top bar ───────────────────────────────────────────────────────────
    BtnCommandPalette,
    TraceStripToggle,

    // ── Welcome (S-00) ────────────────────────────────────────────────────
    WelcomeHeroTagline,
    WelcomeOpenWorkspace,
    WelcomeCreateWorkspace,
    WelcomeNoRecents,
    WelcomeHowTitle,
    WelcomeHowMiddleware,
    WelcomeHowRuleSets,
    WelcomeHowFallback,

    // ── Dashboard (S-01) ─────────────────────────────────────────────────
    DashTitle,
    DashSearchPlaceholder,
    DashPinnedSection,
    DashRecentSection,
    DashLastOpened,
    DashPinToggle,         // the unpinned row's toggle: what pressing does (pin)
    DashUnpinToggle,       // the pinned row's toggle: what pressing does (unpin)
    DashNoWorkspacesFound, // "No workspaces found." — search yields nothing

    // ── Wizard (S-02) ─────────────────────────────────────────────────────
    WizardTitle,
    WizardIntroHint, // "Fill in your workspace name and folder. Advanced sections have sensible defaults."
    WizardFieldName,
    WizardFieldFolder,
    WizardSectionServer,
    WizardSectionServerHint,
    WizardSectionStarter,
    WizardSectionStarterHint,
    WizardFieldHost,
    WizardFieldPort,
    WizardFieldTls,
    WizardFieldTlsCert,
    WizardFieldTlsKey,
    WizardStarterTemplate,
    WizardStarterMinimal, // "Minimal (GET /health → 200)"
    WizardStarterShopApi, // "Shop API example (two rule sets, strategies, fallback files)"
    WizardStarterEmpty,   // "Empty workspace"
    WizardOverwriteGuide,

    // ── Workspace shell (S-03) ────────────────────────────────────────────
    WorkspaceMenuCurrent,
    WorkspaceMenuOpen,
    WorkspaceMenuCreate,

    // ── Routes (S-05) ────────────────────────────────────────────────────
    RoutesRuleSets,
    RoutesFallbackFiles,
    RoutesMiddleware,
    RoutesRuleCountNoun, // "rules" — formatted as "{n} {noun}"
    BtnAddRuleSet,
    BtnAddRule,
    WhenLabel,
    RespondLabel,
    WhenArrow, // "→"

    // Recent trace activity strip (within a selected rule)
    RoutesRecentTraceActivity, // "Recent trace activity"
    RoutesViewAllInTrace,      // "View all in Trace →"
    RoutesNoRecentMatches,     // "No recent matches for this rule."
    // Task 076 (D-62): the Trace switch is off. Each describes the switch, not an outcome.
    RoutesTraceRecordingOffNoMatches,
    RoutesJumpToTraceEvent, // "Jump →"

    // URL path card
    UrlPathCardTitle,
    UrlPathField,
    UrlPathOperator,
    UrlPathHint,

    // Method card
    MethodCardTitle,
    MethodAny,

    // Headers card
    HeadersCardTitle,
    HeaderColumnName,
    HeaderColumnOp,
    HeaderColumnValue,
    BtnAddHeader,

    // Body card
    BodyCardTitle,
    BodyColumnPath,
    BodyColumnOp,
    BodyColumnValue,
    BtnAddBodyCondition,
    BodyJsonpathWarn, // "Use dotted path, not JSONPath"
    BodyDottedPathHint,
    BodyValuePlaceholder, // "value" — body condition value input placeholder

    // Respond card
    RespondCardTitle,
    RespondModeInline,
    RespondModeFile,
    RespondBodyPlaceholder, // "Response body…" — inline text input placeholder
    RespondStatusLabel,
    RespondDelayLabel,
    RespondDelayUnit, // "ms"
    RespondMutexHint,

    // Rule inspector
    InspectorTitle,
    InspectorValidationTitle,
    InspectorValidationOk,
    InspectorStrategyTitle,
    InspectorWeightLabel,
    InspectorPriorityLabel,
    InspectorActionsTitle,

    // Left sidebar states
    SidebarDirtyMarker,   // "●"
    SidebarMatchedMarker, // "Matched"

    // Empty states
    EmptyNoRuleSelected,
    EmptyNoRuleSelectedCta,
    EmptyRuleSetNoRules,
    EmptyBlankWorkspace, // "Add your first rule set to start mocking"

    // ── Trace (S-11 / S-12) ──────────────────────────────────────────────
    TraceTitle,
    TraceFilterMethod,
    TraceFilterOutcome,
    TraceFilterPath,
    TracePause,
    TraceResume,
    TraceClear,
    TraceEmptyMessage,
    TraceRecordingOffNote,  // strip over events that were observed earlier
    TraceRecordingOffEmpty, // recording off and nothing observed
    TracePauseUnavailable,  // task 077: why the disabled Pause is disabled
    TracePausedNote,        // task 077: Pause pressed; no live events arrive yet
    TraceDroppedEvents,     // "N events dropped (queue full)"
    TraceMatchedLabel,
    TraceFallbackLabel,
    TraceMissLabel,
    TraceErrorLabel,

    // Match detail
    DetailTitle,
    DetailRequest,
    DetailOutcome,
    DetailResponse,
    DetailMatchReasoning,
    DetailClosestRule,
    DetailConditionExpected,
    DetailConditionActual,
    DetailConditionResult,
    DetailConditionMatched,
    DetailConditionFailed,
    DetailFallbackExplanation,
    // MK-042: outcome-specific detail labels
    DetailMatchedRuleSet,  // "Rule set"
    DetailMatchedRule,     // "Rule"
    DetailJumpToRule,      // "Jump to rule"
    DetailFallbackFile,    // "Fallback file"
    DetailFallbackStatus,  // "Status"
    DetailJumpToFile,      // "Jump to file"
    DetailMissStatus,      // "Status"
    DetailMissExplanation, // "No rule matched this request."
    DetailMissCreateCta,   // "Create rule for this path"
    DetailErrorKind,       // "Error kind"
    DetailErrorMessage,    // "Message"
    DetailDroppedWarning,  // "N events dropped before this one (queue full)"
    DetailErrorExplanation,
    BtnReplayAsTestInput,
    BtnOpenMatchedRule,
    BtnCopyRequest,

    // ── Appearance section (moved from top bar)
    SettingsSectionAppearance,
    SettingsTheme,
    SettingsThemeLight,
    SettingsThemeDark,
    // MK-050: snora design theme presets
    ThemeLight,
    ThemeDark,
    ThemeHighContrastLight,
    ThemeHighContrastDark,
    SettingsKeyboardSection,
    SettingsPaletteShortcut,

    // ── Settings (S-13) ──────────────────────────────────────────────────
    SettingsTitle,
    SettingsSectionGeneral,
    SettingsSectionServer,
    SettingsSectionLogs,
    SettingsSectionTrace,
    SettingsSectionStrategy,
    SettingsImpactSaveOnly,
    SettingsImpactReload,
    SettingsImpactRestart,
    SettingsWorkspaceName,
    SettingsHost,
    SettingsPort,
    SettingsTls,
    SettingsTlsCert,
    SettingsTlsKey,
    SettingsLogFile,
    SettingsLogLevel,
    SettingsTraceEnable,
    SettingsTraceTransport,
    SettingsTraceQueueSize,
    SettingsStrategy,
    SettingsFooterClean,
    SettingsFooterUnsaved,
    SettingsFooterReload,
    SettingsFooterRestart,

    // ── Scripts (S-14) ───────────────────────────────────────────────────
    ScriptsTitle,
    ScriptsEmptyMessage,
    ScriptsEmptyExplanation,
    ScriptsReadOnlyBadge, // "read-only" chip on the selected script's viewer
    BtnAddScript,         // "Add .rhai" — disabled, no-I/O boundary
    ScriptsSelectToView,  // "Select a script to view it."

    // ── Bottom drawer ─────────────────────────────────────────────────────
    DrawerValidationTitle,
    DrawerValidationErrors,   // "Errors N"
    DrawerValidationWarnings, // "Warnings N"
    DrawerValidationInfo,
    DrawerOpenDiagnostic,
    DrawerSaveDiffTitle,
    DrawerSaveDiffCount, // "N files will be written"
    DrawerSaveDiffModified,
    DrawerSaveDiffCreated,
    DrawerSaveDiffRemoved,
    DrawerViewDiff,
    DrawerLastSaveAttempt,
    DrawerCurrentUnsaved,
    DrawerNoUnsavedChanges,     // "No unsaved changes."
    DrawerUnsavedCountSingular, // "file with unsaved changes" (n == 1)
    DrawerUnsavedCountPlural,   // "files with unsaved changes" (n != 1)
    SaveCompletionComplete,
    SaveCompletionPartial,
    SaveCompletionFailed,
    SaveCompletionIndeterminate,
    SaveIntegrityFailure,
    SaveVerifiedWritten,
    SaveReportedWritten,
    SaveReportedDiffs,
    SaveReportedFailure,
    SaveFailedFile,
    SaveFallbackWritten,
    SaveRemainingScopes,
    SaveAttemptPhases,
    SaveUnsavedPhase,
    SavePendingPhase,
    SaveNone,
    SavePhaseNone,
    SavePhaseReload,
    SavePhaseRestart,

    // ── Command palette ───────────────────────────────────────────────────
    PaletteTitle,
    PaletteSearch,
    PaletteNoMatch,
    PaletteCmdSave,
    PaletteCmdAddRule,
    PaletteCmdAddRuleSet,
    PaletteCmdTestRule,
    PaletteCmdToggleTrace,
    PaletteCmdOpenValidation,
    PaletteCmdOpenSaveDiff,
    PaletteCmdStartServer,
    PaletteCmdStopServer,
    PaletteCmdReload,
    PaletteCmdRestart,
    PaletteCmdSwitchWorkspace,
    PaletteCmdToggleTheme,
    PaletteCmdToggleAudienceMode,
    PaletteCmdLocale,
    PaletteCmdGoRoutes,
    PaletteCmdGoTrace,
    PaletteCmdGoScripts,
    PaletteCmdGoSettings,

    // ── Test rule dialog ──────────────────────────────────────────────────
    TestRuleTitle,
    TestRuleHint,
    TestRuleMethod,
    TestRulePath,
    TestRuleComparedPath,
    TestRuleHeaders,
    TestRuleBody,
    TestRuleResultHint,
    TestRuleMatched,
    TestRuleNoMatch,
    TestRuleUnsupported,
    TestRuleError,
    TestRuleUnableVerify,
    TestRuleConditionPassed,
    TestRuleConditionFailed,
    TestRuleConditionUnsupported,
    TestRuleConditionError,
    TestRuleReasonUnsupportedMethod,
    TestRuleReasonNoSelection,
    TestRuleReasonInvalidMethod,
    TestRuleReasonInvalidHeader,
    TestRuleReasonDuplicateHeader,
    TestRuleReasonInvalidBody,
    TestRuleReasonInvalidConfig,
    TestRuleScopeSelection,
    TestRuleScopeRequestMethod,
    TestRuleScopeHeaderLine,
    TestRuleScopeRequestBody,

    // ── Dotted-path assistant ─────────────────────────────────────────────
    DottedPathTitle,
    DottedPathPasteLabel,
    DottedPathTreeLabel,
    DottedPathSelectedLabel,
    DottedPathJsonError,
    DottedPathEmpty,
    DottedPathJsonpathHint, // inline warning for $.foo syntax
    BtnUse,

    // ── Confirm dialog ────────────────────────────────────────────────────
    ConfirmProceed,

    ConfirmDeleteRule,
    ConfirmDeleteRuleBody,
    ConfirmDeleteRuleSet,
    ConfirmDeleteRuleSetBody,
    ConfirmDiscardChanges,
    ConfirmDiscardChangesBody,
    ConfirmSwitchWorkspace,
    ConfirmSwitchWorkspaceBody,
    ConfirmOverwriteWorkspace,
    ConfirmOverwriteWorkspaceBody,
    ConfirmCreateWorkspace,     // D-25 (task 036): "Create workspace?"
    ConfirmCreateWorkspaceBody, // "Unsaved edits will be lost."

    // ── Fallback file editor (file-system routing) ───────────────────────
    FallbackEditorHeading,
    FallbackServesLabel,
    FallbackRouteExplanation,
    FallbackContentLabel,
    FallbackStatusLabel,
    FallbackFormatJson,
    BtnAddFallbackFile,
    FallbackEmptyHint,
    BtnRevert,
    BtnSaveFilePrefix, // "Save" — formatted as "{label}  {filename}"
    FallbackJsonValid,
    FallbackJsonInvalid,
    FallbackSavedHint,
    FallbackUnsavedHint,
    ConfirmRevertFile,
    ConfirmRevertFileBody,

    // ── MK-039: hints, undo, friendly errors ─────────────────────────────
    HintBodyPath,
    HintUrlOp,
    HintStrategy,
    // MK-043: strategy UI
    RuleSetConfigStrategy,     // "Strategy" section heading in rule set config
    RuleSetConfigMoreOptions,  // "More rule-set options" toggle (Guided)
    RuleSetConfigFewerOptions, // "Fewer rule-set options" toggle (Guided)
    RuleEditorValidationWarning, // "Rule has validation issues:" strip
    // MK-044: bottom drawer
    DrawerValidationOk,         // "✓ No validation issues"
    DrawerValidationWorkspace,  // "Workspace"
    DrawerSaveDiffChangedRules, // "rules ·" (before summary list)
    DrawerSaveDiffFallbackMod,  // "JSON content modified" // "Rule has validation issues:" strip
    RuleWeightLabel,            // "Weight" — shown when WeightedRandom
    RuleWeightHint,             // help text for weight field
    RulePriorityLabel,          // "Priority" — shown when Priority
    RulePriorityHint,           // help text for priority field
    HintHeaderOp,
    UndoLabel,
    RedoLabel,
    UndoRuleDeleted,    // "Deleted rule"
    UndoRuleAdded,      // "Added rule"
    UndoRuleMoved,      // "Moved rule"
    UndoSettingChanged, // D-25 (task 036): "Setting changed" — a RootSetting
    // edit (strategy, listener IP/port, TLS, log level) shared
    // `UndoRuleMoved` with the actual move; generic, since the variant
    // covers more than strategy alone (see app.rs's `banner_key`).
    UndoUrlPathEdited, // "URL path changed"
    // D-28 (task 046): one label per kind of edit the banner can undo.
    UndoMethodChanged,
    UndoResponseChanged,
    UndoWeightChanged,
    UndoPriorityChanged,
    UndoHeaderAdded,
    UndoHeaderChanged,
    UndoHeaderDeleted,
    UndoHeadersCleared,
    UndoBodyAdded,
    UndoBodyChanged,
    UndoBodyDeleted,
    UndoBodiesCleared,
    UndoRuleSetAdded,
    UndoRuleSetDeleted,
    /// MK-063: one fallback file saved. The label carries `{name}`.
    UndoFallbackSavedOne,
    /// MK-063: several fallback files saved. The label carries `{count}`;
    /// it says *files*, so it never reads as undoing the rule changes too.
    UndoFallbackSavedMany,
    UndoRedoAvailable, // "Redo available"
    PaletteCmdUndo,    // "Undo"
    PaletteCmdRedo,    // "Redo"
    NoticeRuleDeleted,
    DisabledNeedUrlPath,
    DisabledNeedContent,
    ErrorActionRetry,
    ErrorActionOpenSettings,

    // ── MK-041: layout density toggles ──────────────────────────────────
    LayoutMoreWhen,
    LayoutFewerWhen,
    LayoutMoreSettings,
    LayoutFewerSettings,
    LayoutActiveHeader, // "{n} header" (pluralised in code)
    LayoutActiveBody,   // "{n} body" (pluralised in code)

    // ── MK-040: audience modes ───────────────────────────────────────────
    ModePickerTitle,
    ModeGuidedTitle,
    ModeGuidedDesc,
    ModeExpertTitle,
    ModeExpertDesc,
    ModePickerHint,
    ModePickerContinue,
    SettingsAudienceMode,
    ErrorShowDetails,
    ErrorHideDetails,

    // ── Locale ────────────────────────────────────────────────────────────
    /// D-17: the Settings field label for the language picker. Distinct from
    /// `NavSettings` (the navigation tab's own label, "Settings"), which the
    /// picker wrongly borrowed before this fix.
    SettingsLocale,
    LocaleEn,
    LocaleJa,

    // ── MK-064: fields the save did not apply ────────────────────────────
    UnappliedLabel,
    UnappliedBannerOne,
    UnappliedBannerMany,
    UnappliedFieldLine,
    UnappliedFieldLineNothing,
    UnappliedReasonStored,
    UnappliedReasonNothing,
    UnappliedFieldUrlPathOp,
    UnappliedFieldRespondMode,
    UnappliedFieldRespondFile,
    UnappliedFieldHeader,
    UnappliedFieldBody,
    UnappliedFieldRule,

    // ── MK-065: the rejection banner and the creation notice, in the user's language
    ProblemTitleWorkspaceSetting,
    ProblemTitleListenerPort,
    ProblemTitleRuleEdit,
    ProblemTitleResponseEdit,
    ProblemTitleHeaderCondition,
    ProblemTitleBodyCondition,
    ProblemTitleRuleWeight,
    ProblemTitleRulePriority,
    ProblemTitleConfigurationEdit,
    ProblemTitleWorkspaceReload,
    ProblemTitleRuntimeAction,
    ProblemTitleNewerSaved,
    ProblemTitleWorkspaceSave,
    ProblemTitleFallbackSave,
    ProblemTitleSaveIncomplete,
    ProblemTitleWorkspaceOpen,
    ProblemTitleRuleSetCreation,
    ProblemDetailFieldRejected,
    ProblemDetailEditContract,
    ProblemDetailCachedContract,
    ProblemDetailSaveContractVerified,
    ProblemDetailSaveContractUnverified,
    ProblemDetailRuntimeRetained,
    ProblemDetailNewerSaved,
    ProblemDetailWorkspaceSave,
    ProblemDetailFallbackSave,
    ProblemDetailSaveIncomplete,
    ProblemDetailAdmission,
    ProblemActionReload,
    ProblemActionRestart,
    ProblemActionRuntime,
    WizardCreatedNotice,
    WizardCreatedStarterEmpty,
    WizardCreatedStarterMinimal,
    WizardCreatedStarterShopApi,

    // ── MK-065 task 056: why a field was refused, one sentence per (identity, kind)
    ProblemDetailRejected,
    UnappliedDrawerLine,
    ReasonHostNotIp,
    ReasonPortRange,
    ReasonPatternEmpty,
    ReasonPathRelative,
    ReasonPathBackslash,
    ReasonPathEmptyComponent,
    ReasonPathDotComponent,
    ReasonPathEmpty,
    ReasonUrlOperatorWithoutPath,
    ReasonUrlPathWithoutOperator,
    ReasonMethod,
    ReasonHeaderName,
    ReasonNoValue,
    ReasonBodyPath,
    ReasonBodyJson,
    ReasonBodyNumber,
    ReasonBodyInteger,
    ReasonStatus,
    ReasonDelay,
    ReasonWeight,
    ReasonPriority,
    ReasonUnsaid,
    // ── MK-065 §4e: the rule, which is not a field
    UnappliedBannerRule,
    ReasonRuleUnmatched,
}
