//! The derived typing matrix: every `text_input` on the top layer of every
//! surface, found in the tree, typed into in each keystroke shape that has
//! caught a defect here. A field added to a surface is covered unasked.
//!
//! **It guards the screen, not the store: a text field holds what was typed.**
//! A field can pass every case here and still commit something else. D-43,
//! D-46 and D-49 each broke both, which is why this sees them; which model
//! value a field means is known only to the hand-written cases in
//! `headless_typing.rs`, and those stay. A green run here does **not** say
//! that what is typed is what is stored.
//!
//! The screen half divides again, three ways:
//! - this matrix guards the *mechanism*: a rewrite of what was typed, whatever
//!   its cause;
//! - its caret edit guards *caret stability*. It does **not** cover D-49 on
//!   these fixtures: deleting the first digit of `120` or `3000` leaves
//!   nothing for a re-render to shorten. The leading zero is what sees D-49;
//! - the hand-written cases guard D-49's exact shape (`100`, `1000`, `105`,
//!   `8080`) and the store.
//!
//! The fixtures are not changed to make a shape go red: they are what a
//! session participant and every capture frame show.
//!
//! | Shape | Strokes | First seen in |
//! |---|---|---|
//! | two characters | Home, `1`, `2` | D-37, D-40 |
//! | one of each class | End, `X`, `y`, space, `.`, `-` | D-43 |
//! | a decimal | select all, `0`, `.`, `5` | D-46 |
//! | a caret edit | End, Home, Delete, `4` | D-49 |
//! | a leading zero | Home, `0` | D-49 |
//!
//! Both letter cases are typed: an empty field would otherwise hide a change
//! of case.
//!
//! The field is checked after every stroke. The last two need two characters
//! already there; fields with fewer are skipped and printed (`--nocapture`).
//! Not covered: the multi-line fallback editor (not a `text_input`), paste,
//! and surfaces reachable only through state no builder below sets up.
//!
//! Boundary decision: single-responsibility — one experiment: find the
//! inputs, type the shapes, compare. The finding code has no other user.

use super::*;
use apimokka_model::Strategy;
use iced_test::runtime::core::widget::Id;
use std::sync::OnceLock;

// ── The two lists. A name and a reason each; no patterns. ─────────────────

/// Fields that show ASCII lower case, and nothing else, for what was typed.
const LOWER_CASED: &[(&str, &str)] = &[(
    "editor-header-name-0",
    "header names are case-insensitive; not a defect (task 047)",
)];

/// Every input id the surfaces below show, exactly. A new `text_input` has to
/// be added here, and one that has gone fails. It cannot see a new *surface*,
/// or a row no fixture shows: those are the list in `surfaces()`.
const RECORDED_IDS: &[&str] = &[
    "editor-body-path-0",
    "editor-body-path-1",
    "editor-body-value-0",
    "editor-body-value-1",
    "editor-header-name-0",
    "editor-header-value-0",
    "editor-per-rule-field",
    "editor-respond-body",
    "editor-respond-delay",
    "editor-respond-status",
    "editor-url-path",
    "mk023-dashboard-search",
    "mk023-fallback-status",
    "mk023-path-assistant-json",
    "mk023-settings-host",
    "mk023-settings-log-file",
    "mk023-settings-port",
    "mk023-settings-queue-size",
    "mk023-test-rule-body",
    "mk023-test-rule-headers",
    "mk023-test-rule-path",
    "mk023-trace-filter",
    "mk023-wizard-folder",
    "mk023-wizard-host",
    "mk023-wizard-name",
    "mk023-wizard-port",
    "mk023-wizard-queue-size",
    "mk033-palette-search",
];

/// Fields that take no typing at all.
const UNTYPABLE: &[(&str, &str)] = &[
    ("mk023-settings-log-file", "no `on_input` (D-42)"),
    ("mk023-settings-queue-size", "no `on_input` (D-42)"),
];

// ── Surfaces ──────────────────────────────────────────────────────────────

type Build = Box<dyn Fn() -> App + Send + Sync>;

fn expert_workspace() -> App {
    setup(
        RoutesEmpty,
        Some(AudienceMode::Expert),
        Locale::En,
        ThemeChoice::Light,
    )
}

