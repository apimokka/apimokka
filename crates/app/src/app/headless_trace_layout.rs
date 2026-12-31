//! Where the Trace screen's notes and Pause button sit, measured on the live
//! tree (D-79 and D-80, task 120).
//!
//! Layout, so asserted from `bounds()` and never from a number typed twice:
//! every edge compared here is read from the tree, and the only constants are
//! the ones the view itself is built from.

use super::*;

/// What the tree lays out, with its places.
struct Boxes {
    containers: Vec<Rectangle>,
    /// The note strip's own background (`trace::NOTE_ID`), when one is drawn.
    note: Option<Rectangle>,
    texts: Vec<(String, Rectangle)>,
    inputs: Vec<Rectangle>,
    /// The event list's scrollable: the width the cards are laid out in.
    list: Rectangle,
}

impl Live {
    fn boxes(&mut self) -> Boxes {
        let mut containers = Vec::new();
        let mut note = None;
        let mut texts = Vec::new();
        let mut inputs = Vec::new();
        let mut list = None;
        let mut ui = UserInterface::build(
            self.app.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        {
            let mut find = (|c: Candidate<'_>| -> Option<()> {
                match c {
                    Candidate::Container { id, bounds, .. } => {
                        if id.is_some_and(|i| {
                            format!("{i:?}").contains(crate::screens::trace::NOTE_ID)
                        }) {
                            note = Some(bounds);
                        }
                        containers.push(bounds)
                    }
                    Candidate::Text {
                        content, bounds, ..
                    } => texts.push((content.to_owned(), bounds)),
                    Candidate::TextInput { bounds, .. } => inputs.push(bounds),
                    Candidate::Scrollable { id, bounds, .. }
                        if id.is_some_and(|i| {
                            format!("{i:?}").contains(crate::screens::trace::EVENTS_SCROLLABLE_ID)
                        }) =>
                    {
                        list = Some(bounds)
                    }
                    _ => {}
                }
                None
            })
            .find();
            ui.operate(&self.renderer, &mut operation::black_box(&mut find));
        }
        self.cache = ui.into_cache();
        Boxes {
            containers,
            note,
            texts,
            inputs,
            list: list.expect("the Trace screen has its event list"),
        }
    }
}

fn contains(outer: Rectangle, inner: Rectangle) -> bool {
    const EPS: f32 = 0.01;
    inner.x >= outer.x - EPS
        && inner.y >= outer.y - EPS
        && inner.x + inner.width <= outer.x + outer.width + EPS
        && inner.y + inner.height <= outer.y + outer.height + EPS
}

fn text_at<'b>(boxes: &'b Boxes, caption: &str) -> &'b Rectangle {
    boxes
        .texts
        .iter()
        .find(|(t, _)| t == caption)
        .map(|(_, b)| b)
        .unwrap_or_else(|| panic!("no {caption:?} on the screen"))
}

/// A note's background and the left edge of its text.
struct Placed {
    background: Rectangle,
    text_left: f32,
}

/// The note strip's own background, and where its text starts. The container is
/// found by its id, not by its place in the nesting, and must hold the text.
fn strip_around(boxes: &Boxes, caption: &str) -> Placed {
    let text = *text_at(boxes, caption);
    let background = boxes.note.expect("a note strip is drawn");
    assert!(
        contains(background, text),
        "{caption:?} is inside the strip"
    );
    Placed {
        background,
        text_left: text.x,
    }
}

/// The first (topmost) card. Rows are wrapped in a transparent cursor gap
/// (`cursor_wrap`) and that is the widest container narrower than the list;
/// the card's own background is the next one in. The two are told apart by
/// nesting, never by a number, and `the_card_is_found_by_its_own_shape` checks
/// the identification.
fn first_card(boxes: &Boxes, first_row_path: &str) -> Placed {
    let path = *text_at(boxes, first_row_path);
    let mut around: Vec<Rectangle> = boxes
        .containers
        .iter()
        .copied()
        .filter(|c| contains(*c, path) && c.width < boxes.list.width - 0.01)
        .collect();
    around.sort_by(|a, b| b.width.total_cmp(&a.width));
    let (gap, card) = (around[0], around[1]);
    assert!(
        contains(gap, card) && gap.width > card.width,
        "the cursor gap wraps the card: {gap:?} / {card:?}"
    );
    let text_left = boxes
        .texts
        .iter()
        .filter(|(_, b)| contains(card, *b))
        .map(|(_, b)| b.x)
        .fold(f32::INFINITY, f32::min);
    Placed {
        background: card,
        text_left,
    }
}

