//! The headless live tree: typing, clicking and what survives a rebuild. A
//! child of the layout matrix, whose `setup` and surface table it uses.
//!
//! Boundary decision: single-responsibility — every case here drives the same
//! `Live` harness: the typing matrix (D-37, D-40), the banner's ✕ (D-41) and
//! the cases that extend the matrix field by field (D-43, D-46). Splitting
//! them would separate the matrix from the cases that complete it.

use super::*;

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

    /// What a click at `at` would send, **without** handing it to the app: the
    /// only way to tell a disabled button from one whose message the app then
    /// refuses.
    fn messages_from_click(&mut self, at: Point) -> Vec<Message> {
        self.cursor = mouse::Cursor::Available(at);
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            self.app.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let _ = ui.update(
            &[
                Event::Mouse(mouse::Event::CursorMoved { position: at }),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        self.cache = ui.into_cache();
        messages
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
    let mut live = Live::new(a, crate::MIN_SIZE);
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

    // Each digit is a new number, a new stored value, but a run of typing in
    // one field is one entry (task 071), the same as the delay and port
    // fields: `17` is one step, not two.
    let mut live = emptied_priority_editor();
    let before = depth(&live);
    type_text(&mut live, "17");
    assert_eq!(depth(&live), before + 1);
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
    // One run, one entry (task 071): Undo restores the value as it was before
    // the run began, not the half-typed "a".
    assert_eq!(field(&mut live, index), "create");
    live.app.update(Message::Redo);
    assert_eq!(field(&mut live, index), "ab");

    let (mut live, index) = body_value_editor();
    choose(&mut live, BodyOp::GreaterThan);
    retype(&mut live, index, "5");
    // A save ends the run, so the second `5` is an entry of its own.
    live.app.update(Message::Save);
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

// ── A caret edit inside existing text (D-49) ──────────────────────────────
//
// After a keystroke that parsed, the delay and the port were rewritten from
// the number: `100` with its `1` deleted is `00`, shown as `0`, and the zero
// the user still needed was gone. Nothing on the typing path rewrites now.

fn respond_of(a: &App) -> apimokka_model::workspace_port::RespondDefinition {
    let id = a.selection.rule.unwrap();
    let rule = a.snapshot.as_ref().unwrap().latest().rule(id).unwrap();
    rule.respond().clone()
}

fn match_of(a: &App) -> apimokka_model::workspace_port::RuleMatch {
    let id = a.selection.rule.unwrap();
    let rule = a.snapshot.as_ref().unwrap().latest().rule(id).unwrap();
    rule.rule_match().clone()
}

fn stored_port(a: &App) -> String {
    let session = a.snapshot.as_ref().unwrap();
    session.root_settings.listener_port.to_string()
}

fn stored_delay(a: &App) -> String {
    respond_of(a)
        .delay_milliseconds()
        .map_or_else(String::new, |ms| ms.to_string())
}

fn delay_editor(ms: &str) -> Live {
    let mut live = editor_on_rule(2);
    live.app.update(Message::RespondSetDelay(ms.into()));
    live
}

fn port_page(port: &str) -> Live {
    let mut live = settings_page();
    live.app.update(Message::SettingsSetPort(port.into()));
    live
}

/// Click into the field holding `original`, delete its first character and
/// type `c` in its place. Returns what the field then holds.
fn replace_first(live: &mut Live, original: &str, c: char) -> String {
    let (inputs, _) = live.probe();
    let index = inputs
        .iter()
        .position(|i| i.value == original)
        .unwrap_or_else(|| panic!("no field holds {original:?}"));
    live.click(inputs[index].bounds.center());
    live.tap(KbKey::Named(Named::Home), None);
    live.tap(KbKey::Named(Named::Delete), None);
    live.type_char(c);
    field(live, index)
}

#[test]
fn replacing_a_digit_keeps_the_others() {
    type Case = (
        &'static str,
        Live,
        &'static str,
        char,
        &'static str,
        fn(&App) -> String,
    );
    let cases: [Case; 4] = [
        (
            "delay",
            delay_editor("100"),
            "100",
            '5',
            "500",
            stored_delay,
        ),
        (
            "delay",
            delay_editor("1000"),
            "1000",
            '5',
            "5000",
            stored_delay,
        ),
        (
            "delay",
            delay_editor("105"),
            "105",
            '5',
            "505",
            stored_delay,
        ),
        ("port", port_page("8080"), "8080", '4', "4080", stored_port),
    ];
    let mut failures = Vec::new();
    for (name, mut live, original, c, want, stored) in cases {
        let shown = replace_first(&mut live, original, c);
        let stored = stored(&live.app);
        if shown != want || stored != want {
            failures.push(format!(
                "{name} {original}: wanted {want}, field {shown:?}, stored {stored:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "\n  {}", failures.join("\n  "));
}

/// A number typed with a leading zero stays as typed, and is not pending:
/// it means the same number.
#[test]
fn a_leading_zero_stays_as_typed() {
    let mut live = editor_on_rule(2);
    let index = live
        .probe()
        .0
        .iter()
        .position(|i| i.value == "120")
        .unwrap();
    retype(&mut live, index, "007");
    assert_eq!(
        (field(&mut live, index), stored_delay(&live.app)),
        ("007".into(), "7".into())
    );
    assert!(!live.app.snapshot.as_ref().unwrap().has_pending_drafts());

    let mut live = settings_page();
    let index = live
        .probe()
        .0
        .iter()
        .position(|i| i.value == "3000")
        .unwrap();
    retype(&mut live, index, "08080");
    assert_eq!(
        (field(&mut live, index), stored_port(&live.app)),
        ("08080".into(), "8080".into())
    );
    assert!(!live.app.snapshot.as_ref().unwrap().has_pending_drafts());
}

/// The rest of the three syncs' fields. Their mappings return the text as
/// typed, so these hold before and after; they fail if a mapping stops doing
/// so *and* the typing path rewrites again.
#[test]
fn a_caret_edit_keeps_every_other_field_as_typed() {
    type Case = (&'static str, Live, &'static str, char, fn(&App) -> String);
    let cases: [Case; 5] = [
        ("status", editor_on_rule(2), "201 Created", '4', |a| {
            respond_of(a).status().unwrap_or_default().to_owned()
        }),
        (
            "inline text",
            editor_on_rule(0),
            "{\"status\":\"ok\"}",
            '[',
            |a| respond_of(a).text().unwrap_or_default().to_owned(),
        ),
        (
            "file path",
            editor_on_rule(2),
            "responses/order-created.json",
            'x',
            |a| {
                respond_of(a)
                    .file_path()
                    .map_or_else(String::new, |p| p.as_str().to_owned())
            },
        ),
        ("URL path", editor_on_rule(2), "/api/orders", 'x', |a| {
            match_of(a).url_path().unwrap_or_default().to_owned()
        }),
        ("listener IP", settings_page(), "127.0.0.1", '2', |a| {
            a.snapshot
                .as_ref()
                .unwrap()
                .root_settings
                .listener_ip
                .clone()
        }),
    ];
    let mut failures = Vec::new();
    for (name, mut live, original, c, stored) in cases {
        let want = format!("{c}{}", &original[1..]);
        let shown = replace_first(&mut live, original, c);
        let stored = stored(&live.app);
        if shown != want || stored != want {
            failures.push(format!(
                "{name}: wanted {want:?}, field {shown:?}, stored {stored:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "\n  {}", failures.join("\n  "));
}

/// The leave prompt settles after a committed edit, on every kind of draft,
/// and stays up while a draft does not map.
#[test]
fn nothing_is_pending_after_a_committed_edit() {
    let edits = [
        ("listener IP", Message::SettingsSetHost("10.0.0.1".into())),
        ("listener port", Message::SettingsSetPort("08080".into())),
        ("URL path", Message::RuleSetUrlPath("/x".into())),
        (
            "URL operator",
            Message::RuleSetUrlPathOp(apimokka_model::UrlPathOp::Contains),
        ),
        ("URL path emptied", Message::RuleSetUrlPath(String::new())),
        ("method", Message::RuleSetMethod("PUT".into())),
        ("respond status", Message::RespondSetStatus("404".into())),
        ("respond delay", Message::RespondSetDelay("007".into())),
        (
            "respond file path",
            Message::RespondSetFilePath("a/b.json".into()),
        ),
        (
            "respond mode",
            Message::RespondSetMode(apimokka_model::snapshot::RespondMode::InlineText),
        ),
        ("respond text", Message::RespondSetText("hello".into())),
        (
            "header",
            Message::HeaderSetValue {
                index: 0,
                value: "v".into(),
            },
        ),
        (
            "body",
            Message::BodySetValue {
                index: 0,
                value: "v".into(),
            },
        ),
        ("weight", Message::RuleWeightChanged("007".into())),
        ("priority", Message::RulePriorityChanged("-0".into())),
    ];
    let mut live = editor_on_rule(2);
    let mut failures = Vec::new();
    for (name, edit) in edits {
        live.app.update(edit);
        if let Some(title) = problem(&live.app) {
            failures.push(format!("{name}: rejected ({title})"));
        }
        if live.app.snapshot.as_ref().unwrap().has_pending_drafts() {
            failures.push(format!("{name}: still pending"));
        }
    }
    assert!(failures.is_empty(), "\n  {}", failures.join("\n  "));

    for unmapped in [
        Message::SettingsSetHost("10.0.".into()),
        Message::SettingsSetPort("70000".into()),
        Message::SettingsSetPort("80x".into()),
        Message::SettingsSetPort(String::new()),
    ] {
        let mut live = settings_page();
        let name = format!("{unmapped:?}");
        live.app.update(unmapped);
        assert!(
            live.app.snapshot.as_ref().unwrap().has_pending_drafts(),
            "{name}"
        );
    }
}

/// Undo and redo are not typing: they still render the value they restore.
#[test]
fn undo_and_redo_render_the_restored_number() {
    let mut live = settings_page();
    let index = live
        .probe()
        .0
        .iter()
        .position(|i| i.value == "3000")
        .unwrap();
    live.app.update(Message::SettingsSetPort("08080".into()));
    live.app.update(Message::Undo);
    assert_eq!(field(&mut live, index), "3000");
    live.app.update(Message::Redo);
    assert_eq!(field(&mut live, index), "8080");

    let mut live = editor_on_rule(2);
    let index = live
        .probe()
        .0
        .iter()
        .position(|i| i.value == "120")
        .unwrap();
    live.app.update(Message::RespondSetDelay("007".into()));
    live.app.update(Message::Undo);
    assert_eq!(field(&mut live, index), "120");
    live.app.update(Message::Redo);
    assert_eq!(field(&mut live, index), "7");
}

// ── Task 052: an operation is as wide as the mapping that commits it (D-51) ──

/// What the selected rule's draft shows for the respond group, as
/// (status, delay, text, file path), beside what the workspace stores.
fn respond_draft_and_stored(a: &App) -> ([String; 4], [String; 4]) {
    let id = a.selection.rule.unwrap();
    let session = a.snapshot.as_ref().unwrap();
    let stored = session.latest().rule(id).unwrap().respond().clone();
    let stored = [
        stored.status().unwrap_or_default().to_owned(),
        stored
            .delay_milliseconds()
            .map_or_else(String::new, |ms| ms.to_string()),
        stored.text().unwrap_or_default().to_owned(),
        stored
            .file_path()
            .map_or_else(String::new, |path| path.as_str().to_owned()),
    ];
    let shown = match session.rule_draft(id) {
        Some(draft) => [
            draft.payload.respond.status.clone(),
            draft.response_delay.clone(),
            draft.payload.respond.text.clone(),
            draft.payload.respond.file_path.clone(),
        ],
        None => stored.clone(),
    };
    (shown, stored)
}

/// The same for the match group: (URL path, operator, method).
fn match_draft_and_stored(a: &App) -> ([String; 3], [String; 3]) {
    let id = a.selection.rule.unwrap();
    let session = a.snapshot.as_ref().unwrap();
    let stored = session.latest().rule(id).unwrap().rule_match().clone();
    let stored = [
        stored.url_path().unwrap_or_default().to_owned(),
        format!("{:?}", stored.url_path_op()),
        stored.method().unwrap_or_default().to_owned(),
    ];
    let shown = match session.rule_draft(id) {
        Some(draft) => [
            draft.payload.url_path.clone(),
            format!("{:?}", draft.payload.url_path_op),
            draft.payload.method.clone(),
        ],
        None => stored.clone(),
    };
    (shown, stored)
}

fn nothing_pending(a: &App) -> bool {
    !a.snapshot.as_ref().unwrap().has_pending_drafts()
}

#[test]
fn a_respond_group_commit_clears_a_rejection_keyed_to_another_of_its_fields() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RespondSetDelay("12x".into()));
    assert!(problem(a).is_some(), "the delay does not parse");
    a.update(Message::RespondSetStatus("404".into()));
    assert!(problem(a).is_some(), "the delay still does not parse");
    a.update(Message::RespondSetDelay("12".into()));
    assert_eq!(
        problem(a),
        None,
        "the group committed, so nothing is rejected"
    );
    assert!(nothing_pending(a));
    let (shown, stored) = respond_draft_and_stored(a);
    assert_eq!(shown, stored);
    assert_eq!((stored[0].as_str(), stored[1].as_str()), ("404", "12"));
}

#[test]
fn undoing_a_respond_group_commit_restores_every_field_of_the_group() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    let (_, before) = respond_draft_and_stored(a);
    a.update(Message::RespondSetDelay("12x".into()));
    a.update(Message::RespondSetStatus("404".into()));
    a.update(Message::RespondSetDelay("12".into()));
    a.update(Message::Undo);
    let (shown, stored) = respond_draft_and_stored(a);
    assert_eq!(stored, before, "one undo restores the whole group");
    assert_eq!(shown, stored, "and every field of the group shows it");
    assert_eq!(problem(a), None);
    assert!(nothing_pending(a));
    a.update(Message::Redo);
    let (shown, stored) = respond_draft_and_stored(a);
    assert_eq!(shown, stored);
    assert_eq!((stored[0].as_str(), stored[1].as_str()), ("404", "12"));
}

#[test]
fn patch_is_a_method_the_rule_takes_and_head_is_not() {
    // apimock-routing 6.3.0 matches PATCH (task 068); HEAD it still refuses.
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RuleSetMethod("PATCH".into()));
    assert_eq!(problem(a), None, "PATCH is accepted");
    assert!(nothing_pending(a));
    let (shown, stored) = match_draft_and_stored(a);
    assert_eq!(shown, stored);
    assert_eq!(stored[2], "PATCH", "and it is stored");
    a.update(Message::RuleSetMethod("HEAD".into()));
    assert!(problem(a).is_some(), "HEAD is still refused");
}

#[test]
fn a_match_group_commit_clears_a_rejection_keyed_to_another_of_its_fields() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RuleSetMethod("HEAD".into()));
    assert!(problem(a).is_some(), "HEAD is not a method the rule takes");
    a.update(Message::RuleSetUrlPath("/y".into()));
    assert!(problem(a).is_some(), "the method still does not map");
    a.update(Message::RuleSetMethod("GET".into()));
    assert_eq!(
        problem(a),
        None,
        "the group committed, so nothing is rejected"
    );
    assert!(nothing_pending(a));
    let (shown, stored) = match_draft_and_stored(a);
    assert_eq!(shown, stored);
    assert_eq!((stored[0].as_str(), stored[2].as_str()), ("/y", "GET"));
}

#[test]
fn undoing_a_match_group_commit_restores_every_field_of_the_group() {
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    let (_, before) = match_draft_and_stored(a);
    a.update(Message::RuleSetMethod("HEAD".into()));
    a.update(Message::RuleSetUrlPath("/y".into()));
    a.update(Message::RuleSetMethod("GET".into()));
    a.update(Message::Undo);
    let (shown, stored) = match_draft_and_stored(a);
    assert_eq!(stored, before, "one undo restores the whole group");
    assert_eq!(shown, stored, "and every field of the group shows it");
    assert_eq!(problem(a), None);
    assert!(nothing_pending(a));
    a.update(Message::Redo);
    let (shown, stored) = match_draft_and_stored(a);
    assert_eq!(shown, stored);
    assert_eq!((stored[0].as_str(), stored[2].as_str()), ("/y", "GET"));
}

/// The clear is the group's and no wider: the same rule's other group, another
/// rule, and the Settings screen each keep a rejection that is theirs.
#[test]
fn a_group_commit_clears_its_own_rejection_and_no_other() {
    // Another group of the same rule.
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RespondSetDelay("12x".into()));
    let title = problem(a).map(str::to_owned);
    assert!(title.is_some());
    a.update(Message::RuleSetUrlPath("/z".into()));
    assert_eq!(
        problem(a).map(str::to_owned),
        title,
        "the match commit left the respond rejection"
    );
    a.update(Message::Undo);
    assert_eq!(
        problem(a).map(str::to_owned),
        title,
        "and so did undoing it"
    );

    // The same group of another rule.
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RespondSetDelay("12x".into()));
    let title = problem(a).map(str::to_owned);
    let other = a.snapshot.as_ref().unwrap().rule_sets[0].rules[1].id;
    a.update(Message::SelectRule(other));
    a.update(Message::RespondSetStatus("418".into()));
    assert_eq!(
        problem(a).map(str::to_owned),
        title,
        "another rule's commit left it"
    );
    a.update(Message::Undo);
    assert_eq!(problem(a).map(str::to_owned), title, "and so did its undo");

    // Another domain: a Settings rejection survives a respond commit.
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::SettingsSetPort("70000x".into()));
    let title = problem(a).map(str::to_owned);
    assert!(title.is_some());
    a.update(Message::RespondSetStatus("418".into()));
    a.update(Message::RuleSetUrlPath("/z".into()));
    assert_eq!(problem(a).map(str::to_owned), title);
    a.update(Message::Undo);
    a.update(Message::Undo);
    assert_eq!(problem(a).map(str::to_owned), title);
}

/// §5 of task 052: the operations that were already as wide as their mapping.
/// Each is probed both ways. A rejection keyed to unit A survives a commit in
/// unit B, and is cleared by the commit that makes A map: so the key is neither
/// wider nor narrower than what `map_*` reads.
#[test]
fn the_other_operations_are_as_wide_as_their_mappings() {
    let title = |a: &App| problem(a).map(str::to_owned);

    // Header: `map_header_condition` reads one condition (name, op, value).
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::HeaderAdd);
    a.update(Message::HeaderSetName {
        index: 1,
        value: "x-two".into(),
    });
    a.update(Message::HeaderSetValue {
        index: 1,
        value: "v".into(),
    });
    assert_eq!(title(a), None, "setup: both headers map");
    a.update(Message::HeaderSetName {
        index: 0,
        value: "bad name".into(),
    });
    let rejected = title(a);
    assert!(rejected.is_some(), "a space is not a header name");
    a.update(Message::HeaderSetValue {
        index: 1,
        value: "w".into(),
    });
    assert_eq!(title(a), rejected, "header 1 committed; header 0 stands");
    a.update(Message::HeaderSetValue {
        index: 0,
        value: "other".into(),
    });
    assert_eq!(title(a), rejected, "its own value does not fix its name");
    a.update(Message::HeaderSetName {
        index: 0,
        value: "x-one".into(),
    });
    assert_eq!(title(a), None, "its own commit clears it");

    // Body: `map_body_condition` reads one condition (path, op, value).
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::BodySetPath {
        index: 0,
        value: "".into(),
    });
    let rejected = title(a);
    assert!(rejected.is_some(), "an empty path is not a path");
    a.update(Message::BodySetValue {
        index: 1,
        value: "7".into(),
    });
    assert_eq!(title(a), rejected, "body 1 committed; body 0 stands");
    a.update(Message::BodySetPath {
        index: 0,
        value: "action".into(),
    });
    assert_eq!(title(a), None);

    // Root: `map_root_setting` reads one key.
    let mut live = settings_page();
    let a = &mut live.app;
    a.update(Message::SettingsSetPort("70000".into()));
    let rejected = title(a);
    assert!(rejected.is_some());
    a.update(Message::SettingsSetHost("127.0.0.2".into()));
    assert_eq!(title(a), rejected, "the host committed; the port stands");
    a.update(Message::SettingsSetPort("8081".into()));
    assert_eq!(title(a), None);

    // Per rule: weight and priority are parsed alone.
    let mut live = editor_on_rule(2);
    let a = &mut live.app;
    a.update(Message::RuleSetWeight("x".into()));
    let rejected = title(a);
    assert!(rejected.is_some());
    a.update(Message::RuleSetPriority("4".into()));
    assert_eq!(
        title(a),
        rejected,
        "the priority committed; the weight stands"
    );
    a.update(Message::RuleSetWeight("5".into()));
    assert_eq!(title(a), None);
}