fn on_rule(set: usize, rule: usize) -> App {
    let mut a = expert_workspace();
    let sets = &a.snapshot.as_ref().unwrap().rule_sets;
    let (set, rule) = (sets[set].id, sets[set].rules[rule].id);
    a.update(Message::SelectRuleSet(set));
    a.update(Message::SelectRule(rule));
    a
}

/// The layout matrix's table, and what it leaves out that holds inputs: every
/// rule, every fallback file, each strategy with its own field, and the path
/// assistant.
fn surfaces() -> Vec<(String, Build)> {
    let mut all: Vec<(String, Build)> = Vec::new();
    for &(surface, modes) in SURFACES {
        for &mode in modes {
            all.push((
                format!("{surface:?}/{mode:?}"),
                Box::new(move || setup(surface, mode, Locale::En, ThemeChoice::Light)),
            ));
        }
    }
    let seed = expert_workspace();
    let session = seed.snapshot.as_ref().unwrap();
    for (s, set) in session.rule_sets.iter().enumerate() {
        for r in 0..set.rules.len() {
            all.push((format!("rule {s}.{r}"), Box::new(move || on_rule(s, r))));
        }
    }
    for file in &session.fallback_files {
        let path = file.path.clone();
        all.push((
            format!("fallback {path}"),
            Box::new(move || {
                let mut a = expert_workspace();
                a.update(Message::SelectFileRoute(path.clone()));
                a
            }),
        ));
    }
    for strategy in Strategy::all() {
        if strategy.needs_per_rule_field() {
            all.push((
                format!("rule 0.2 under {strategy:?}"),
                Box::new(move || {
                    let mut a = on_rule(0, 2);
                    a.update(Message::RuleSetSetStrategy(strategy));
                    a
                }),
            ));
        }
    }
    all.push((
        "path assistant".into(),
        Box::new(|| {
            let mut a = on_rule(0, 2);
            a.update(Message::PathAssistantOpen(0));
            a
        }),
    ));
    all
}

// ── The tree ──────────────────────────────────────────────────────────────

struct Found {
    id: Option<Id>,
    shown: String,
    bounds: Rectangle,
    visible: Option<Rectangle>,
}

struct Area {
    visible: Option<Rectangle>,
    bounds: Rectangle,
    content: Rectangle,
    offset: f32,
}

/// Every text input and scrollable of `element`, in tree order.
fn collect(
    element: Element<'_, Message>,
    size: Size,
    cache: user_interface::Cache,
    renderer: &mut iced::Renderer,
) -> (Vec<Found>, Vec<Area>, user_interface::Cache) {
    let (mut inputs, mut areas) = (Vec::new(), Vec::new());
    let mut ui = UserInterface::build(element, size, cache, renderer);
    {
        let mut find = (|c: Candidate<'_>| -> Option<()> {
            match c {
                Candidate::TextInput {
                    id,
                    state,
                    bounds,
                    visible_bounds,
                } => inputs.push(Found {
                    id: id.cloned(),
                    shown: state.text().to_owned(),
                    bounds,
                    visible: visible_bounds,
                }),
                Candidate::Scrollable {
                    bounds,
                    content_bounds,
                    visible_bounds,
                    translation,
                    ..
                } => areas.push(Area {
                    visible: visible_bounds,
                    bounds,
                    content: content_bounds,
                    offset: translation.y,
                }),
                _ => {}
            }
            None
        })
        .find();
        ui.operate(renderer, &mut operation::black_box(&mut find));
    }
    let cache = ui.into_cache();
    (inputs, areas, cache)
}

fn tree(live: &mut Live) -> (Vec<Found>, Vec<Area>) {
    let cache = std::mem::take(&mut live.cache);
    let (inputs, areas, cache) = collect(live.app.view(), live.size, cache, &mut live.renderer);
    live.cache = cache;
    (inputs, areas)
}