/// The rule, pure: data in, violations out, so the control below can feed it
/// the geometry the defect had and watch it fail.
fn alignment_violations(strip: &Placed, card: &Placed, list: Rectangle) -> Vec<String> {
    let mut out = Vec::new();
    const EPS: f32 = 0.05;
    if (strip.background.x - card.background.x).abs() > EPS {
        out.push(format!(
            "the strip's background starts at {:.1}, the card's at {:.1}",
            strip.background.x, card.background.x
        ));
    }
    let (strip_right, card_right) = (
        strip.background.x + strip.background.width,
        card.background.x + card.background.width,
    );
    if (strip_right - card_right).abs() > EPS {
        out.push(format!(
            "the strip's background ends at {strip_right:.1}, the card's at {card_right:.1}"
        ));
    }
    if (strip.text_left - card.text_left).abs() > EPS {
        out.push(format!(
            "the strip's text starts at {:.1}, the card's at {:.1}",
            strip.text_left, card.text_left
        ));
    }
    // The cards are inset from the list's own edges: a strip that reaches an
    // edge the cards do not is the defect, whatever the cards' inset is.
    if strip.background.x <= list.x + EPS && card.background.x > list.x + EPS {
        out.push("the strip touches the list's left edge and the cards do not".to_owned());
    }
    out
}

fn first_path(live: &Live) -> String {
    crate::regions::filtered_trace_events(&live.app)
        .last()
        .expect("the fixture is populated")
        .request
        .url_path
        .clone()
}

#[test]
fn both_strips_are_drawn_between_the_cards_edges_with_their_text() {
    // D-79: the strip's background aligns with the cards', its text with theirs.
    for locale in [Locale::En, Locale::Ja] {
        // (recording, paused, the note that identifies the strip).
        for (recording, paused, note) in [
            (false, false, Key::TraceRecordingOffNote),
            (true, true, Key::TracePausedNote),
        ] {
            let mut live = trace_screen(locale, recording);
            if paused {
                live.app.update(Message::TracePauseToggle);
            }
            let path = first_path(&live);
            let boxes = live.boxes();
            let strip = strip_around(&boxes, locale.t(note));
            let card = first_card(&boxes, &path);
            let violations = alignment_violations(&strip, &card, boxes.list);
            assert!(
                violations.is_empty(),
                "{locale:?}, recording {recording}, paused {paused}: {violations:?}"
            );
        }
    }
}

#[test]
fn the_alignment_rule_fails_on_the_geometry_the_defect_had() {
    // The control: task 120's frames. The strip's background began at the pane's
    // edge (0) and its text at the strip's own padding; the cards sat in by the
    // list's padding and the cursor gap. Built from the live geometry with the
    // strip pulled back to the window's edge, so it follows whatever the card is.
    let mut live = trace_screen(Locale::En, true);
    live.app.update(Message::TracePauseToggle);
    let path = first_path(&live);
    let boxes = live.boxes();
    let strip = strip_around(&boxes, Locale::En.t(Key::TracePausedNote));
    let card = first_card(&boxes, &path);
    assert!(
        alignment_violations(&strip, &card, boxes.list).is_empty(),
        "the live geometry is the passing case"
    );
    let inset = strip.background.x - boxes.list.x;
    assert!(inset > 0.0, "the strip is inset at all");
    let old = Placed {
        background: Rectangle {
            x: boxes.list.x,
            width: boxes.list.width,
            ..strip.background
        },
        text_left: strip.text_left - inset,
    };
    let found = alignment_violations(&old, &card, boxes.list);
    assert!(
        found.len() >= 3,
        "background edges, text and the touching rule each fire: {found:?}"
    );
    // And one side alone: an inset only on the left is not aligned either.
    let lopsided = Placed {
        background: Rectangle {
            width: strip.background.width + inset,
            ..strip.background
        },
        text_left: strip.text_left,
    };
    assert!(!alignment_violations(&lopsided, &card, boxes.list).is_empty());
}