// ── The redo banner (task 073, D-45) ──────────────────────────────────────
//
// A pointer-only user who clicked Undo until the stack was empty had no way
// back: redo had no button anywhere. The banner is MK-045's own design.

/// One header edit made and taken back: nothing to undo, one thing to redo.
fn edited_then_undone() -> Live {
    let mut live = edited_header();
    live.app.update(Message::Undo);
    assert!(live.app.undo_stack().is_empty() && live.app.redo_stack().len() == 1);
    live
}

fn redo_words(locale: Locale) -> (&'static str, &'static str, String) {
    use crate::accelerator::{Accelerator, display};
    (
        locale.t(apimokka_i18n::Key::UndoRedoAvailable),
        locale.t(apimokka_i18n::Key::RedoLabel),
        format!(" {}", display(Accelerator::Redo)),
    )
}

#[test]
fn the_redo_banner_shows_when_a_redo_exists_and_nothing_can_be_undone() {
    let mut live = edited_then_undone();
    assert!(matches!(
        crate::shell::view::active_banner(&live.app),
        Some(crate::shell::view::ActiveBanner::Redo)
    ));
    let (sentence, button, shortcut) = redo_words(Locale::En);
    assert!(live.shows(sentence) && live.shows(button) && live.shows(&shortcut));
    assert!(live.shows("✕"));
}