/// The view of whatever is drawn over the page. Exhaustive, so a new overlay
/// does not compile until it says here what it draws.
fn overlay_view(app: &App) -> Option<Element<'_, Message>> {
    use crate::app::Overlay;
    use crate::screens;
    match app.topmost_overlay()? {
        // The picker replaces the page rather than covering it.
        Overlay::ModePicker => None,
        Overlay::ConfirmDialog => Some(screens::confirm_dialog::view(app)),
        Overlay::CommandPalette => Some(screens::command_palette::view(app)),
        Overlay::TestRule => Some(screens::test_rule::view(app)),
        Overlay::PathAssistant => Some(screens::dotted_path::view(app)),
        Overlay::WorkspaceMenu => Some(screens::workspace_menu::view(app)),
        Overlay::Drawer => Some(crate::shell::bottom_drawer::view(app)),
    }
}

/// Positions, in tree order, of the inputs a user can reach: the overlay's
/// own when one is up (they close the tree), otherwise all of them.
fn top_layer(live: &mut Live) -> Vec<usize> {
    let (all, _) = tree(live);
    let Some(overlay) = overlay_view(&live.app) else {
        return (0..all.len()).collect();
    };
    let cache = user_interface::Cache::default();
    let (own, _, _) = collect(overlay, live.size, cache, &mut live.renderer);
    let first = all.len() - own.len();
    for (a, b) in all[first..].iter().zip(&own) {
        assert_eq!(a.shown, b.shown, "the overlay's inputs close the tree");
    }
    (first..all.len()).collect()
}

/// Scroll until the whole field is on screen, and say where that is.
fn bring_into_view(live: &mut Live, index: usize) -> Rectangle {
    for _ in 0..4 {
        let (inputs, areas) = tree(live);
        let field = &inputs[index];
        if let Some(visible) = field.visible
            && visible.height >= field.bounds.height - EPS
        {
            return visible;
        }
        let area = areas
            .iter()
            .filter(|a| contains(a.content, field.bounds))
            .min_by(|a, b| a.bounds.height.total_cmp(&b.bounds.height))
            .expect("a field off screen lies in a scrollable");
        let by = field.bounds.center_y() - area.offset - area.bounds.center_y();
        let at = area.visible.expect("the scrollable is on screen").center();
        live.cursor = mouse::Cursor::Available(at);
        live.send(Event::Mouse(mouse::Event::CursorMoved { position: at }));
        live.send(Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -by },
        }));
    }
    panic!("field {index} could not be scrolled into view");
}

// ── The inventory ─────────────────────────────────────────────────────────

/// The clipboard as a place to read a widget's own value from. An empty field
/// shows its placeholder, so what shows is not what it holds; and copying
/// sends the app nothing, so the app cannot colour the answer.
#[derive(Default)]
struct Copied(Option<String>);

impl clipboard::Clipboard for Copied {
    fn read(&self, _: clipboard::Kind) -> Option<String> {
        None
    }

    fn write(&mut self, _: clipboard::Kind, contents: String) {
        self.0 = Some(contents);
    }
}

/// What the focused field holds: select all, copy. Nothing copied is empty.
fn value_of(live: &mut Live) -> String {
    let command = |c: &str| {
        let mut event = press_key(KbKey::Character(c.into()), None);
        if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut event {
            *modifiers = Modifiers::COMMAND;
        }
        event
    };
    let events = [
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::COMMAND)),
        command("a"),
        command("c"),
        Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::empty())),
    ];
    let mut copied = Copied::default();
    let mut messages = Vec::new();
    let mut ui = UserInterface::build(
        live.app.view(),
        live.size,
        std::mem::take(&mut live.cache),
        &mut live.renderer,
    );
    let _ = ui.update(
        &events,
        live.cursor,
        &mut live.renderer,
        &mut copied,
        &mut messages,
    );
    live.cache = ui.into_cache();
    assert!(
        messages.is_empty(),
        "reading a field changed it: {messages:?}"
    );
    copied.0.unwrap_or_default()
}

struct Field {
    surface: usize,
    index: usize,
    id: Option<Id>,
    value: String,
}

struct Matrix {
    surfaces: Vec<(String, Build)>,
    fields: Vec<Field>,
}

fn renderer() -> iced::Renderer {
    Live::new(App::new().0, TYPING_WINDOW).renderer
}

/// A fresh app on the field's surface, with the field clicked.
fn focused(build: &Build, index: usize, renderer: iced::Renderer) -> Live {
    let mut live = Live {
        app: build(),
        renderer,
        cache: user_interface::Cache::default(),
        size: TYPING_WINDOW,
        cursor: mouse::Cursor::Unavailable,
    };
    let at = bring_into_view(&mut live, index);
    live.click(at.center());
    live
}