#[test]
fn the_card_is_found_by_its_own_shape() {
    // `first_card` tells the transparent cursor gap from the card by nesting. If
    // a later change put a container between them, the card found would be the
    // wrong one and the alignment test would measure the wrong edge; this pins
    // what the identification relies on: the card is inside the gap, narrower,
    // and holds the row's glyph and its path.
    let mut live = trace_screen(Locale::En, true);
    let path = first_path(&live);
    let boxes = live.boxes();
    let card = first_card(&boxes, &path);
    let inside = |t: &str| contains(card.background, *text_at(&boxes, t));
    assert!(inside(&path), "the card holds the path");
    assert!(
        card.text_left > card.background.x,
        "the text is inside the card's edge"
    );
}

/// How a screen's Pause button, filter and first row sit, on **both** axes.
///
/// D-109 (task 124): until now this measured across only (`x`, width), and the
/// strip it guards pushes the list *down*, so a filter bar that moved up or grew
/// taller passed every check here.
#[derive(Debug, PartialEq)]
struct Stance {
    filter_width: f32,
    filter_x: f32,
    filter_y: f32,
    filter_height: f32,
    clear_x: f32,
    clear_y: f32,
    clear_height: f32,
    /// The Pause/Resume caption: x and width change with the caption (centred in
    /// a fixed slot), so only where it sits vertically is compared.
    pause_y: f32,
    pause_height: f32,
    first_row_x: f32,
    first_row_width: f32,
    /// Moves by exactly the strip's height when paused (D-80(b), pinned in the
    /// last test), so it is compared only between two states that show no strip.
    first_row_y: f32,
}

fn stance(live: &mut Live, locale: Locale) -> Stance {
    let path = first_path(live);
    let boxes = live.boxes();
    let filter = boxes
        .inputs
        .iter()
        .copied()
        .find(|i| i.y < boxes.list.y)
        .expect("the filter field is above the list");
    let row = text_at(&boxes, &path);
    let clear = text_at(&boxes, locale.t(Key::TraceClear));
    let pause = boxes
        .texts
        .iter()
        .find(|(t, _)| t == locale.t(Key::TracePause) || t == locale.t(Key::TraceResume))
        .map(|(_, b)| *b)
        .expect("the Pause/Resume caption is on screen");
    Stance {
        filter_width: filter.width,
        filter_x: filter.x,
        filter_y: filter.y,
        filter_height: filter.height,
        clear_x: clear.x,
        clear_y: clear.y,
        clear_height: clear.height,
        pause_y: pause.y,
        pause_height: pause.height,
        first_row_x: row.x,
        first_row_width: row.width,
        first_row_y: row.y,
    }
}

fn same_to_a_hundredth(a: &Stance, b: &Stance, rows_y_too: bool) -> bool {
    let close = |x: f32, y: f32| (x - y).abs() < 0.01;
    close(a.filter_width, b.filter_width)
        && close(a.filter_x, b.filter_x)
        && close(a.filter_y, b.filter_y)
        && close(a.filter_height, b.filter_height)
        && close(a.clear_x, b.clear_x)
        && close(a.clear_y, b.clear_y)
        && close(a.clear_height, b.clear_height)
        && close(a.pause_y, b.pause_y)
        && close(a.pause_height, b.pause_height)
        && close(a.first_row_x, b.first_row_x)
        && close(a.first_row_width, b.first_row_width)
        && (!rows_y_too || close(a.first_row_y, b.first_row_y))
}

#[test]
fn the_two_captions_are_different_widths_so_the_test_below_can_see_one() {
    // Non-vacuity. If Pause and Resume measured the same in a locale, "pressing
    // moves nothing" would hold for the old code too.
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        let pause = text_at(&live.boxes(), locale.t(Key::TracePause)).width;
        live.app.update(Message::TracePauseToggle);
        let resume = text_at(&live.boxes(), locale.t(Key::TraceResume)).width;
        assert!(
            (pause - resume).abs() > 1.0,
            "{locale:?}: {pause:.1} px against {resume:.1} px"
        );
    }
}