#[test]
fn the_redo_banner_is_absent_from_every_state_that_has_no_redo() {
    // A fresh workspace, and one with an edit made and standing.
    let mut live = editor_on_rule(2);
    assert!(!live.banner_up());
    let (sentence, _, _) = redo_words(Locale::En);
    assert!(!live.shows(sentence));
    live.app.update(Message::HeaderSetName {
        index: 0,
        value: "x-env".into(),
    });
    assert!(!live.shows(sentence), "an undo banner, not a redo one");
}

#[test]
fn an_undo_banner_wins_the_strip_so_the_two_never_show_together() {
    let mut live = editor_on_rule(2);
    for value in ["x-one", "x-two"] {
        live.app.update(Message::HeaderSetName {
            index: 0,
            value: value.into(),
        });
        // Different values in one field coalesce; end each with another field.
        live.app.update(Message::HeaderSetValue {
            index: 0,
            value: value.into(),
        });
    }
    live.app.update(Message::Undo);
    assert!(!live.app.undo_stack().is_empty() && !live.app.redo_stack().is_empty());
    let (sentence, button, _) = redo_words(Locale::En);
    assert!(matches!(
        crate::shell::view::active_banner(&live.app),
        Some(crate::shell::view::ActiveBanner::Undo)
    ));
    assert!(!live.shows(sentence) && !live.shows(button));

    // A dismissed undo banner does not hand the strip to the redo banner
    // either: something can still be undone.
    live.press_banner_x();
    assert!(live.app.undo_banner_dismissed);
    assert!(!matches!(
        crate::shell::view::active_banner(&live.app),
        Some(crate::shell::view::ActiveBanner::Redo)
    ));
    assert!(!live.shows(sentence));
}

