//! Task 043 step 2 — the headless layout matrix (level 2 of the owner's test
//! optimisation rules): layout properties asserted on the rendered tree, with
//! no window, across **size × theme × locale × audience mode**, on every
//! `cargo test`. It replaces the step-1 spike; D-31 and D-33 are its
//! regression anchors.
//!
//! Boundary decision: single-responsibility — this file is one level of the
//! verification model, the headless UI. The layout table, its rule engine and
//! that engine's self-test are meant to be read together; the typing cases
//! (D-37, D-40) and the banner's ✕ (D-41) at the end share the same candidate
//! collection and live-tree harness, and splitting them would duplicate both.
//!
//! Three rules, all structural — never exact pixels, because the simulator
//! draws bundled Fira Sans where the real window draws the system sans:
//!
//! 1. **Nothing declared is lost.** Every non-empty text and every text input
//!    has non-zero width and height (D-31's PATCH/DELETE were 0.0 wide; D-33's
//!    header value was 0 px).
//! 2. **Nothing is clipped sideways.** The tree has no horizontal scrolling,
//!    so a laid-out item must be inside the window horizontally and its
//!    visible bounds must keep its full width.
//! 3. **Vertical loss only behind a scrollable.** An item that is partly or
//!    wholly out of view (`visible_bounds` cut or `None`) must lie inside some
//!    scrollable's content bounds — "below the fold", reachable — otherwise
//!    something outside a scrollable is clipping it.
//!
//! Plus named checks on the groups this programme has lost before: the six
//! method choices, both respond modes (each one line), and the header and body
//! condition fields.
//!
//! Which bounds each check uses: `visible_bounds` for anything above the fold
//! (the stronger assertion, the one that caught D-31), layout `bounds()` plus
//! containment in a scrollable's `content_bounds` for anything below it, and
//! layout `bounds()` alone for the condition fields at 880x700 because they
//! sit below the fold there (a deliberate second choice, per the review).
//!
//! Japanese needs a CJK font on the runner (the simulator's bundled Fira Sans
//! has none); without one labels measure *narrower* and overflow checks would
//! pass spuriously, so the matrix refuses to run Japanese cells until
//! 「メソッド」 measures ≥ 55 px (any CJK font gives ~64; the Latin fallback
//! gave 42.6).

use super::*;
use crate::message::Message;
use apimokka_i18n::{Key, Locale};
use apimokka_model::AudienceMode;
use iced::{Rectangle, Size};
use iced_test::Simulator;
use iced_test::selector::Candidate;
use std::fmt::Write as _;

// ── The declarative table ─────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
enum Surface {
    ModePicker,
    Welcome,
    Dashboard,
    Wizard,
    RoutesEmpty,
    Editor,
    /// Guided with the "more matching criteria" section expanded.
    EditorMore,
    TestRule,
    Settings,
    SettingsMore,
    SaveDiff,
    Validation,
    Palette,
    WorkspaceMenu,
    Trace,
}

use Surface::*;

const BOTH: &[Option<AudienceMode>] = &[Some(AudienceMode::Guided), Some(AudienceMode::Expert)];
const GUIDED: &[Option<AudienceMode>] = &[Some(AudienceMode::Guided)];
const NONE: &[Option<AudienceMode>] = &[None];

/// (surface, audience modes it is built in). A new surface is one row.
const SURFACES: &[(Surface, &[Option<AudienceMode>])] = &[
    (ModePicker, NONE),
    (Welcome, GUIDED),
    (Dashboard, GUIDED),
    (Wizard, BOTH),
    (RoutesEmpty, BOTH),
    (Editor, BOTH),
    (EditorMore, GUIDED),
    (TestRule, BOTH),
    (Settings, BOTH),
    (SettingsMore, GUIDED),
    (SaveDiff, GUIDED),
    (Validation, GUIDED),
    (Palette, GUIDED),
    (WorkspaceMenu, GUIDED),
    (Trace, GUIDED),
];

/// 880x700 is decision 7's smallest mandated window; 1280x800 its baseline.
const SIZES: &[(f32, f32)] = &[(880.0, 700.0), (1280.0, 800.0)];
const THEMES: &[ThemeChoice] = &[
    ThemeChoice::Light,
    ThemeChoice::Dark,
    ThemeChoice::HighContrastLight,
    ThemeChoice::HighContrastDark,
];
const LOCALES: &[Locale] = &[Locale::En, Locale::Ja];

fn setup(surface: Surface, mode: Option<AudienceMode>, locale: Locale, theme: ThemeChoice) -> App {
    let mut a = App::new().0;
    a.update(Message::ChangeLocale(locale));
    a.update(Message::SetTheme(theme));
    let Some(mode) = mode else { return a };
    a.update(Message::ChooseAudienceMode(mode));
    match surface {
        ModePicker | Welcome => return a,
        Dashboard => {
            a.update(Message::GoDashboard);
            return a;
        }
        Wizard => {
            a.update(Message::GoWizard);
            for section in 0..3 {
                a.update(Message::WizardToggleSection(section));
            }
            return a;
        }
        _ => {}
    }
    a.update(Message::OpenWorkspace("test".into()));
    match surface {
        RoutesEmpty | SaveDiff | Validation | Palette | WorkspaceMenu | Trace | Settings
        | SettingsMore => {}
        Editor | EditorMore | TestRule => {
            let id = a.snapshot.as_ref().unwrap().rule_sets[0].rules[2].id;
            a.update(Message::SelectRule(id));
        }
        ModePicker | Welcome | Dashboard | Wizard => unreachable!(),
    }
    match surface {
        EditorMore => a.update(Message::ToggleRuleWhenMore),
        TestRule => a.update(Message::TestRuleOpen),
        Settings => a.update(Message::SwitchTab(crate::selection::WorkspaceTab::Settings)),
        SettingsMore => {
            a.update(Message::SwitchTab(crate::selection::WorkspaceTab::Settings));
            a.update(Message::ToggleSettingsAdvancedMore);
        }
        SaveDiff => a.update(Message::OpenSaveDiffDrawer),
        Validation => a.update(Message::OpenValidationDrawer),
        Palette => a.update(Message::ToggleCommandPalette),
        WorkspaceMenu => a.update(Message::ToggleWorkspaceMenu),
        Trace => a.update(Message::SwitchTab(crate::selection::WorkspaceTab::Trace)),
        _ => {}
    }
    a
}