fn matrix() -> &'static Matrix {
    static MATRIX: OnceLock<Matrix> = OnceLock::new();
    MATRIX.get_or_init(|| {
        let surfaces = surfaces();
        let mut fields = Vec::new();
        let mut spare = renderer();
        for (surface, (_, build)) in surfaces.iter().enumerate() {
            let mut page = Live {
                app: build(),
                renderer: spare,
                cache: user_interface::Cache::default(),
                size: TYPING_WINDOW,
                cursor: mouse::Cursor::Unavailable,
            };
            let reachable = top_layer(&mut page);
            let (inputs, _) = tree(&mut page);
            spare = page.renderer;
            for index in reachable {
                let mut live = focused(build, index, spare);
                let value = value_of(&mut live);
                spare = live.renderer;
                fields.push(Field {
                    surface,
                    index,
                    id: inputs[index].id.clone(),
                    value,
                });
            }
        }
        Matrix { surfaces, fields }
    })
}

fn is_listed(list: &[(&str, &str)], id: Option<&Id>) -> bool {
    list.iter()
        .any(|(name, _)| id == Some(&Id::from(String::from(*name))))
}

fn name(matrix: &Matrix, field: &Field) -> String {
    let id = field
        .id
        .as_ref()
        .map_or_else(String::new, |id| format!(" {id:?}"));
    format!("{} #{}{id}", matrix.surfaces[field.surface].0, field.index)
}

// ── The shapes ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug)]
enum Stroke {
    Home,
    End,
    SelectAll,
    Delete,
    Type(char),
}

/// What a text field should hold: its text, the caret and a selection's end.
struct Expected {
    text: Vec<char>,
    caret: usize,
    anchor: usize,
}

impl Expected {
    fn apply(&mut self, stroke: Stroke) {
        let (from, to) = (self.caret.min(self.anchor), self.caret.max(self.anchor));
        match stroke {
            Stroke::Home => (self.caret, self.anchor) = (0, 0),
            Stroke::End => (self.caret, self.anchor) = (self.text.len(), self.text.len()),
            Stroke::SelectAll => (self.caret, self.anchor) = (self.text.len(), 0),
            Stroke::Delete => {
                let to = if from == to {
                    (to + 1).min(self.text.len())
                } else {
                    to
                };
                self.text.drain(from..to);
                (self.caret, self.anchor) = (from, from);
            }
            Stroke::Type(c) => {
                self.text.splice(from..to, [c]);
                (self.caret, self.anchor) = (from + 1, from + 1);
            }
        }
    }
}

fn press(live: &mut Live, stroke: Stroke) {
    match stroke {
        Stroke::Home => live.tap(KbKey::Named(Named::Home), None),
        Stroke::End => live.tap(KbKey::Named(Named::End), None),
        Stroke::SelectAll => {
            live.tap(KbKey::Named(Named::Home), None);
            live.select_to_end();
        }
        Stroke::Delete => live.tap(KbKey::Named(Named::Delete), None),
        Stroke::Type(' ') => live.tap(KbKey::Named(Named::Space), Some(" ")),
        Stroke::Type(c) => live.type_char(c),
    }
}