#[test]
fn the_redo_button_redoes() {
    let mut live = edited_then_undone();
    let (_, button, _) = redo_words(Locale::En);
    let at = live
        .texts()
        .into_iter()
        .find(|(t, _)| t == button)
        .expect("the banner draws a Redo button")
        .1;
    live.click(at.center());
    assert_eq!(live.app.undo_stack().len(), 1, "the edit is back");
    assert!(live.app.redo_stack().is_empty());
    assert!(matches!(
        crate::shell::view::active_banner(&live.app),
        Some(crate::shell::view::ActiveBanner::Undo)
    ));
}

#[test]
fn the_redo_banner_dismisses_itself_and_keeps_the_way_back() {
    let mut live = edited_then_undone();
    live.press_banner_x();
    assert!(!live.banner_up(), "dismissed");
    assert_eq!(
        live.app.redo_stack().len(),
        1,
        "the redo stack is untouched"
    );
    live.app.update(Message::Redo);
    assert_eq!(live.app.undo_stack().len(), 1, "Ctrl+Shift+Z still works");

    // The next undo puts something new to redo, so the banner is back.
    live.app.update(Message::Undo);
    assert!(matches!(
        crate::shell::view::active_banner(&live.app),
        Some(crate::shell::view::ActiveBanner::Redo)
    ));
}