// ── What the harness reports ──────────────────────────────────────────────

#[derive(Clone, Debug)]
struct Item {
    text: String,
    is_input: bool,
    bounds: Rectangle,
    visible: Option<Rectangle>,
}

#[derive(Clone, Debug, Default)]
struct Tree {
    items: Vec<Item>,
    scroll_content: Vec<Rectangle>,
}

fn inspect(app: &App, size: Size) -> Tree {
    let mut ui = Simulator::with_size(iced::Settings::default(), size, app.view());
    let mut tree = Tree::default();
    // `find` stops at the first match; a selector that never matches visits
    // every candidate, which is how the whole tree is collected.
    let _ = ui.find(|c: Candidate<'_>| -> Option<()> {
        match c {
            Candidate::Text {
                content,
                bounds,
                visible_bounds,
                ..
            } => tree.items.push(Item {
                text: content.to_owned(),
                is_input: false,
                bounds,
                visible: visible_bounds,
            }),
            Candidate::TextInput {
                state,
                bounds,
                visible_bounds,
                ..
            } => tree.items.push(Item {
                text: state.text().to_owned(),
                is_input: true,
                bounds,
                visible: visible_bounds,
            }),
            Candidate::Scrollable { content_bounds, .. } => {
                tree.scroll_content.push(content_bounds)
            }
            _ => {}
        }
        None
    });
    tree
}

// ── The rule engine (pure: data in, violations out) ───────────────────────

const EPS: f32 = 0.6;

fn contains(outer: Rectangle, inner: Rectangle) -> bool {
    outer.x - EPS <= inner.x
        && inner.x + inner.width <= outer.x + outer.width + EPS
        && outer.y - EPS <= inner.y
        && inner.y + inner.height <= outer.y + outer.height + EPS
}

fn generic_violations(tree: &Tree, size: Size) -> Vec<String> {
    let mut out = Vec::new();
    for it in &tree.items {
        if it.text.is_empty() && !it.is_input {
            continue;
        }
        let name = format!("{:?}", it.text);
        let b = it.bounds;
        if b.width <= 0.0 || b.height <= 0.0 {
            out.push(format!("{name}: zero size {}x{}", b.width, b.height));
            continue;
        }
        if b.x < -EPS || b.x + b.width > size.width + EPS {
            out.push(format!(
                "{name}: outside the window horizontally ({:.1}..{:.1} of {})",
                b.x,
                b.x + b.width,
                size.width
            ));
        }
        let behind_scroll = tree.scroll_content.iter().any(|c| contains(*c, b));
        match it.visible {
            Some(v) => {
                if v.width < b.width - EPS {
                    out.push(format!(
                        "{name}: clipped sideways (visible {:.1} of {:.1} px wide)",
                        v.width, b.width
                    ));
                } else if v.height < b.height - EPS && !behind_scroll {
                    out.push(format!("{name}: clipped vertically outside any scrollable (visible {:.1} of {:.1} px)", v.height, b.height));
                }
            }
            None if !behind_scroll => {
                out.push(format!(
                    "{name}: not visible and not inside any scrollable's content"
                ));
            }
            None => {}
        }
    }
    out
}

fn find<'t>(tree: &'t Tree, text: &str) -> Vec<&'t Item> {
    tree.items.iter().filter(|i| i.text == text).collect()
}

/// A short label must stay on one line. 27 px is 1.5 × the 18.2 px LABEL line.
const ONE_LINE_MAX_HEIGHT: f32 = 27.0;

fn named_violations(
    app: &App,
    tree: &Tree,
    surface: Surface,
    mode: Option<AudienceMode>,
) -> Vec<String> {
    let mut out = Vec::new();
    // Non-vacuity: the cell really is the surface it names. A `setup` that
    // landed on the wrong screen would otherwise pass every layout rule.
    let anchor = match surface {
        ModePicker => Key::ModePickerTitle,
        Welcome => Key::WelcomeOpenWorkspace,
        Dashboard => Key::DashTitle,
        Wizard => Key::WizardTitle,
        RoutesEmpty | Editor | EditorMore => Key::MethodCardTitle,
        TestRule => Key::TestRuleTitle,
        Settings | SettingsMore => Key::SettingsTitle,
        SaveDiff => Key::DrawerSaveDiffTitle,
        Validation => Key::DrawerValidationTitle,
        Palette => Key::PaletteTitle,
        WorkspaceMenu => Key::WorkspaceMenuCreate,
        Trace => Key::TraceTitle,
    };
    if surface != RoutesEmpty && find(tree, app.t(anchor)).is_empty() {
        out.push(format!(
            "anchor text {:?} missing — the cell is not the {surface:?} surface",
            app.t(anchor)
        ));
    }
    let need_one_line = |label: &str, what: &str, out: &mut Vec<String>| {
        let found = find(tree, label);
        if found.is_empty() {
            out.push(format!("{what} {label:?} is not drawn at all"));
        }
        for i in found {
            if i.bounds.height > ONE_LINE_MAX_HEIGHT {
                out.push(format!(
                    "{what} {label:?} wraps ({:.1} px tall, {:.1} wide)",
                    i.bounds.height, i.bounds.width
                ));
            }
        }
    };
    if matches!(surface, Editor | EditorMore) {
        // D-31/D-32/D-34: every method choice and both response modes, one line each.
        for m in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            need_one_line(m, "method choice", &mut out);
        }
        need_one_line(app.t(Key::MethodAny), "method choice", &mut out);
        need_one_line(app.t(Key::RespondModeInline), "respond mode", &mut out);
        need_one_line(app.t(Key::RespondModeFile), "respond mode", &mut out);

        // D-33: the condition fields have real width where they are shown.
        let shown = mode == Some(AudienceMode::Expert) || surface == EditorMore;
        if shown {
            // A value a user must read and type needs ~100 px, at any width.
            let min_value = 100.0;
            for (v, min, what) in [
                ("content-type", 80.0, "header name"),
                ("application/json", min_value, "header value"),
                ("action", 80.0, "body path"),
                ("create", min_value, "body value"),
                ("items.0.qty", 80.0, "body path"),
                ("0.0", min_value, "body value"),
            ] {
                let found: Vec<_> = find(tree, v).into_iter().filter(|i| i.is_input).collect();
                match found.first() {
                    None => out.push(format!("{what} input {v:?} is not drawn")),
                    Some(i) if i.bounds.width < min => {
                        out.push(format!(
                            "{what} input {v:?} is {:.1} px wide (< {min})",
                            i.bounds.width
                        ));
                    }
                    _ => {}
                }
            }
            let removes = find(tree, "✕").len();
            if removes < 3 {
                out.push(format!("only {removes} remove buttons for 3 conditions"));
            }
            let assistants = find(tree, "…").len();
            if assistants < 2 {
                out.push(format!(
                    "only {assistants} path-assistant buttons for 2 body conditions"
                ));
            }
        }
        // The CJK precondition lives in `japanese_needs_a_cjk_font`; a cell
        // that reaches here has already passed it.
    }
    out
}