/// Run one shape over every field that already holds `floor` characters and
/// is not listed as untypable, and report every field that stops holding what
/// was typed.
fn run(shape: &str, strokes: &[Stroke], floor: usize) {
    let started = std::time::Instant::now();
    let matrix = matrix();
    let mut spare = renderer();
    let (mut typed, mut skipped, mut failures) = (0, Vec::new(), Vec::new());
    for field in &matrix.fields {
        if is_listed(UNTYPABLE, field.id.as_ref()) {
            continue;
        }
        if field.value.chars().count() < floor {
            skipped.push(name(matrix, field));
            continue;
        }
        typed += 1;
        let lower = is_listed(LOWER_CASED, field.id.as_ref());
        let mut want = Expected {
            text: field.value.chars().collect(),
            caret: 0,
            anchor: 0,
        };
        let mut live = focused(&matrix.surfaces[field.surface].1, field.index, spare);
        for (n, &stroke) in strokes.iter().enumerate() {
            press(&mut live, stroke);
            want.apply(stroke);
            let mut wanted: String = want.text.iter().collect();
            if lower {
                wanted.make_ascii_lowercase();
            }
            // An empty field shows its placeholder, which is not its text.
            if wanted.is_empty() {
                continue;
            }
            let got = tree(&mut live)
                .0
                .get(field.index)
                .map(|f| f.shown.clone())
                .unwrap_or_default();
            if got != wanted {
                failures.push(format!(
                    "{}: typed {:?}: field holds {got:?}, wanted {wanted:?}",
                    name(matrix, field),
                    &strokes[..=n]
                ));
                break;
            }
        }
        spare = live.renderer;
    }
    println!(
        "derived, {shape}: {typed} fields on {} surfaces in {:?}; skipped for fewer than {floor} characters: {skipped:#?}",
        matrix.surfaces.len(),
        started.elapsed()
    );
    assert!(
        failures.is_empty(),
        "{shape}: {} of {typed} fields did not hold what was typed:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

#[test]
fn two_characters() {
    run(
        "two characters",
        &[Stroke::Home, Stroke::Type('1'), Stroke::Type('2')],
        0,
    );
}

#[test]
fn one_of_each_class() {
    let strokes = [
        Stroke::End,
        Stroke::Type('X'),
        Stroke::Type('y'),
        Stroke::Type(' '),
        Stroke::Type('.'),
        Stroke::Type('-'),
    ];
    run("one of each class", &strokes, 0);
}

#[test]
fn a_decimal() {
    let strokes = [
        Stroke::SelectAll,
        Stroke::Type('0'),
        Stroke::Type('.'),
        Stroke::Type('5'),
    ];
    run("a decimal", &strokes, 0);
}

#[test]
fn a_caret_edit() {
    let strokes = [Stroke::End, Stroke::Home, Stroke::Delete, Stroke::Type('4')];
    run("a caret edit", &strokes, 2);
}

#[test]
fn a_leading_zero() {
    run("a leading zero", &[Stroke::Home, Stroke::Type('0')], 2);
}

/// The lists fail closed in both directions: the shapes fail on a field that
/// is not listed, and here an entry that no longer applies has to go. And a
/// probe that finds nothing would pass every shape.
#[test]
fn the_lists_are_exact_and_the_matrix_is_not_empty() {
    let matrix = matrix();
    let mut failures = Vec::new();
    let found: std::collections::BTreeSet<String> = matrix
        .fields
        .iter()
        .map(|f| match &f.id {
            Some(id) => format!("{id:?}"),
            None => format!("(no id) {}", name(matrix, f)),
        })
        .collect();
    let recorded: std::collections::BTreeSet<String> = RECORDED_IDS
        .iter()
        .map(|id| format!("{:?}", Id::from(String::from(*id))))
        .collect();
    for id in found.difference(&recorded) {
        failures.push(format!("{id} is on a surface and not in RECORDED_IDS"));
    }
    for id in recorded.difference(&found) {
        failures.push(format!("{id} is in RECORDED_IDS and on no surface"));
    }
    // A listed field must still do what its entry says, on the first surface
    // that has it, when `X` is typed at its end.
    let mut check = |list: &[(&str, &str)], suffix: &str| {
        for (id, reason) in list {
            let wanted = Some(Id::from(String::from(*id)));
            let Some(field) = matrix.fields.iter().find(|f| f.id == wanted) else {
                failures.push(format!("{id} is listed ({reason}): no such field"));
                continue;
            };
            let build = &matrix.surfaces[field.surface].1;
            let mut live = focused(build, field.index, renderer());
            press(&mut live, Stroke::End);
            press(&mut live, Stroke::Type('X'));
            let got = value_of(&mut live);
            let wanted = format!("{}{suffix}", field.value);
            if got != wanted {
                failures.push(format!(
                    "{id} is listed ({reason}): holds {got:?}, wanted {wanted:?}"
                ));
            }
        }
    };
    check(LOWER_CASED, "x");
    check(UNTYPABLE, "");
    println!("derived: {} inputs on the top layer", matrix.fields.len());
    assert!(failures.is_empty(), "\n  {}", failures.join("\n  "));
}