#[test]
fn the_redo_banner_has_its_keyboard_stops_and_reads_in_both_locales() {
    use crate::regions::{FeedbackBannerField, Region, feedback_banner_fields};
    for locale in [Locale::En, Locale::Ja] {
        let mut live = edited_then_undone();
        live.app.update(Message::ChangeLocale(locale));
        let (sentence, button, shortcut) = redo_words(locale);
        assert!(
            live.shows(sentence) && live.shows(button) && live.shows(&shortcut),
            "{locale:?}: the banner's words"
        );
        assert_eq!(
            feedback_banner_fields(&live.app),
            vec![FeedbackBannerField::Redo, FeedbackBannerField::Dismiss],
            "{locale:?}"
        );
        let target = Region::FeedbackBanner(FeedbackBannerField::Redo);
        for _ in 0..40 {
            live.app.update(Message::TabPressed);
            if live.app.focused_region == Some(target) {
                break;
            }
        }
        assert_eq!(
            live.app.focused_region,
            Some(target),
            "{locale:?}: Tab reaches it"
        );
        live.app.update(Message::EnterPressed);
        assert_eq!(live.app.undo_stack().len(), 1, "{locale:?}: Enter redoes");
    }
}

// ── The recovery button, in the user's language (task 074, D-54) ──────────