// ── The tests ─────────────────────────────────────────────────────────────

fn cjk_width() -> f32 {
    let app = setup(
        Editor,
        Some(AudienceMode::Expert),
        Locale::Ja,
        ThemeChoice::Light,
    );
    let tree = inspect(&app, Size::new(880.0, 700.0));
    find(&tree, app.t(Key::MethodCardTitle))
        .first()
        .map(|i| i.bounds.width)
        .unwrap_or(0.0)
}

#[test]
fn japanese_needs_a_cjk_font() {
    let w = cjk_width();
    assert!(
        w >= 55.0,
        "no CJK font on this runner: 「メソッド」 measures {w:.1} px (a real CJK font gives ~64, the Latin \
         fallback ~42.6). Japanese layout cells would pass spuriously — install a CJK font \
         (Noto Sans CJK) or pin one as a fixture."
    );
}

#[test]
fn layout_matrix_size_theme_locale_mode() {
    let cjk = cjk_width() >= 55.0;
    let mut failures: Vec<String> = Vec::new();
    let mut cells = 0usize;
    for &(surface, modes) in SURFACES {
        for &mode in modes {
            for &theme in THEMES {
                for &locale in LOCALES {
                    if locale == Locale::Ja && !cjk {
                        continue; // reported by `japanese_needs_a_cjk_font`
                    }
                    for &(w, h) in SIZES {
                        cells += 1;
                        let size = Size::new(w, h);
                        let app = setup(surface, mode, locale, theme);
                        let tree = inspect(&app, size);
                        let mut v = generic_violations(&tree, size);
                        v.extend(named_violations(&app, &tree, surface, mode));
                        for msg in v {
                            failures.push(format!(
                                "{surface:?} / {} / {w}x{h} / {theme:?} / {locale:?}: {msg}",
                                mode.map_or("-".into(), |m| format!("{m:?}"))
                            ));
                        }
                    }
                }
            }
        }
    }
    let mut report = String::new();
    for f in failures.iter().take(60) {
        let _ = writeln!(report, "  {f}");
    }
    assert!(
        failures.is_empty(),
        "{} layout violation(s) in {cells} cells (first 60):\n{report}",
        failures.len()
    );
}

/// The rule engine itself, on synthetic data: it must flag each failure shape
/// and pass a clean tree, or a green matrix means nothing.
#[test]
fn the_rule_engine_flags_each_failure_shape_and_passes_a_clean_tree() {
    let r = |x, y, w, h| Rectangle {
        x,
        y,
        width: w,
        height: h,
    };
    let item = |text: &str, bounds: Rectangle, visible: Option<Rectangle>| Item {
        text: text.into(),
        is_input: false,
        bounds,
        visible,
    };
    let win = Size::new(880.0, 700.0);
    let scroll = vec![r(0.0, 100.0, 880.0, 2000.0)];
    let ok = Tree {
        items: vec![
            item(
                "fine",
                r(10.0, 10.0, 50.0, 18.0),
                Some(r(10.0, 10.0, 50.0, 18.0)),
            ),
            item("below the fold", r(10.0, 900.0, 50.0, 18.0), None),
            item(
                "straddles",
                r(10.0, 690.0, 50.0, 18.0),
                Some(r(10.0, 690.0, 50.0, 10.0)),
            ),
            item("", r(0.0, 0.0, 0.0, 0.0), None),
        ],
        scroll_content: scroll.clone(),
    };
    assert_eq!(generic_violations(&ok, win), Vec::<String>::new());

    let bad = |it: Item| {
        generic_violations(
            &Tree {
                items: vec![it],
                scroll_content: scroll.clone(),
            },
            win,
        )
    };
    assert_eq!(
        bad(item("DELETE", r(10.0, 150.0, 0.0, 18.0), None)).len(),
        1,
        "zero width (D-31)"
    );
    assert_eq!(
        bad(item(
            "cut",
            r(10.0, 150.0, 50.0, 18.0),
            Some(r(10.0, 150.0, 20.0, 18.0))
        ))
        .len(),
        1,
        "clipped sideways"
    );
    let off = bad(item(
        "off",
        r(900.0, 150.0, 50.0, 18.0),
        Some(r(900.0, 150.0, 50.0, 18.0)),
    ));
    assert!(
        off.iter().any(|m| m.contains("outside the window")),
        "outside the window: {off:?}"
    );
    assert_eq!(
        bad(item("ghost", r(10.0, 50.0, 50.0, 18.0), None)).len(),
        1,
        "invisible above any scrollable (nothing but a clip can hide it)"
    );
    assert_eq!(
        bad(item(
            "half",
            r(10.0, 50.0, 50.0, 18.0),
            Some(r(10.0, 50.0, 50.0, 8.0))
        ))
        .len(),
        1,
        "clipped vertically outside a scrollable"
    );
}

// ── Typing across rebuilds (D-37) ─────────────────────────────────────────
//
// A `Simulator` is built from one view and cannot show what happens when the
// application's state changes the view under a focused field. `Live` does what
// the runtime does: build the view, deliver events, apply the produced
// messages to the app, rebuild **with the same widget cache**. Widget state
// (focus, cursor, selection, scroll offset) survives only if the rebuilt tree
// keeps each widget at the same place, which is exactly what D-37 broke.

