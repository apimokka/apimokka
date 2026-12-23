//! Japanese strings: one exhaustive `match` over `Key`.
//!
//! Boundary decision: single-responsibility — the one table of Japanese
//! strings; the compiler's exhaustiveness check against `keys.rs` and `en.rs`
//! is the guarantee, and splitting the match would end it.

use super::Key;

pub fn t(key: Key) -> &'static str {
    match key {
        Key::AppName => "apimokka",
        Key::Tagline => "HTTP モックをビジュアルに作成",
        Key::EmptyNoWorkspaceOpen => "ワークスペースが開いていません。",
        Key::DisabledNoFileIo => "このモックアップではファイル I/O は未対応です",
        Key::BtnClose => "閉じる",
        Key::BtnCancel => "キャンセル",
        Key::BtnCreate => "ワークスペースを作成",
        Key::BtnSave => "保存",
        Key::BtnDiscard => "破棄",
        Key::BtnAdd => "追加",
        Key::BtnDelete => "削除",
        Key::BtnDuplicate => "複製",
        Key::BtnMoveUp => "上へ移動",
        Key::BtnMoveDown => "下へ移動",
        Key::BtnReplay => "リプレイ",
        Key::BtnRunTest => "テスト実行",
        Key::BtnCopyPath => "パスをコピー",
        Key::BtnOpenRule => "このルールを開く",
        Key::BtnInsertPath => "パスを挿入",
        Key::BtnJumpToIssue => "最初の問題へジャンプ",
        Key::BtnSaveAll => "すべて保存",
        Key::BtnReload => "リロード",
        Key::BtnRestart => "再起動",
        Key::BtnStartServer => "サーバー起動",
        Key::BtnStopServer => "サーバー停止",
        Key::BtnOpenWorkspace => "ワークスペースを開く",
        Key::BtnCreateWorkspace => "新規ワークスペース",
        Key::StatusRunning => "実行中",
        Key::StatusStopped => "停止中",
        Key::StatusStarting => "起動中",
        Key::StatusReloadPending => "リロード待ち",
        Key::StatusRestartRequired => "再起動が必要",
        Key::StatusReloadOnStart => "起動時にリロードを適用",
        Key::StatusRestartOnStart => "起動時に再起動を適用",
        Key::StatusError => "エラー",
        Key::StatusSaved => "保存済み",
        Key::StatusUnsaved => "未保存",
        Key::StatusSaving => "保存中…",
        Key::StatusSaveError => "保存エラー",
        Key::StatusTracePaused => "トレース一時停止",
        Key::StatusTraceConnecting => "トレース接続中",
        Key::StatusTraceError => "トレースエラー",
        Key::NavRoutes => "ルート",
        Key::NavTrace => "トレース",
        Key::NavScripts => "スクリプト",
        Key::NavSettings => "設定",
        Key::BtnCommandPalette => "コマンドパレット",
        Key::TraceStripToggle => "ライブトレース切替",
        Key::WelcomeHeroTagline => "HTTP モックをビジュアルに作成",
        Key::WelcomeOpenWorkspace => "ワークスペースを開く",
        Key::WelcomeCreateWorkspace => "新規ワークスペース",
        Key::WelcomeNoRecents => {
            "ワークスペースを作成してモックエンドポイントの作成を始めましょう。"
        }
        Key::WelcomeHowTitle => "リクエストの処理順序",
        Key::WelcomeHowMiddleware => "ミドルウェアスクリプト",
        Key::WelcomeHowRuleSets => "ルールセット",
        Key::WelcomeHowFallback => "フォールバックファイル",
        Key::DashTitle => "ワークスペース",
        Key::DashSearchPlaceholder => "ワークスペースを検索…",
        Key::DashPinnedSection => "ピン留め",
        Key::DashRecentSection => "最近使用",
        Key::DashLastOpened => "最終開封",
        Key::DashPinToggle => "ピン留めする",
        Key::DashUnpinToggle => "ピン留めを外す",
        Key::DashNoWorkspacesFound => "ワークスペースが見つかりません。",
        Key::WizardTitle => "ワークスペースを作成",
        Key::WizardIntroHint => {
            "ワークスペース名とフォルダを入力してください。詳細セクションには適切な初期値が設定されています。"
        }
        Key::WizardFieldName => "ワークスペース名",
        Key::WizardFieldFolder => "親フォルダ",
        Key::WizardSectionServer => "サーバー設定",
        Key::WizardSectionServerHint => "デフォルト: 127.0.0.1 : 8080、TLS無効",
        Key::WizardSectionStarter => "スターターコンテンツ",
        Key::WizardSectionStarterHint => "デフォルト: 基本REST + エラーサンプル",
        Key::WizardFieldHost => "ホスト",
        Key::WizardFieldPort => "ポート",
        Key::WizardFieldTls => "TLS有効",
        Key::WizardFieldTlsCert => "TLS証明書パス",
        Key::WizardFieldTlsKey => "TLSキーパス",
        Key::WizardStarterTemplate => "スターターテンプレート",
        Key::WizardStarterMinimal => "最小構成 — GET /health → 200（推奨）",
        Key::WizardStarterShopApi => {
            "Shop APIサンプル — 全機能の探索（2ルールセット、ストラテジー、フォールバック）"
        }
        Key::WizardStarterEmpty => "空のワークスペース — ルールなし",
        Key::WizardOverwriteGuide => "別のフォルダを選択するか、上書きを確認してください。",
        Key::WorkspaceMenuCurrent => "現在のワークスペース",
        Key::WorkspaceMenuOpen => "ワークスペースを開く…",
        Key::WorkspaceMenuCreate => "新規ワークスペース…",
        Key::RoutesRuleSets => "ルールセット",
        Key::RoutesFallbackFiles => "フォールバックファイル",
        Key::RoutesMiddleware => "ミドルウェアスクリプト",
        Key::RoutesRuleCountNoun => "ルール",
        Key::BtnAddRuleSet => "ルールセット追加",
        Key::BtnAddRule => "ルール追加",
        Key::WhenLabel => "WHEN",
        Key::RespondLabel => "RESPOND",
        Key::WhenArrow => "→",
        Key::RoutesRecentTraceActivity => "最近のトレースアクティビティ",
        Key::RoutesViewAllInTrace => "トレースですべて表示 →",
        Key::RoutesNoRecentMatches => "このルールに最近のマッチはありません。",
        Key::RoutesTraceRecordingOffNoMatches => {
            "このルールに最近のマッチはありません。トレースの記録はオフです。切り替えは「設定」の「トレース」にあります。"
        }
        Key::RoutesJumpToTraceEvent => "ジャンプ →",
        Key::UrlPathCardTitle => "URL パス",
        Key::UrlPathField => "/api/orders",
        Key::UrlPathOperator => "演算子",
        Key::UrlPathHint => "/api/orders のように入力してください。完全なURLは不要です。",
        Key::MethodCardTitle => "メソッド",
        Key::MethodAny => "指定なし",
        Key::HeadersCardTitle => "ヘッダー",
        Key::HeaderColumnName => "名前",
        Key::HeaderColumnOp => "演算子",
        Key::HeaderColumnValue => "値",
        Key::BtnAddHeader => "ヘッダー追加",
        Key::BodyCardTitle => "ボディ条件",
        Key::BodyColumnPath => "パス",
        Key::BodyColumnOp => "演算子",
        Key::BodyColumnValue => "値",
        Key::BtnAddBodyCondition => "ボディ条件追加",
        Key::BodyValuePlaceholder => "値",
        Key::BodyJsonpathWarn => {
            "ドット記法を使用してください（例: user.id）。JSONPath はサポートされていません。"
        }
        Key::BodyDottedPathHint => "ドット記法（例: user.id や items.0.name）を使用します。",
        Key::RespondCardTitle => "レスポンス",
        Key::RespondModeInline => "インラインテキスト",
        Key::RespondModeFile => "ファイル提供",
        Key::RespondBodyPlaceholder => "レスポンス本文…",
        Key::RespondStatusLabel => "ステータス",
        Key::RespondDelayLabel => "遅延",
        Key::RespondDelayUnit => "ms",
        Key::RespondMutexHint => "インラインテキストとファイル提供は同時に設定できません。",
        Key::InspectorTitle => "ルールインスペクター",
        Key::InspectorValidationTitle => "バリデーション",
        Key::InspectorValidationOk => "問題なし",
        Key::InspectorStrategyTitle => "ストラテジー",
        Key::InspectorWeightLabel => "重み",
        Key::InspectorPriorityLabel => "優先度",
        Key::InspectorActionsTitle => "クイックアクション",
        Key::SidebarDirtyMarker => "●",
        Key::SidebarMatchedMarker => "マッチ済み",
        Key::EmptyNoRuleSelected => {
            "左からルールを選択するか、新しいエンドポイントを作成してください。"
        }
        Key::EmptyNoRuleSelectedCta => "ルール追加",
        Key::EmptyBlankWorkspace => "ルールセットを追加してモックを開始しましょう。",
        Key::EmptyRuleSetNoRules => "このルールセットにはまだルールがありません。",
        Key::TraceTitle => "トレース",
        Key::TraceFilterMethod => "メソッド",
        Key::TraceFilterOutcome => "結果",
        Key::TraceFilterPath => "パスを含む…",
        Key::TracePause => "一時停止",
        Key::TraceResume => "再開",
        Key::TraceClear => "クリア",
        Key::TraceEmptyMessage => {
            "まだリクエストがありません。アプリを操作するか、サーバーにcurlしてください。"
        }
        Key::TraceRecordingOffNote => {
            "トレースの記録はオフです。以下は以前に観測されたイベントです。切り替えは「設定」の「トレース」にあります。"
        }
        Key::TraceRecordingOffEmpty => {
            "トレースの記録はオフで、観測されたイベントもありません。切り替えは「設定」の「トレース」にあります。"
        }
        Key::TracePauseUnavailable => "記録がオンになるまで一時停止は使えません。",
        Key::TracePausedNote => {
            "一時停止中です。このプレビューにはライブのイベントがまだ届かないため、止めるものはありません。"
        }
        Key::TraceDroppedEvents => "件のイベントが削除されました（キュー満杯）",
        Key::TraceMatchedLabel => "マッチ",
        Key::TraceFallbackLabel => "フォールバック",
        Key::TraceMissLabel => "ミス",
        Key::TraceErrorLabel => "エラー",
        Key::DetailTitle => "マッチ詳細",
        Key::DetailRequest => "リクエスト",
        Key::DetailOutcome => "結果",
        Key::DetailResponse => "レスポンス",
        Key::DetailMatchReasoning => "マッチの理由",
        Key::DetailClosestRule => "最も近いルール",
        Key::DetailConditionExpected => "期待値",
        Key::DetailConditionActual => "実際の値",
        Key::DetailConditionResult => "結果",
        Key::DetailConditionMatched => "マッチ",
        Key::DetailConditionFailed => "失敗",
        Key::DetailFallbackExplanation => {
            "フォールバックファイルで応答しました（一致するルールなし）。"
        }
        // MK-042
        Key::DetailMatchedRuleSet => "ルールセット",
        Key::DetailMatchedRule => "ルール",
        Key::DetailJumpToRule => "ルールへ移動",
        Key::DetailFallbackFile => "フォールバックファイル",
        Key::DetailFallbackStatus => "ステータス",
        Key::DetailJumpToFile => "ファイルへ移動",
        Key::DetailMissStatus => "ステータス",
        Key::DetailMissExplanation => "このリクエストに一致するルールがありませんでした。",
        Key::DetailMissCreateCta => "このパスにルールを作成",
        Key::DetailErrorKind => "エラーの種類",
        Key::DetailErrorMessage => "メッセージ",
        Key::DetailDroppedWarning => "件のイベントがこの前にドロップされました（キュー満杯）",
        // end MK-042 => "ルールが一致しませんでした。このパスはフォールバックファイルで処理されました。",
        Key::DetailErrorExplanation => {
            "ミドルウェアスクリプトがエラーをスローしました。ルールマッチングは実行されませんでした。"
        }
        Key::BtnReplayAsTestInput => "テスト入力として再実行",
        Key::BtnOpenMatchedRule => "マッチしたルールを開く",
        Key::BtnCopyRequest => "リクエストをコピー",
        Key::SettingsTitle => "設定",
        Key::SettingsSectionGeneral => "一般",
        Key::SettingsSectionServer => "サーバー",
        Key::SettingsSectionLogs => "ログ",
        Key::SettingsSectionTrace => "トレース",
        Key::SettingsSectionStrategy => "ストラテジー",
        Key::SettingsImpactSaveOnly => "保存のみ",
        Key::SettingsImpactReload => "保存後にリロードが必要",
        Key::SettingsImpactRestart => "保存後に再起動が必要",
        Key::SettingsWorkspaceName => "ワークスペース名",
        Key::SettingsHost => "ホスト",
        Key::SettingsPort => "ポート",
        Key::SettingsTls => "TLS有効",
        Key::SettingsTlsCert => "TLS証明書パス",
        Key::SettingsTlsKey => "TLSキーパス",
        Key::SettingsLogFile => "ログファイルパス",
        Key::SettingsLogLevel => "ログレベル",
        Key::SettingsTraceEnable => "トレースを有効にする",
        Key::SettingsTraceTransport => "トランスポート",
        Key::SettingsTraceQueueSize => "キューサイズ",
        Key::SettingsStrategy => "ルール選択ストラテジー",
        Key::SettingsFooterClean => "すべての変更が保存されました。",
        Key::SettingsFooterUnsaved => "未保存の変更があります — 保存して適用してください。",
        Key::SettingsFooterReload => "有効にするにはリロードが必要です。",
        Key::SettingsFooterRestart => "有効にするには再起動が必要です。",
        Key::ScriptsTitle => "スクリプト",
        Key::ScriptsEmptyMessage => "このワークスペースにミドルウェアスクリプトはありません。",
        Key::ScriptsEmptyExplanation => {
            "ミドルウェアスクリプトはルールマッチングの前に実行され、リクエストを変換できます。"
        }
        Key::ScriptsReadOnlyBadge => "読み取り専用",
        Key::ScriptsSelectToView => "表示するスクリプトを選択してください。",
        Key::BtnAddScript => "スクリプト追加 (.rhai)",
        Key::DrawerValidationTitle => "バリデーション",
        Key::DrawerValidationErrors => "エラー",
        Key::DrawerValidationWarnings => "警告",
        Key::DrawerValidationInfo => "情報",
        Key::DrawerOpenDiagnostic => "開く",
        Key::DrawerSaveDiffTitle => "保存差分",
        Key::DrawerSaveDiffCount => "ファイルが書き込まれます",
        Key::DrawerSaveDiffModified => "変更",
        Key::DrawerSaveDiffCreated => "新規",
        Key::DrawerSaveDiffRemoved => "削除",
        Key::DrawerViewDiff => "差分を表示",
        Key::DrawerLastSaveAttempt => "前回の保存試行",
        Key::DrawerCurrentUnsaved => "現在の未保存の変更",
        Key::DrawerNoUnsavedChanges => "未保存の変更はありません。",
        Key::DrawerUnsavedCountSingular => "件の未保存の変更があるファイル",
        Key::DrawerUnsavedCountPlural => "件の未保存の変更があるファイル",
        Key::SaveCompletionComplete => "完了",
        Key::SaveCompletionPartial => "一部完了",
        Key::SaveCompletionFailed => "失敗",
        Key::SaveCompletionIndeterminate => "不明",
        Key::SaveIntegrityFailure => "ワークスペース整合性エラー",
        Key::SaveVerifiedWritten => "書き込み確認済みの範囲",
        Key::SaveReportedWritten => "アダプター報告の書き込み（確定状態は未確認）",
        Key::SaveReportedDiffs => "アダプター報告の差分（確定状態は未確認）",
        Key::SaveReportedFailure => "アダプター報告の失敗（失敗範囲は未確認）",
        Key::SaveFailedFile => "失敗した範囲",
        Key::SaveFallbackWritten => "書き込み済みフォールバック範囲",
        Key::SaveRemainingScopes => "残りの範囲",
        Key::SaveAttemptPhases => "試行時のフェーズ",
        Key::SaveUnsavedPhase => "未保存",
        Key::SavePendingPhase => "保留中",
        Key::SaveNone => "なし",
        Key::SavePhaseNone => "なし",
        Key::SavePhaseReload => "リロード",
        Key::SavePhaseRestart => "再起動",
        Key::PaletteTitle => "コマンドパレット",
        Key::PaletteSearch => "コマンドを検索…",
        Key::PaletteNoMatch => "一致するコマンドなし",
        Key::PaletteCmdSave => "ワークスペースを保存",
        Key::PaletteCmdAddRule => "ルール追加",
        Key::PaletteCmdAddRuleSet => "ルールセット追加",
        Key::PaletteCmdTestRule => "現在のルールをテスト",
        Key::PaletteCmdToggleTrace => "ライブトレース切替",
        Key::PaletteCmdOpenValidation => "バリデーションを開く",
        Key::PaletteCmdOpenSaveDiff => "保存差分を開く",
        Key::PaletteCmdStartServer => "サーバー起動",
        Key::PaletteCmdStopServer => "サーバー停止",
        Key::PaletteCmdReload => "設定リロード",
        Key::PaletteCmdRestart => "サーバー再起動",
        Key::PaletteCmdSwitchWorkspace => "ワークスペース切替",
        Key::PaletteCmdToggleTheme => "テーマ切替",
        Key::PaletteCmdToggleAudienceMode => "ガイドモード切替",
        Key::PaletteCmdLocale => "言語変更",
        Key::PaletteCmdGoRoutes => "ルートへ移動",
        Key::PaletteCmdGoTrace => "トレースへ移動",
        Key::PaletteCmdGoScripts => "スクリプトへ移動",
        Key::PaletteCmdGoSettings => "設定へ移動",
        Key::TestRuleTitle => "ルールテスト",
        Key::TestRuleHint => {
            "選択中のルールに対してドライランマッチを実行します。ネットワーク通信は発生しません。"
        }
        Key::TestRuleMethod => "メソッド",
        Key::TestRulePath => "パス",
        Key::TestRuleComparedPath => "比較に使ったパス",
        Key::TestRuleHeaders => "ヘッダー（name: value、1行1件）",
        Key::TestRuleBody => "ボディ（JSON）",
        Key::TestRuleResultHint => "テストを実行して条件ごとの結果を確認してください。",
        Key::TestRuleMatched => "✓ マッチ",
        Key::TestRuleNoMatch => "◯ マッチなし",
        Key::TestRuleUnsupported => "? 検証できません",
        Key::TestRuleError => "! エラー",
        Key::TestRuleUnableVerify => {
            "このルールには採用済みマッチャーで利用できない条件があります。詳細は実行して確認してください。"
        }
        Key::TestRuleConditionPassed => "成功",
        Key::TestRuleConditionFailed => "失敗",
        Key::TestRuleConditionUnsupported => "未対応",
        Key::TestRuleConditionError => "エラー",
        Key::TestRuleReasonUnsupportedMethod => "設定されたメソッドは未対応です",
        Key::TestRuleReasonNoSelection => "ルールが選択されていません",
        Key::TestRuleReasonInvalidMethod => "メソッドが無効です",
        Key::TestRuleReasonInvalidHeader => "ヘッダー入力が無効です",
        Key::TestRuleReasonDuplicateHeader => "ヘッダーが重複しています",
        Key::TestRuleReasonInvalidBody => "ボディが有効なJSONではありません",
        Key::TestRuleReasonInvalidConfig => "設定値が無効です",
        Key::TestRuleScopeSelection => "選択",
        Key::TestRuleScopeRequestMethod => "リクエストメソッド",
        Key::TestRuleScopeHeaderLine => "ヘッダー行",
        Key::TestRuleScopeRequestBody => "リクエストボディ",
        Key::DottedPathTitle => "ドットパスアシスタント",
        Key::DottedPathPasteLabel => "サンプルJSONを貼り付け",
        Key::DottedPathTreeLabel => "JSONツリー",
        Key::DottedPathSelectedLabel => "選択中のパス:",
        Key::DottedPathJsonError => "JSONが無効です。入力を確認してください。",
        Key::DottedPathEmpty => "サンプルJSONを貼り付けてパスを作成してください。",
        Key::DottedPathJsonpathHint => {
            "ドット記法を使用してください（例: user.id）。JSONPathはサポートされていません。"
        }
        Key::BtnUse => "使用",
        Key::ConfirmProceed => "実行",
        Key::ConfirmDeleteRule => "ルールを削除しますか？",
        Key::ConfirmDeleteRuleBody => "選択中のルールが削除されます。",
        Key::ConfirmDeleteRuleSet => "ルールセットを削除しますか？",
        Key::ConfirmDeleteRuleSetBody => "ファイルとそのルールがすべて削除されます。",
        Key::ConfirmDiscardChanges => "未保存の変更を破棄しますか？",
        Key::ConfirmDiscardChangesBody => "編集内容が失われます。",
        Key::ConfirmSwitchWorkspace => "ワークスペースを切り替えますか？",
        Key::ConfirmSwitchWorkspaceBody => "未保存の編集が失われます。",
        Key::ConfirmOverwriteWorkspace => "既存のワークスペースを上書きしますか？",
        Key::ConfirmOverwriteWorkspaceBody => "フォルダ内の既存ファイルが置き換えられます。",
        Key::ConfirmCreateWorkspace => "ワークスペースを作成しますか？",
        Key::ConfirmCreateWorkspaceBody => "未保存の編集が失われます。",
        Key::SettingsSectionAppearance => "外観",
        Key::SettingsTheme => "テーマ",
        Key::SettingsThemeLight => "ライト",
        Key::ThemeLight => "ライト",
        Key::ThemeDark => "ダーク",
        Key::ThemeHighContrastLight => "ハイコントラスト・ライト",
        Key::ThemeHighContrastDark => "ハイコントラスト・ダーク",
        Key::SettingsThemeDark => "ダーク",
        Key::SettingsKeyboardSection => "キーボードショートカット",
        Key::SettingsPaletteShortcut => "コマンドパレット  \u{2318}K · Ctrl+K",

        Key::HintBodyPath => {
            "JSONリクエストボディをドット記法(user.id、items.0.sku)で照合します。             JSONPathではありません \u{2014} $.foo は使えません。"
        }
        Key::HintUrlOp => {
            "受信URLパスの比較方法: Equal、StartsWith、Contains、EndsWith、WildCard、NotEqual。"
        }
        Key::RuleSetConfigStrategy => "ストラテジー",
        Key::RuleSetConfigMoreOptions => "ルールセットの詳細設定",
        Key::RuleSetConfigFewerOptions => "詳細設定を隠す",
        Key::DrawerValidationOk => "\u{2713} バリデーション問題なし",
        Key::DrawerValidationWorkspace => "ワークスペース",
        Key::DrawerSaveDiffChangedRules => "ルール \u{00B7}",
        Key::DrawerSaveDiffFallbackMod => "JSONコンテンツが変更されました",

        Key::RuleEditorValidationWarning => "バリデーション警告",
        Key::RuleWeightLabel => "重み",
        Key::RuleWeightHint => {
            "WeightedRandomが有効なとき、このルールが選ばれる相対的な確率。デフォルト:1。"
        }
        Key::RulePriorityLabel => "優先度",
        Key::RulePriorityHint => {
            "Priorityストラテジー使用時、最高優先度のルールが勝ちます。負の値も可。"
        }

        Key::HintStrategy => {
            "複数のルールが一致した場合の選択方法(FirstMatch、WeightedRandom、Priority、RoundRobin)。"
        }
        Key::HintHeaderOp => "ヘッダー値の比較方法。Exists と Absent は値フィールドを無視します。",
        Key::UndoLabel => "元に戻す",
        Key::RedoLabel => "やり直す",
        Key::UndoRuleDeleted => "ルールを削除しました",
        Key::UndoRuleAdded => "ルールを追加しました",
        Key::UndoRuleMoved => "ルールを移動しました",
        Key::UndoSettingChanged => "設定を変更しました",
        Key::UndoUrlPathEdited => "URLパスを変更しました",
        Key::UndoMethodChanged => "メソッドを変更しました",
        Key::UndoResponseChanged => "レスポンスを変更しました",
        Key::UndoWeightChanged => "重みを変更しました",
        Key::UndoPriorityChanged => "優先度を変更しました",
        Key::UndoHeaderAdded => "ヘッダーを追加しました",
        Key::UndoHeaderChanged => "ヘッダーを変更しました",
        Key::UndoHeaderDeleted => "ヘッダーを削除しました",
        Key::UndoHeadersCleared => "ヘッダーをすべて削除しました",
        Key::UndoBodyAdded => "ボディ条件を追加しました",
        Key::UndoBodyChanged => "ボディ条件を変更しました",
        Key::UndoBodyDeleted => "ボディ条件を削除しました",
        Key::UndoBodiesCleared => "ボディ条件をすべて削除しました",
        Key::UndoRuleSetAdded => "ルールセットを追加しました",
        Key::UndoRuleSetDeleted => "ルールセットを削除しました",
        Key::UndoFallbackSavedOne => "{name} を保存しました",
        Key::UndoFallbackSavedMany => "{count} 件のファイルを保存しました",
        Key::UndoRedoAvailable => "やり直せます",
        Key::PaletteCmdUndo => "元に戻す",
        Key::PaletteCmdRedo => "やり直す",
        Key::NoticeRuleDeleted => "ルールを削除しました",
        Key::DisabledNeedUrlPath => "先にURLパスを入力してください",
        Key::DisabledNeedContent => "先にレスポンス内容を追加してください",
        Key::ErrorActionRetry => "再試行",
        Key::ErrorActionOpenSettings => "設定を開く",

        Key::LayoutMoreWhen => "詳細な一致条件",
        Key::LayoutFewerWhen => "詳細条件を隠す",
        Key::LayoutMoreSettings => "詳細設定",
        Key::LayoutFewerSettings => "詳細設定を隠す",
        Key::LayoutActiveHeader => "ヘッダー",
        Key::LayoutActiveBody => "ボディ",

        Key::ModePickerTitle => "apimokka のガイド方法を選んでください",
        Key::ModeGuidedTitle => "ガイド付き",
        Key::ModeGuidedDesc => "作業中に補足説明を表示します。HTTPモックに不慣れな方向け。",
        Key::ModeExpertTitle => "エキスパート",
        Key::ModeExpertDesc => "補足説明なしのコンパクト表示。操作に慣れている方向け。",
        Key::ModePickerHint => "設定でいつでも変更できます。",
        Key::ModePickerContinue => "続ける",
        Key::SettingsAudienceMode => "ガイド",
        Key::ErrorShowDetails => "詳細を表示",
        Key::ErrorHideDetails => "詳細を隠す",

        Key::SettingsLocale => "言語",
        Key::LocaleEn => "EN",
        Key::LocaleJa => "JA",

        Key::FallbackEditorHeading => "ファイルベースルート",
        Key::FallbackServesLabel => "提供URL:",
        Key::FallbackRouteExplanation => {
            "このパスへのリクエストにルールが一致しない場合、このファイルが返されます。\
             下のJSONを編集してレスポンスボディを変更してください。"
        }
        Key::FallbackContentLabel => "レスポンスボディ",
        Key::FallbackStatusLabel => "ステータスコード",
        Key::FallbackFormatJson => "JSON整形",
        Key::BtnAddFallbackFile => "ファイル追加",
        Key::BtnSaveFilePrefix => "保存",
        Key::FallbackEmptyHint => "サイドバーからファイルを選択して内容を編集してください。",
        Key::BtnRevert => "元に戻す",
        Key::FallbackJsonValid => "✓ 有効なJSON",
        Key::FallbackJsonInvalid => "⚠ 無効なJSON — そのまま返されます",
        Key::FallbackSavedHint => "保存済み — 次のリクエストから反映されます。",
        Key::FallbackUnsavedHint => "未保存の変更があります。",
        Key::ConfirmRevertFile => "ファイルを元に戻しますか？",
        Key::ConfirmRevertFileBody => "このファイルの未保存の編集が破棄されます。",
        Key::UnappliedLabel => "未適用",
        Key::UnappliedBannerOne => "保存しました。「{field}」は適用されていません。{reason}",
        Key::UnappliedBannerMany => "保存しました。{count} 件の変更が適用されていません。",
        Key::UnappliedFieldLine => "未適用。保存されている値は {value} です。",
        Key::UnappliedFieldLineNothing => {
            "未適用。このフィールドには保存されている値がありません。"
        }
        Key::UnappliedReasonStored => "保存されている値は {value} です。",
        Key::UnappliedReasonNothing => "保存されている値はありません。",
        Key::UnappliedFieldUrlPathOp => "URLパスの演算子",
        Key::UnappliedFieldRespondMode => "レスポンスモード",
        Key::UnappliedFieldRespondFile => "レスポンスファイル",
        Key::UnappliedFieldHeader => "ヘッダー条件 {n}",
        Key::UnappliedFieldBody => "ボディ条件 {n}",
        Key::UnappliedFieldRule => "このルール",
        Key::ProblemTitleWorkspaceSetting => "ワークスペース設定を変更できませんでした",
        Key::ProblemTitleListenerPort => "リスナーポートを変更できませんでした",
        Key::ProblemTitleRuleEdit => "ルールを変更できませんでした",
        Key::ProblemTitleResponseEdit => "レスポンスを変更できませんでした",
        Key::ProblemTitleHeaderCondition => "ヘッダー条件を変更できませんでした",
        Key::ProblemTitleBodyCondition => "ボディ条件を変更できませんでした",
        Key::ProblemTitleRuleWeight => "ルールの重みを変更できませんでした",
        Key::ProblemTitleRulePriority => "ルールの優先度を変更できませんでした",
        Key::ProblemTitleConfigurationEdit => "設定の変更を適用できませんでした",
        Key::ProblemTitleWorkspaceReload => "ワークスペースの再読み込みが必要です",
        Key::ProblemTitleRuntimeAction => "サーバー操作に失敗しました",
        Key::ProblemTitleNewerSaved => "新しい保存済み設定が未反映です",
        Key::ProblemTitleWorkspaceSave => "ワークスペースの保存に失敗しました",
        Key::ProblemTitleFallbackSave => "フォールバックの保存に失敗しました",
        Key::ProblemTitleSaveIncomplete => "保存が完了しませんでした",
        Key::ProblemTitleWorkspaceOpen => "ワークスペースを開けませんでした",
        Key::ProblemTitleRuleSetCreation => "ルールセットを作成できませんでした",
        Key::ProblemDetailFieldRejected => {
            "ワークスペースの内容は変更されていません。フィールドを修正して、もう一度お試しください。"
        }
        Key::ProblemDetailEditContract => {
            "ワークスペースは状態を変更しましたが、その結果が編集契約に違反しています。編集を続ける前にワークスペースを再読み込みしてください。"
        }
        Key::ProblemDetailCachedContract => {
            "キャッシュされたワークスペースは保持されましたが、検証結果がワークスペースポートと一致しません。編集を続ける前に再読み込みしてください。"
        }
        Key::ProblemDetailSaveContractVerified => {
            "検証済みの保存範囲は保持されましたが、ワークスペースの結果が保存契約に違反しています。編集または再試行の前にワークスペースを再読み込みしてください。"
        }
        Key::ProblemDetailSaveContractUnverified => {
            "アダプターの結果が保存契約に違反しているため、ワークスペースの確定状態を検証できませんでした。編集または再試行の前にワークスペースを再読み込みしてください。"
        }
        Key::ProblemDetailRuntimeRetained => {
            "保存済み設定の実行フェーズは保持されました。利用可能なサーバー操作をもう一度実行してください。"
        }
        Key::ProblemDetailNewerSaved => {
            "サーバー操作は成功しました。新しい保存済み設定には{action}が必要です。"
        }
        Key::ProblemDetailWorkspaceSave => {
            "直前の保存を確認してください。検証済みの範囲は保持されています。残りの範囲をもう一度保存してください。"
        }
        Key::ProblemDetailFallbackSave => {
            "直前の保存を確認してください。書き込みに成功した範囲は保持されています。残りのフォールバックファイルをもう一度保存してください。"
        }
        Key::ProblemDetailSaveIncomplete => "もう一度保存する前に、直前の保存を確認してください。",
        Key::ProblemDetailAdmission => {
            "このワークスペースには受け入れられない設定が含まれています。修正して、もう一度お試しください。"
        }
        Key::ProblemActionReload => "再読み込み",
        Key::ProblemActionRestart => "再起動",
        Key::ProblemActionRuntime => "サーバー操作",
        Key::WizardCreatedNotice => "ワークスペース「{name}」を作成しました。{starter}",
        Key::WizardCreatedStarterEmpty => "ルールセットを追加して始めましょう。",
        Key::WizardCreatedStarterMinimal => "はじめの一歩として GET /health ルールを用意しました。",
        Key::WizardCreatedStarterShopApi => "Shop API のサンプルルールを読み込みました。",
        Key::ProblemDetailRejected => "{reason}ワークスペースの内容は変更されていません。",
        Key::UnappliedDrawerLine => "{label}: {field}。{reason}",
        Key::ReasonHostNotIp => "ホストは IP アドレスで指定してください（例: 127.0.0.1）。",
        Key::ReasonPortRange => "ポートは 1〜65535 の数値で指定してください。",
        Key::ReasonPatternEmpty => {
            "一覧に空のパターンがあります。削除するか、値を入力してください。"
        }
        Key::ReasonPathRelative => {
            "パスはワークスペースフォルダーからの相対パスで指定してください。"
        }
        Key::ReasonPathBackslash => "フォルダーの区切りには \\ ではなく / を使用してください。",
        Key::ReasonPathEmptyComponent => "パスに空のフォルダー名があります。",
        Key::ReasonPathDotComponent => "パスに . や .. は使用できません。",
        Key::ReasonPathEmpty => "ファイルパスを入力してください。",
        Key::ReasonUrlOperatorWithoutPath => {
            "演算子には URL パスが必要です。パスを入力するか、演算子を解除してください。"
        }
        Key::ReasonUrlPathWithoutOperator => {
            "URL パスには演算子が必要です。比較方法を選択してください。"
        }
        Key::ReasonMethod => {
            "メソッドは GET、POST、PUT、PATCH、DELETE のいずれか、または空（すべてのメソッド）で指定してください。"
        }
        Key::ReasonHeaderName => "ヘッダー名には英数字と - のみ使用できます。",
        Key::ReasonNoValue => "Exists と Absent は値を取りません。",
        Key::ReasonBodyPath => {
            "user.id や items.0.sku のようなドット区切りのパスで指定してください（JSONPath は使用できません）。"
        }
        Key::ReasonBodyJson => "期待値は有効な JSON で指定してください。",
        Key::ReasonBodyNumber => "期待値は数値で指定してください。",
        Key::ReasonBodyInteger => "期待値は整数で指定してください。",
        Key::ReasonStatus => {
            "ステータスは 100〜599 のコードで指定してください。コードのあとに理由句を続けることもできます（例: 404 Not Found）。"
        }
        Key::ReasonDelay => "遅延はミリ秒単位の整数で指定してください。",
        Key::ReasonWeight => "重みは 0 以上の整数で指定してください。",
        Key::ReasonPriority => "優先度は整数で指定してください。",
        Key::ReasonUnsaid => {
            "値は受け付けられませんでしたが、理由を提示できません。下の詳細に原因が示されます。"
        }
        Key::UnappliedBannerRule => "保存しました。ルール「{rule}」は適用されていません。{reason}",
        Key::ReasonRuleUnmatched => {
            "どのフィールドが異なるかを特定できませんでした。ルールを開いて確認してください。"
        }
    }
}