#[test]
fn the_recovery_button_names_its_action_in_both_locales_and_retry_does_not_open_settings() {
    use apimokka_i18n::Key;
    for locale in [Locale::En, Locale::Ja] {
        for (problem, key) in [
            (
                apimokka_model::FriendlyProblem::port_in_use(8080),
                Key::ErrorActionOpenSettings,
            ),
            (
                apimokka_model::FriendlyProblem::save_failed(),
                Key::ErrorActionRetry,
            ),
        ] {
            let mut live = editor_on_rule(2);
            live.app.update(Message::ChangeLocale(locale));
            live.app.last_problem = Some(problem);
            let label = locale.t(key);
            let at = live
                .texts()
                .into_iter()
                .find(|(t, _)| t == label)
                .unwrap_or_else(|| panic!("{locale:?}: the banner draws {label:?}"))
                .1;
            let tab = live.app.tab;
            live.click(at.center());
            assert!(live.app.last_problem.is_none(), "{locale:?} {label}");
            assert_eq!(
                live.app.tab == crate::selection::WorkspaceTab::Settings,
                key == Key::ErrorActionOpenSettings,
                "{locale:?} {label}: only Open Settings goes to Settings (was {tab:?})"
            );
        }
    }
}

// ── The trace switch tells the truth (task 076, D-62) ─────────────────────
//
// Off stops new events; it does not erase what was observed. Three cases:
// on (as ever), off with events (they stay, under a strip), off with none
// (an empty state that names the cause, never "trigger your app or curl").

fn trace_screen(locale: Locale, recording: bool) -> Live {
    let mut a = setup(
        Surface::Trace,
        Some(AudienceMode::Expert),
        locale,
        ThemeChoice::Light,
    );
    if !recording {
        a.update(Message::SettingsSetTraceEnabled(false));
    }
    assert_eq!(a.trace_recording_off(), !recording, "setup sanity");
    Live::new(a, TYPING_WINDOW)
}

fn every_event_is_listed(live: &mut Live) -> bool {
    let paths: Vec<String> = live
        .app
        .trace
        .iter()
        .map(|event| event.request.url_path.clone())
        .collect();
    assert!(!paths.is_empty(), "the fixture is populated");
    paths.iter().all(|path| live.shows(path))
}

#[test]
fn recording_off_with_events_keeps_them_listed_under_a_strip() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, false);
        assert!(
            live.shows(locale.t(Key::TraceRecordingOffNote)),
            "{locale:?}: the strip"
        );
        assert!(
            every_event_is_listed(&mut live),
            "{locale:?}: every event still listed"
        );
        assert!(
            !live.shows(locale.t(Key::TraceRecordingOffEmpty))
                && !live.shows(locale.t(Key::TraceEmptyMessage)),
            "{locale:?}: not an empty state"
        );
    }
}

#[test]
fn recording_on_shows_neither_strip_nor_the_off_wording() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        assert!(
            !live.shows(locale.t(Key::TraceRecordingOffNote)),
            "{locale:?}"
        );
        assert!(every_event_is_listed(&mut live), "{locale:?}");

        // On and empty: today's message, unchanged.
        let mut live = trace_screen(locale, true);
        live.app.update(Message::TraceClear);
        assert!(live.app.trace.is_empty(), "setup sanity");
        assert!(live.shows(locale.t(Key::TraceEmptyMessage)), "{locale:?}");
        assert!(
            !live.shows(locale.t(Key::TraceRecordingOffEmpty)),
            "{locale:?}"
        );
    }
}

#[test]
fn recording_off_with_no_events_names_the_cause_and_gives_no_advice_to_make_requests() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, false);
        live.app.update(Message::TraceClear);
        assert!(live.app.trace.is_empty(), "setup sanity");
        assert!(
            live.shows(locale.t(Key::TraceRecordingOffEmpty)),
            "{locale:?}"
        );
        assert!(
            !live.shows(locale.t(Key::TraceEmptyMessage)),
            "{locale:?}: advice to make a request that will not be recorded"
        );
        assert!(
            !live.shows(locale.t(Key::TraceRecordingOffNote)),
            "{locale:?}: no second strip"
        );
    }
}

#[test]
fn the_switch_hides_nothing_and_changes_no_event() {
    let mut live = trace_screen(Locale::En, true);
    let order = |a: &App| {
        a.trace
            .iter()
            .map(|e| (e.event_id, e.request.url_path.clone()))
            .collect::<Vec<_>>()
    };
    let before = order(&live.app);
    let ticks = |a: &App| -> Vec<bool> {
        a.snapshot
            .as_ref()
            .unwrap()
            .rule_sets
            .iter()
            .flat_map(|set| set.rules.iter().map(|rule| rule.matched_by_latest_trace))
            .collect()
    };
    let ticked = ticks(&live.app);
    live.app.update(Message::SettingsSetTraceEnabled(false));
    assert_eq!(
        order(&live.app),
        before,
        "no event cleared, filtered or reordered"
    );
    assert_eq!(
        ticks(&live.app),
        ticked,
        "the matched tick does not depend on the flag"
    );
    live.app
        .update(Message::SwitchTab(crate::selection::WorkspaceTab::Trace));
    assert_eq!(
        live.app.tab,
        crate::selection::WorkspaceTab::Trace,
        "the tab is still there"
    );
    assert!(live.shows(Locale::En.t(Key::TraceTitle)));
}