use iced::keyboard::key::Named;
use iced::keyboard::{self, Key as KbKey, Modifiers};
use iced::{Event, Point, mouse};
use iced_test::Selector as _;
use iced_test::runtime::core::renderer::Headless as _;
use iced_test::runtime::core::widget::operation;
use iced_test::runtime::core::{Font, Pixels, clipboard};
use iced_test::runtime::{UserInterface, user_interface};
use iced_test::simulator::{press_key, release_key};

struct Live {
    app: App,
    renderer: iced::Renderer,
    cache: user_interface::Cache,
    size: Size,
    cursor: mouse::Cursor,
}

/// A text input as the live tree shows it.
#[derive(Clone, Debug)]
struct Input {
    value: String,
    bounds: Rectangle,
}

impl Live {
    fn new(app: App, size: Size) -> Self {
        let renderer = iced_test::futures::futures::executor::block_on(iced::Renderer::new(
            Font::with_name("Fira Sans"),
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("headless renderer");
        Live {
            app,
            renderer,
            cache: user_interface::Cache::default(),
            size,
            cursor: mouse::Cursor::Unavailable,
        }
    }

    /// One event, then the app's messages, as the runtime does per event.
    fn send(&mut self, event: Event) {
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            self.app.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let _ = ui.update(
            &[event],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        self.cache = ui.into_cache();
        for message in messages {
            self.app.update(message);
        }
    }

    /// Every text input and every vertical scroll offset currently in the tree.
    fn probe(&mut self) -> (Vec<Input>, Vec<f32>) {
        let mut inputs = Vec::new();
        let mut offsets = Vec::new();
        let mut ui = UserInterface::build(
            self.app.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        {
            let mut find = (|c: Candidate<'_>| -> Option<()> {
                match c {
                    Candidate::TextInput { state, bounds, .. } => inputs.push(Input {
                        value: state.text().to_owned(),
                        bounds,
                    }),
                    Candidate::Scrollable { translation, .. } => offsets.push(translation.y),
                    _ => {}
                }
                None
            })
            .find();
            ui.operate(&self.renderer, &mut operation::black_box(&mut find));
        }
        self.cache = ui.into_cache();
        (inputs, offsets)
    }

    fn input(&mut self, value: &str) -> Input {
        let (inputs, _) = self.probe();
        let mut found: Vec<_> = inputs.iter().filter(|i| i.value == value).collect();
        assert_eq!(
            found.len(),
            1,
            "exactly one input should hold {value:?}; inputs: {:?}",
            inputs.iter().map(|i| &i.value).collect::<Vec<_>>()
        );
        found.remove(0).clone()
    }

    fn click(&mut self, at: Point) {
        self.cursor = mouse::Cursor::Available(at);
        self.send(Event::Mouse(mouse::Event::CursorMoved { position: at }));
        self.send(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
        self.send(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }

    fn tap(&mut self, key: KbKey, text: Option<&str>) {
        self.send(press_key(key.clone(), text.map(Into::into)));
        self.send(release_key(key));
    }

    fn type_char(&mut self, c: char) {
        let s = c.to_string();
        self.tap(KbKey::Character(s.as_str().into()), Some(&s));
    }

    /// Shift+End: select from the caret to the end of the field.
    fn select_to_end(&mut self) {
        let shift = Modifiers::SHIFT;
        self.send(Event::Keyboard(keyboard::Event::ModifiersChanged(shift)));
        let mut press = press_key(KbKey::Named(Named::End), None);
        if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut press {
            *modifiers = shift;
        }
        self.send(press);
        self.send(release_key(KbKey::Named(Named::End)));
        self.send(Event::Keyboard(keyboard::Event::ModifiersChanged(
            Modifiers::empty(),
        )));
    }

    fn banner_up(&self) -> bool {
        crate::shell::view::active_banner(&self.app).is_some()
    }

    /// Click into the field holding `value` and put the caret at its start.
    fn focus_start_of(&mut self, value: &str) {
        let input = self.input(value);
        self.click(input.bounds.center());
        self.tap(KbKey::Named(Named::Home), None);
    }
}

/// Tall enough that every editor and settings field is above the fold.
const TYPING_WINDOW: Size = Size::new(1280.0, 2400.0);

fn editor_on_rule(rule: usize) -> Live {
    let mut a = setup(
        RoutesEmpty,
        Some(AudienceMode::Expert),
        Locale::En,
        ThemeChoice::Light,
    );
    let id = a.snapshot.as_ref().unwrap().rule_sets[0].rules[rule].id;
    a.update(Message::SelectRule(id));
    Live::new(a, TYPING_WINDOW)
}

fn settings_page() -> Live {
    let a = setup(
        Settings,
        Some(AudienceMode::Expert),
        Locale::En,
        ThemeChoice::Light,
    );
    Live::new(a, TYPING_WINDOW)
}

/// D-40: a rule that shows a validation strip, which the first edit clears.
fn editor_on_warned_rule() -> Live {
    let mut a = setup(
        RoutesEmpty,
        Some(AudienceMode::Expert),
        Locale::En,
        ThemeChoice::Light,
    );
    let set = &a.snapshot.as_ref().unwrap().rule_sets[1];
    let (set, id) = (set.id, set.rules[0].id);
    a.update(Message::SelectRuleSet(set));
    a.update(Message::SelectRule(id));
    assert!(warning_shown(&a), "the case needs a warning to clear");
    Live::new(a, TYPING_WINDOW)
}

fn warning_message(a: &App) -> Option<String> {
    let rule = a.selected_rule()?;
    rule.validation.issues.first().map(|i| i.message.clone())
}

fn warning_shown(a: &App) -> bool {
    warning_message(a).is_some()
}

/// (field class, where it is, its current value, the two characters typed).
type TypingCase = (&'static str, fn() -> Live, &'static str, [char; 2]);

/// One field per class that creates a `HistoryEntry` from a keystroke. Not
/// here, because no keystroke can create one: Settings' log file and trace
/// queue size (no `on_input`), the fallback editor's status, the trace filter,
/// Test Rule's inputs, the dashboard search and the wizard (none writes
/// history).
const TYPING_CASES: &[TypingCase] = &[
    (
        "rule URL path",
        || editor_on_rule(2),
        "/api/orders",
        ['x', 'y'],
    ),
    (
        "header name",
        || editor_on_rule(2),
        "content-type",
        ['x', 'y'],
    ),
    (
        "header value",
        || editor_on_rule(2),
        "application/json",
        ['x', 'y'],
    ),
    ("body path", || editor_on_rule(2), "action", ['x', 'y']),
    ("body value", || editor_on_rule(2), "create", ['x', 'y']),
    (
        "respond file path",
        || editor_on_rule(2),
        "responses/order-created.json",
        ['x', 'y'],
    ),
    (
        "respond status",
        || editor_on_rule(2),
        "201 Created",
        ['x', 'y'],
    ),
    ("respond delay", || editor_on_rule(2), "120", ['1', '2']),
    ("per-rule weight", || editor_on_rule(2), "3", ['1', '2']),
    (
        "respond inline text",
        || editor_on_rule(0),
        "{\"status\":\"ok\"}",
        ['x', 'y'],
    ),
    ("root setting: host", settings_page, "127.0.0.1", ['1', '2']),
    ("root setting: port", settings_page, "3000", ['1', '2']),
    (
        "URL path, rule showing a warning",
        editor_on_warned_rule,
        "/api/orders",
        ['x', 'y'],
    ),
];

/// D-37, D-40: both characters must land, in order, where the caret was,
/// although the first one raises the feedback banner and, on a rule with a
/// warning, removes the validation strip.
#[test]
fn typing_survives_the_banner_it_raises() {
    let mut failures = Vec::new();
    for &(class, build, original, [first, second]) in TYPING_CASES {
        let mut live = build();
        assert!(!live.banner_up(), "{class}: setup sanity — no banner yet");
        // The strip is checked as drawn text, before and after: the model
        // alone would not notice a view that never drew it.
        let warning = warning_message(&live.app);
        if let Some(message) = &warning
            && !live.shows(message)
        {
            failures.push(format!("{class}: the validation strip was never drawn"));
        }
        live.focus_start_of(original);
        live.type_char(first);
        let raised = live.banner_up();
        live.type_char(second);
        let want = format!("{first}{second}{original}");
        let (inputs, _) = live.probe();
        if !inputs.iter().any(|i| i.value == want) {
            let got: Vec<_> = inputs
                .iter()
                .filter(|i| i.value.contains(first) && i.value.contains(original))
                .map(|i| i.value.clone())
                .collect();
            failures.push(format!(
                "{class}: banner raised={raised}; wanted {want:?}, field holds {got:?}"
            ));
        }
        if let Some(message) = &warning
            && live.shows(message)
        {
            failures.push(format!("{class}: the validation strip never left"));
        }
        if !raised {
            failures.push(format!("{class}: the first keystroke raised no banner"));
        }
    }
    assert!(
        failures.is_empty(),
        "typed input lost:\n  {}",
        failures.join("\n  ")
    );
}

/// Acceptance 3: a selection survives the banner appearing, and the field
/// keeps focus when the banner goes away again.
#[test]
fn a_selection_and_focus_survive_the_banner_appearing_and_leaving() {
    let mut live = editor_on_rule(2);
    live.focus_start_of("content-type");
    live.select_to_end();
    live.app.notice = Some("saved".into());
    assert!(live.banner_up(), "setup sanity: the notice is the banner");
    live.type_char('z');
    assert!(
        live.probe().0.iter().any(|i| i.value == "z"),
        "typing over a selection made before the banner appeared must replace it"
    );

    let mut live = editor_on_rule(2);
    live.app.notice = Some("saved".into());
    live.focus_start_of("content-type");
    live.app.notice = None;
    live.type_char('q');
    assert!(
        live.probe().0.iter().any(|i| i.value == "qcontent-type"),
        "the field must keep focus and caret when the banner goes away"
    );
}

/// The Wayland observation: the editor also jumped back to the top.
#[test]
fn the_banner_does_not_reset_the_editor_scroll() {
    let mut a = setup(
        RoutesEmpty,
        Some(AudienceMode::Expert),
        Locale::En,
        ThemeChoice::Light,
    );
    let id = a.snapshot.as_ref().unwrap().rule_sets[0].rules[2].id;
    a.update(Message::SelectRule(id));
    let mut live = Live::new(a, Size::new(880.0, 700.0));
    let over_when_column = Point::new(450.0, 400.0);
    live.cursor = mouse::Cursor::Available(over_when_column);
    live.send(Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -250.0 },
    }));
    let (inputs, before) = live.probe();
    assert!(
        before.iter().any(|y| *y > 100.0),
        "setup sanity: scrolled: {before:?}"
    );
    // The header name is on screen after scrolling (bounds are unscrolled).
    let name = inputs.iter().find(|i| i.value == "content-type").unwrap();
    let scrolled = before.iter().copied().fold(0.0, f32::max);
    live.click(Point::new(
        name.bounds.center_x(),
        name.bounds.center_y() - scrolled,
    ));
    live.tap(KbKey::Named(Named::Home), None);
    live.type_char('x');
    assert!(
        live.banner_up(),
        "setup sanity: the keystroke raised the banner"
    );
    let (_, after) = live.probe();
    assert_eq!(
        before, after,
        "scroll offsets must not move when the banner appears"
    );
    live.type_char('y');
    assert!(live.probe().0.iter().any(|i| i.value == "xycontent-type"));
}

// ── The banner's ✕ (D-41) ─────────────────────────────────────────────────

impl Live {
    /// Every text drawn by the live tree, with its place.
    fn texts(&mut self) -> Vec<(String, Rectangle)> {
        let mut texts = Vec::new();
        let mut ui = UserInterface::build(
            self.app.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        {
            let mut find = (|c: Candidate<'_>| -> Option<()> {
                if let Candidate::Text {
                    content, bounds, ..
                } = c
                {
                    texts.push((content.to_owned(), bounds));
                }
                None
            })
            .find();
            ui.operate(&self.renderer, &mut operation::black_box(&mut find));
        }
        self.cache = ui.into_cache();
        texts
    }

    fn shows(&mut self, text: &str) -> bool {
        self.texts().iter().any(|(t, _)| t == text)
    }

    /// Press the banner's ✕: the topmost one on a workspace screen.
    fn press_banner_x(&mut self) {
        assert!(self.banner_up(), "no banner to dismiss");
        let at = self
            .texts()
            .into_iter()
            .filter(|(t, _)| t == "✕")
            .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
            .expect("the banner draws a ✕")
            .1;
        self.click(at.center());
    }
}

const SAVED: &str = "a notice";

fn edited_header() -> Live {
    let mut live = editor_on_rule(2);
    live.app.update(Message::HeaderSetName {
        index: 0,
        value: "x-env".into(),
    });
    live
}

#[test]
fn dismissing_the_undo_banner_hides_it_and_keeps_the_way_back() {
    let mut live = edited_header();
    let label = Locale::En.t(apimokka_i18n::Key::UndoHeaderChanged);
    assert!(live.shows(label), "setup sanity: the undo banner is up");

    live.press_banner_x();
    assert!(!live.shows(label), "the ✕ must remove the banner");
    assert!(!live.banner_up());
    assert_eq!(live.app.undo_stack().len(), 1, "dismiss never discards");

    live.app.update(Message::Undo); // what ⌘Z / Ctrl+Z sends
    assert!(live.app.undo_stack().is_empty(), "undo still works");
    assert!(live.probe().0.iter().any(|i| i.value == "content-type"));

    live.app.update(Message::Redo);
    assert!(
        live.shows(label),
        "a redo pushes an entry, so it shows again"
    );
}

#[test]
fn the_next_edit_raises_a_dismissed_undo_banner() {
    let mut live = editor_on_rule(2);
    live.focus_start_of("content-type");
    live.type_char('x');
    live.press_banner_x();
    assert!(!live.banner_up(), "setup sanity: dismissed");

    live.focus_start_of("xcontent-type");
    live.type_char('y');
    assert!(live.banner_up(), "the next edit raises the banner again");
    assert!(live.shows(Locale::En.t(apimokka_i18n::Key::UndoHeaderChanged)));
}

#[test]
fn each_banner_dismisses_only_itself() {
    let label = Locale::En.t(apimokka_i18n::Key::UndoHeaderChanged);

    // An error over an undo entry and a notice: its ✕ leaves both.
    let mut live = edited_header();
    live.app.notice = Some(SAVED.into());
    let problem = apimokka_model::FriendlyProblem::port_in_use(8080);
    let title = problem.title.clone();
    live.app.last_problem = Some(problem);
    assert!(live.shows(&title) && !live.shows(label));

    live.press_banner_x();
    assert!(!live.shows(&title), "error dismissed");
    assert!(live.shows(label), "the undo banner is still true");

    // The undo banner's ✕ leaves the notice, which now shows.
    live.press_banner_x();
    assert!(!live.shows(label), "undo banner dismissed");
    assert!(live.shows(SAVED), "the notice is still true");

    // The notice's ✕ ends it, and does not touch the history.
    live.press_banner_x();
    assert!(!live.shows(SAVED) && !live.banner_up());
    assert_eq!(live.app.undo_stack().len(), 1);

    // An error after a dismissal does not bring the dismissed banner back.
    live.app.last_problem = Some(apimokka_model::FriendlyProblem::port_in_use(8080));
    live.press_banner_x();
    assert!(!live.banner_up());
}

#[test]
fn the_keyboard_dismisses_the_undo_banner_too() {
    use crate::regions::{FeedbackBannerField, Region};
    let mut live = edited_header();
    let target = Region::FeedbackBanner(FeedbackBannerField::Dismiss);
    for _ in 0..40 {
        live.app.update(Message::TabPressed);
        if live.app.focused_region == Some(target) {
            break;
        }
    }
    assert_eq!(live.app.focused_region, Some(target));
    live.app.update(Message::EnterPressed);
    assert!(!live.banner_up(), "Enter on ✕ dismisses");
    assert_eq!(live.app.undo_stack().len(), 1);
    live.app.update(Message::TabPressed);
    assert_ne!(live.app.focused_region, Some(target));
}

// ── The per-rule weight and priority fields (D-43) ────────────────────────
//
// Both were bound straight to the parsed number, so any text that did not
// parse was dropped: a letter emptied the weight, and typing `-5` stored `5`.

/// The per-rule field closes the RESPOND column: the last input in the tree.
fn per_rule(live: &mut Live) -> Input {
    live.probe().0.pop().expect("the editor has inputs")
}

/// Click into the per-rule field and put the caret at its end.
fn focus_per_rule(live: &mut Live) {
    let at = per_rule(live).bounds.center();
    live.click(at);
    live.tap(KbKey::Named(Named::End), None);
}

fn backspace(live: &mut Live) {
    live.tap(KbKey::Named(Named::Backspace), None);
}

/// Delete the field's content from the keyboard, as a user does.
fn clear_per_rule(live: &mut Live) {
    focus_per_rule(live);
    for _ in 0..per_rule(live).value.chars().count() {
        backspace(live);
    }
}

fn type_text(live: &mut Live, text: &str) {
    for c in text.chars() {
        if c == ' ' {
            live.tap(KbKey::Named(Named::Space), Some(" "));
        } else {
            live.type_char(c);
        }
    }
}

fn stored(a: &App) -> (Option<u32>, Option<i32>) {
    let id = a.selection.rule.unwrap();
    let extras = &a.snapshot.as_ref().unwrap().prototype.rule_extras;
    extras
        .get(&id)
        .map_or((None, None), |p| (p.weight, p.priority))
}

fn problem(a: &App) -> Option<&str> {
    a.last_problem.as_ref().map(|p| p.title.as_str())
}

/// A weighted-random rule whose weight field holds "3".
fn weight_editor() -> Live {
    let mut live = editor_on_rule(2);
    assert_eq!(per_rule(&mut live).value, "3", "setup sanity");
    live
}

/// The same rule under the priority strategy, its field emptied.
fn emptied_priority_editor() -> Live {
    let mut live = editor_on_rule(2);
    live.app.update(Message::RuleSetSetStrategy(
        apimokka_model::Strategy::Priority,
    ));
    clear_per_rule(&mut live);
    live
}

#[test]
fn the_weight_keeps_what_is_typed_and_the_value_already_there() {
    let mut failures = Vec::new();
    for (class, c) in [
        ("letter", 'x'),
        ("space", ' '),
        ("point", '.'),
        ("minus", '-'),
    ] {
        let mut live = weight_editor();
        focus_per_rule(&mut live);
        type_text(&mut live, &c.to_string());
        let (text, weight) = (per_rule(&mut live).value, stored(&live.app).0);
        if text != format!("3{c}") || weight != Some(3) {
            failures.push(format!("{class}: field holds {text:?}, stored {weight:?}"));
        }
    }
    assert!(failures.is_empty(), "weight:\n  {}", failures.join("\n  "));
}

#[test]
fn a_negative_priority_can_be_typed() {
    let mut live = emptied_priority_editor();
    type_text(&mut live, "-5");
    assert_eq!(
        (per_rule(&mut live).value.as_str(), stored(&live.app).1),
        ("-5", Some(-5))
    );
    assert_eq!(problem(&live.app), None);
}

/// MK-043: empty is the default (weight 1, priority 0), stored as no value.
/// Unchanged behaviour: this one holds before and after the fix.
#[test]
fn an_empty_field_means_the_default_and_raises_nothing() {
    let mut live = weight_editor();
    clear_per_rule(&mut live);
    assert_eq!((stored(&live.app).0, problem(&live.app)), (None, None));

    let mut live = emptied_priority_editor();
    type_text(&mut live, "7");
    backspace(&mut live);
    assert_eq!((stored(&live.app).1, problem(&live.app)), (None, None));
}

#[test]
fn text_that_does_not_parse_is_reported_until_it_does() {
    for (mut live, title) in [
        (weight_editor(), "Rule weight rejected"),
        (
            {
                let mut live = emptied_priority_editor();
                type_text(&mut live, "4");
                live
            },
            "Rule priority rejected",
        ),
    ] {
        focus_per_rule(&mut live);
        type_text(&mut live, "x");
        assert_eq!(problem(&live.app), Some(title));
        assert!(live.shows(title), "{title}: not drawn");
        backspace(&mut live);
        assert_eq!(problem(&live.app), None, "{title}: not cleared");
        assert!(!live.shows(title), "{title}: still drawn");
    }
}

#[test]
fn unparsed_text_survives_leaving_the_rule_and_asks_before_leaving_the_workspace() {
    let mut live = weight_editor();
    let id = live.app.selection.rule.unwrap();
    let other = live.app.snapshot.as_ref().unwrap().rule_sets[0].rules[0].id;
    assert!(!live.app.snapshot.as_ref().unwrap().has_pending_drafts());
    focus_per_rule(&mut live);
    type_text(&mut live, "x");
    assert!(live.app.snapshot.as_ref().unwrap().has_pending_drafts());
    live.app.update(Message::SelectRule(other));
    live.app.update(Message::SelectRule(id));
    assert_eq!(per_rule(&mut live).value, "3x");
}

#[test]
fn undo_and_redo_show_the_value_they_restore() {
    let mut live = weight_editor();
    focus_per_rule(&mut live);
    type_text(&mut live, "4x"); // stores 34, then holds unparsed "34x"
    live.app.update(Message::Undo);
    assert_eq!(per_rule(&mut live).value, "3");
    assert_eq!((stored(&live.app).0, problem(&live.app)), (Some(3), None));
    live.app.update(Message::Redo);
    assert_eq!(per_rule(&mut live).value, "34");
}

/// One entry per change of the stored value: a keystroke that does not change
/// it adds nothing.
#[test]
fn the_history_gains_an_entry_only_when_the_value_changes() {
    let depth = |live: &Live| live.app.undo_stack().len();

    let mut live = emptied_priority_editor();
    let before = depth(&live);
    type_text(&mut live, "-"); // no value yet
    assert_eq!(depth(&live), before);
    type_text(&mut live, "5");
    assert_eq!(depth(&live), before + 1, "-5 is one entry");
    type_text(&mut live, "x ."); // never parses
    assert_eq!(depth(&live), before + 1);

    // Each digit is a new number, so a new value: the same as the delay and
    // port fields.
    let mut live = emptied_priority_editor();
    let before = depth(&live);
    type_text(&mut live, "17");
    assert_eq!(depth(&live), before + 2);
}

// ── Body values (D-46) ────────────────────────────────────────────────────
//
// Every keystroke that parsed rewrote the field from the stored value, so a
// `5` became `5.0` under the caret and `0.5` stored `0.0`.

use apimokka_model::BodyOp;
use serde_json::{Value, json};

const NUMBER_OPS: [BodyOp; 5] = [
    BodyOp::EqualNumber,
    BodyOp::GreaterThan,
    BodyOp::LessThan,
    BodyOp::GreaterOrEqual,
    BodyOp::LessOrEqual,
];

/// The first body condition's value field, found while it still holds its
/// seeded text; its place among the inputs does not change afterwards.
fn body_value_editor() -> (Live, usize) {
    let mut live = editor_on_rule(2);
    let (inputs, _) = live.probe();
    let index = inputs
        .iter()
        .position(|i| i.value == "create")
        .expect("setup sanity: the seeded body value");
    (live, index)
}

fn field(live: &mut Live, index: usize) -> String {
    live.probe().0[index].value.clone()
}

/// Empty the field at `index` from the keyboard, then type `text`.
fn retype(live: &mut Live, index: usize, text: &str) {
    let at = live.probe().0[index].bounds.center();
    live.click(at);
    live.tap(KbKey::Named(Named::End), None);
    for _ in 0..field(live, index).chars().count() {
        backspace(live);
    }
    type_text(live, text);
}

fn choose(live: &mut Live, op: BodyOp) {
    live.app.update(Message::BodySetOp { index: 0, op });
}

/// What the workspace stores for body condition `n` of the selected rule.
fn body_stored(a: &App, n: usize) -> Option<Value> {
    let id = a.selection.rule.unwrap();
    let rule = a.snapshot.as_ref().unwrap().latest().rule(id).unwrap();
    rule.conditions().body[n].condition.expected().cloned()
}

fn typed_under(op: BodyOp, text: &str) -> (String, Option<Value>, bool) {
    let (mut live, index) = body_value_editor();
    choose(&mut live, op);
    retype(&mut live, index, text);
    let shown = field(&mut live, index);
    let pending = live.app.snapshot.as_ref().unwrap().has_pending_drafts();
    (shown, body_stored(&live.app, 0), pending)
}

/// Each case: the operator, the text typed, and the value it must store. The
/// field must still hold the text, and nothing may be left pending.
fn assert_typed(cases: &[(BodyOp, &str, Value)]) {
    let mut failures = Vec::new();
    for (op, text, want) in cases {
        let (shown, stored, pending) = typed_under(*op, text);
        if shown != *text || stored.as_ref() != Some(want) || pending {
            failures.push(format!(
                "{op:?} {text:?}: field {shown:?}, stored {stored:?}, pending {pending}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {}:\n  {}",
        failures.len(),
        cases.len(),
        failures.join("\n  ")
    );
}

#[test]
fn a_decimal_can_be_typed_under_every_numeric_operator() {
    let values = [
        ("0.5", json!(0.5)),
        ("1.05", json!(1.05)),
        ("2.00", json!(2.0)),
        ("-2.5", json!(-2.5)),
        ("1.5e2", json!(150.0)),
    ];
    let cases: Vec<_> = NUMBER_OPS
        .iter()
        .flat_map(|op| values.iter().map(|(t, v)| (*op, *t, v.clone())))
        .collect();
    assert_typed(&cases);
}

/// The same rewrite ran for typed JSON: `1.501` stored `1.51`.
#[test]
fn typed_json_is_stored_as_typed() {
    assert_typed(&[
        (BodyOp::EqualTyped, "1.501", json!(1.501)),
        (BodyOp::EqualTyped, "2.00", json!(2.0)),
        (BodyOp::EqualTyped, "1e3", json!(1000.0)),
        (BodyOp::EqualTyped, "{\"a\": 1}", json!({"a": 1})),
        (BodyOp::ArrayContains, "1.501", json!(1.501)),
    ]);
}

/// Unchanged behaviour: these hold before and after the fix.
#[test]
fn the_other_operators_store_what_they_stored() {
    assert_typed(&[
        (BodyOp::Equal, " a b ", json!(" a b ")),
        (BodyOp::EqualString, "007", json!("007")),
        (BodyOp::Contains, "1.50", json!("1.50")),
        (BodyOp::StartsWith, "x", json!("x")),
        (BodyOp::EndsWith, "x", json!("x")),
        (BodyOp::Regex, "^a+$", json!("^a+$")),
        (BodyOp::EqualInteger, "-5", json!(-5)),
        (BodyOp::ArrayLengthEqual, "100", json!(100)),
        (BodyOp::ArrayLengthAtLeast, "17", json!(17)),
    ]);
    for op in [BodyOp::Exists, BodyOp::Absent] {
        let (mut live, index) = body_value_editor();
        retype(&mut live, index, "");
        choose(&mut live, op);
        assert_eq!(body_stored(&live.app, 0), None, "{op:?}");
        assert!(live.probe().0.iter().all(|i| i.value != "create"), "{op:?}");
    }
}

/// An empty or unfinished number is still the existing rejection.
#[test]
fn an_unfinished_number_is_reported_and_kept() {
    let (mut live, index) = body_value_editor();
    choose(&mut live, BodyOp::GreaterThan);
    retype(&mut live, index, "7");
    backspace(&mut live);
    assert_eq!(problem(&live.app), Some("Body condition rejected"));
    type_text(&mut live, "1.");
    assert_eq!(field(&mut live, index), "1.");
    assert_eq!(problem(&live.app), Some("Body condition rejected"));
    type_text(&mut live, "5");
    assert_eq!(problem(&live.app), None);
    assert_eq!(body_stored(&live.app, 0), Some(json!(1.5)));
}

/// Unchanged behaviour: a new operator re-renders the value.
#[test]
fn changing_the_operator_re_renders_the_value() {
    let (mut live, index) = body_value_editor();
    retype(&mut live, index, "2");
    choose(&mut live, BodyOp::EqualNumber);
    assert_eq!(field(&mut live, index), "2.0");
    assert_eq!(body_stored(&live.app, 0), Some(json!(2.0)));
}

/// Editing the path of a condition leaves its value text alone.
#[test]
fn editing_the_path_does_not_rewrite_the_value() {
    let (mut live, index) = body_value_editor();
    choose(&mut live, BodyOp::GreaterThan);
    retype(&mut live, index, "2.00");
    live.focus_start_of("action");
    live.type_char('x');
    assert_eq!(field(&mut live, index), "2.00");
    assert_eq!(body_stored(&live.app, 0), Some(json!(2.0)));
}

/// A condition that does not exist yet takes a decimal too.
#[test]
fn a_new_condition_takes_a_decimal() {
    let mut live = editor_on_rule(2);
    live.app.update(Message::BodyAdd);
    live.app.update(Message::BodySetOp {
        index: 2,
        op: BodyOp::GreaterThan,
    });
    live.app.update(Message::BodySetPath {
        index: 2,
        value: "price".into(),
    });
    let (inputs, _) = live.probe();
    let path = inputs.iter().position(|i| i.value == "price").unwrap();
    retype(&mut live, path + 1, "0.5");
    assert_eq!(field(&mut live, path + 1), "0.5");
    assert_eq!(body_stored(&live.app, 2), Some(json!(0.5)));
}

/// Unchanged behaviour: undo and redo show the value they restore.
#[test]
fn undo_and_redo_show_the_restored_body_value() {
    let (mut live, index) = body_value_editor();
    retype(&mut live, index, "ab");
    live.app.update(Message::Undo);
    assert_eq!(field(&mut live, index), "a");
    live.app.update(Message::Redo);
    assert_eq!(field(&mut live, index), "ab");

    let (mut live, index) = body_value_editor();
    choose(&mut live, BodyOp::GreaterThan);
    retype(&mut live, index, "5");
    type_text(&mut live, "5");
    live.app.update(Message::Undo);
    assert_eq!(field(&mut live, index), "5.0");
    assert_eq!(body_stored(&live.app, 0), Some(json!(5.0)));
}

/// Unchanged behaviour, and not this task's to change: header names are
/// case-insensitive and shown in lower case.
#[test]
fn a_header_name_is_still_shown_in_lower_case() {
    let mut live = editor_on_rule(2);
    let (inputs, _) = live.probe();
    let index = inputs
        .iter()
        .position(|i| i.value == "content-type")
        .unwrap();
    retype(&mut live, index, "X-Env");
    assert_eq!(field(&mut live, index), "x-env");
}