#[test]
fn pressing_pause_leaves_the_filter_and_buttons_where_they_are_and_the_rows_in_their_columns() {
    // D-80(a), in both locales: a reservation computed from the English caption
    // would pass the first and fail the second. D-109: and on both axes -- the
    // paused strip pushes the *list* down, so the filter row and the buttons must
    // keep their `y` and height, and the rows return to their `y` on Resume.
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        let before = stance(&mut live, locale);
        press_caption(&mut live, pause_word(locale));
        assert!(live.app.trace_paused, "{locale:?}: setup sanity");
        let paused = stance(&mut live, locale);
        assert!(
            same_to_a_hundredth(&before, &paused, false),
            "{locale:?}: pressing Pause moved something: {before:?} -> {paused:?}"
        );
        press_caption(&mut live, locale.t(Key::TraceResume));
        let back = stance(&mut live, locale);
        assert!(
            same_to_a_hundredth(&before, &back, true),
            "{locale:?}: Resume moved something: {before:?} -> {back:?}"
        );
    }
}

#[test]
fn the_caption_not_shown_is_not_in_the_tree() {
    // The reservation is measured, not drawn: no invisible copy for the control
    // census or anything that walks the tree to find.
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        let count = |live: &mut Live, caption: &str| {
            live.texts().iter().filter(|(t, _)| t == caption).count()
        };
        assert_eq!(count(&mut live, locale.t(Key::TracePause)), 1, "{locale:?}");
        assert_eq!(
            count(&mut live, locale.t(Key::TraceResume)),
            0,
            "{locale:?}"
        );
        live.app.update(Message::TracePauseToggle);
        assert_eq!(count(&mut live, locale.t(Key::TracePause)), 0, "{locale:?}");
        assert_eq!(
            count(&mut live, locale.t(Key::TraceResume)),
            1,
            "{locale:?}"
        );
    }
}

#[test]
fn the_two_notes_are_never_on_screen_together() {
    // D-80(b)'s premise, from the state machine and not from a sentence: the
    // recording-off strip needs recording off, the paused strip needs it on.
    for locale in [Locale::En, Locale::Ja] {
        for recording in [true, false] {
            for press_first in [false, true] {
                let mut live = trace_screen(locale, recording);
                if press_first {
                    live.app.update(Message::TracePauseToggle);
                }
                let off = live.shows(locale.t(Key::TraceRecordingOffNote));
                let paused = live.shows(locale.t(Key::TracePausedNote));
                assert!(
                    !(off && paused),
                    "{locale:?}, recording {recording}, pressed {press_first}: both strips"
                );
                assert_eq!(
                    off, !recording,
                    "{locale:?}: off strip iff recording is off"
                );
                assert_eq!(
                    paused,
                    recording && press_first,
                    "{locale:?}: paused strip iff pressed with recording on"
                );
            }
        }
    }
}

#[test]
fn pausing_pushes_the_list_down_by_exactly_the_paused_strip_and_that_is_still_open() {
    // D-80(b), **open**: the band is not reserved, because with recording on and
    // nothing pressed -- the state every session starts in -- a reserved band is
    // an empty strip-high gap between the divider and the first card. Reported
    // rather than shipped (task 120 Part 2(b)). This pins the only movement that
    // is left, so a change that reserves the band, or one that makes anything else
    // move, fails here and the decision is made on purpose.
    for locale in [Locale::En, Locale::Ja] {
        let mut live = trace_screen(locale, true);
        let path = first_path(&live);
        let before = text_at(&live.boxes(), &path).y;
        live.app.update(Message::TracePauseToggle);
        let boxes = live.boxes();
        let strip = strip_around(&boxes, locale.t(Key::TracePausedNote));
        let after = text_at(&boxes, &path).y;
        assert!(
            ((after - before) - strip.background.height).abs() < 0.01,
            "{locale:?}: rows moved {:.2} px, the strip is {:.2} px tall",
            after - before,
            strip.background.height
        );
    }
}