/// The index of a rule that has recent matches, and of one that has none.
fn rules_with_and_without_matches(a: &App) -> (NodeId, NodeId) {
    let rules: Vec<_> = a
        .snapshot
        .as_ref()
        .unwrap()
        .rule_sets
        .iter()
        .flat_map(|set| set.rules.iter())
        .collect();
    let has = rules
        .iter()
        .find(|rule| {
            !crate::screens::routes::trace_activity::recent_matching_events(a, rule).is_empty()
        })
        .expect("the fixture has a rule with recent matches")
        .id;
    let none = rules
        .iter()
        .find(|rule| {
            crate::screens::routes::trace_activity::recent_matching_events(a, rule).is_empty()
        })
        .expect("and one without")
        .id;
    (has, none)
}

fn editor_footer(locale: Locale, recording: bool, with_matches: bool) -> Live {
    let mut a = setup(
        Surface::RoutesEmpty,
        Some(AudienceMode::Expert),
        locale,
        ThemeChoice::Light,
    );
    let (has, none) = rules_with_and_without_matches(&a);
    a.update(Message::SelectRule(if with_matches { has } else { none }));
    if !recording {
        a.update(Message::SettingsSetTraceEnabled(false));
    }
    Live::new(a, TYPING_WINDOW)
}

#[test]
fn the_editor_footer_has_the_trace_screens_two_cases() {
    use apimokka_i18n::Key;
    for locale in [Locale::En, Locale::Ja] {
        // No matches: on says what it always said; off names the switch.
        let mut live = editor_footer(locale, true, false);
        assert!(
            live.shows(locale.t(Key::RoutesNoRecentMatches)),
            "{locale:?}"
        );
        assert!(
            !live.shows(locale.t(Key::RoutesTraceRecordingOffNoMatches)),
            "{locale:?}"
        );
        let mut live = editor_footer(locale, false, false);
        assert!(
            live.shows(locale.t(Key::RoutesTraceRecordingOffNoMatches)),
            "{locale:?}"
        );
        assert!(
            !live.shows(locale.t(Key::RoutesNoRecentMatches)),
            "{locale:?}"
        );

        // Matches: they stay listed; off adds the note, on adds nothing.
        let mut live = editor_footer(locale, true, true);
        assert!(
            !live.shows(locale.t(Key::TraceRecordingOffNote)),
            "{locale:?}"
        );
        let listed = |live: &mut Live| {
            let rule = live.app.selected_rule().unwrap().clone();
            let paths: Vec<String> =
                crate::screens::routes::trace_activity::recent_matching_events(&live.app, &rule)
                    .iter()
                    .map(|event| event.request.url_path.clone())
                    .collect();
            paths.iter().all(|path| live.shows(path))
        };
        assert!(
            listed(&mut live),
            "{locale:?}: matches listed with recording on"
        );
        let mut live = editor_footer(locale, false, true);
        assert!(
            live.shows(locale.t(Key::TraceRecordingOffNote)),
            "{locale:?}"
        );
        assert!(
            listed(&mut live),
            "{locale:?}: matches still listed with recording off"
        );
    }
}

#[test]
fn the_off_wording_describes_the_switch_and_promises_no_event() {
    // Task 076 item 6: the application receives no event whether the flag is
    // on or off, so no copy may say that turning it on brings any.
    for locale in [Locale::En, Locale::Ja] {
        for key in [
            Key::TraceRecordingOffNote,
            Key::TraceRecordingOffEmpty,
            Key::RoutesTraceRecordingOffNoMatches,
        ] {
            let words = locale.t(key);
            let lower = words.to_lowercase();
            for promise in [
                "will appear",
                "will show",
                "start to",
                "begin to",
                "will be recorded",
                "表示されます",
                "記録されます",
                "始まります",
            ] {
                assert!(
                    !lower.contains(promise),
                    "{locale:?} {key:?} promises an outcome: {words}"
                );
            }
            assert!(
                words.contains("Settings") || words.contains("設定"),
                "{locale:?} {key:?} says where the switch is"
            );
        }
    }
}

// ── Pause what is not running (task 077, D-69) ────────────────────────────
//
// The application receives no live events, so a Pause that "worked" would be
// a claim about a stream that does not exist. With recording off it cannot be
// pressed, and says why; with recording on it flips and says what it did.

fn pause_word(locale: Locale) -> &'static str {
    locale.t(Key::TracePause)
}

fn press_caption(live: &mut Live, caption: &str) {
    let at = live
        .texts()
        .into_iter()
        .find(|(t, _)| t == caption)
        .unwrap_or_else(|| panic!("no {caption:?} on the screen"))
        .1
        .center();
    live.click(at);
}

#[test]
fn pause_cannot_be_pressed_with_recording_off_and_says_why() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, false);
        assert!(
            live.shows(pause_word(locale)),
            "{locale:?}: disabled, not hidden"
        );
        assert!(
            live.shows(locale.t(Key::TracePauseUnavailable)),
            "{locale:?}: the strip says why"
        );
        press_caption(&mut live, pause_word(locale));
        assert!(!live.app.trace_paused, "{locale:?}: the press did nothing");
        assert!(
            live.shows(pause_word(locale)) && !live.shows(locale.t(Key::TraceResume)),
            "{locale:?}: still Pause, never Resume"
        );
        assert!(
            !live.shows(locale.t(Key::TracePausedNote)),
            "{locale:?}: nothing claims a pause"
        );
        // The message itself is refused, for any path that still sends it.
        live.app.update(Message::TracePauseToggle);
        assert!(!live.app.trace_paused, "{locale:?}: the message is a no-op");
    }
}

#[test]
fn the_pause_button_itself_is_disabled_with_recording_off_and_live_with_it_on() {
    // Not only that the app refuses the message: the button sends none.
    for locale in [Locale::En, Locale::Ja] {
        for recording in [true, false] {
            let mut live = trace_screen(locale, recording);
            let at = live
                .texts()
                .into_iter()
                .find(|(t, _)| t == pause_word(locale))
                .expect("Pause is drawn either way")
                .1
                .center();
            let sent = live.messages_from_click(at);
            assert_eq!(
                sent.iter().any(|m| matches!(m, Message::TracePauseToggle)),
                recording,
                "{locale:?}, recording {recording}: {sent:?}"
            );
        }
    }
}

#[test]
fn pause_can_be_pressed_with_recording_on_and_says_what_it_did() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        assert!(
            !live.shows(locale.t(Key::TracePauseUnavailable))
                && !live.shows(locale.t(Key::TracePausedNote)),
            "{locale:?}: no strip before the press"
        );
        press_caption(&mut live, pause_word(locale));
        assert!(live.app.trace_paused, "{locale:?}: the press registered");
        assert!(
            live.shows(locale.t(Key::TraceResume)),
            "{locale:?}: the caption flips"
        );
        assert!(
            live.shows(locale.t(Key::TracePausedNote)),
            "{locale:?}: and the screen says nothing is arriving"
        );
        press_caption(&mut live, locale.t(Key::TraceResume));
        assert!(!live.app.trace_paused, "{locale:?}: Resume undoes it");
        assert!(
            live.shows(pause_word(locale)) && !live.shows(locale.t(Key::TracePausedNote)),
            "{locale:?}: back to Pause, the note gone"
        );
    }
}

#[test]
fn a_pause_left_over_from_before_recording_went_off_is_not_shown() {
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        live.app.update(Message::TracePauseToggle);
        assert!(live.app.trace_paused, "setup sanity");
        live.app.update(Message::SettingsSetTraceEnabled(false));
        assert!(
            live.shows(pause_word(locale)) && !live.shows(locale.t(Key::TraceResume)),
            "{locale:?}: a disabled Resume would claim a pause nobody can end"
        );
        assert!(!live.shows(locale.t(Key::TracePausedNote)), "{locale:?}");
    }
}

#[test]
fn pause_is_a_stop_in_the_keyboard_order_only_while_it_can_be_pressed() {
    use crate::regions::Region;
    for recording in [true, false] {
        let live = trace_screen(Locale::En, recording);
        assert_eq!(
            Region::order_for(&live.app).contains(&Region::TracePause),
            recording,
            "recording {recording}"
        );
    }
}

#[test]
fn pausing_changes_no_list_because_nothing_reads_the_flag() {
    // The doc comment on `trace_paused` says no list, filter or detail panel
    // consults it. This is that sentence as a test: if a later change makes
    // the flag hide or hold anything, the comment is false and this fails.
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        let ids = |live: &Live| -> Vec<u64> {
            crate::regions::filtered_trace_events(&live.app)
                .iter()
                .map(|e| e.event_id)
                .collect()
        };
        let before = ids(&live);
        assert!(!before.is_empty(), "the fixture is populated");
        assert!(every_event_is_listed(&mut live), "{locale:?}: before");
        live.app.update(Message::TracePauseToggle);
        assert!(live.app.trace_paused, "setup sanity");
        assert_eq!(before, ids(&live), "{locale:?}: the filtered list");
        assert!(every_event_is_listed(&mut live), "{locale:?}: drawn rows");
        assert_eq!(
            live.app.trace.len(),
            before.len(),
            "{locale:?}: nothing dropped from the stream"
        );
    }
}

#[test]
fn both_trace_strips_are_drawn_with_the_strip_style() {
    // Task 077 (D-70). A container's corner radius is not observable through
    // the simulator's selectors, so the view's side of the rule is a source
    // guard (compile-time `include_str!`, no file read at run time): the Trace
    // screen's strips use `theme::strip_style` -- the cards' radius, tested in
    // `theme/tests.rs` -- and never the chip's pill.
    let source = include_str!("../screens/trace.rs");
    // Task 120: both strips go through one `strip()` (so they cannot be given
    // different insets), and that one is where the style is named.
    assert_eq!(
        source.matches("theme::strip_style").count(),
        1,
        "the shared strip builder names the style once"
    );
    assert_eq!(
        source.matches("stream.push(strip(").count(),
        2,
        "the recording-off strip and the paused strip both use it"
    );
    assert!(
        !source.contains("chip_style"),
        "a full-width strip with a pill's corners is what D-70 recorded"
    );
}

#[path = "headless_derived.rs"]
mod derived;

#[path = "headless_unapplied.rs"]
mod unapplied;

#[path = "headless_trace_layout.rs"]
mod trace_layout;
