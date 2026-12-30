//! Task 102 (D-96, D-98) — can the model leave the Dashboard's four stops at all,
//! with no compositor in the room?
//!
//! The rig has seen, in four runs of five, a Tab from the Dashboard's search
//! stop land on "Create" instead of the workspace list. Every writer of
//! `focused_region` is reached from `update`, and the only subscription is keys,
//! so the model *should* be deterministic. These tests ask whether it is, over
//! thousands of Tabs, under the path that is closest to the runtime that a test
//! can get without a window:
//!
//! 1. real key events go through the **real widget tree** (`UserInterface::update`),
//!    which says whether a widget captured them (a focused `text_input` does for
//!    most keys);
//! 2. the event and that status go through the application's own
//!    `global_key_message_on`, exactly the function the subscription is;
//! 3. the message goes through `update_and_dispatch`, not `update`: it is the
//!    one that returns the widget operations (focus the search field, release it,
//!    scroll into view);
//! 4. those operations are **executed on the tree** (`Action::Widget`), so the
//!    search field really does hold native focus at the search stop, as it does
//!    in the window.
//!
//! What it does not have: a window, a compositor, winit's event loop and its
//! timing, redraw requests, the clock (the caret blink), and a pointer. Those
//! are the next task's list if this comes back clean.
//!
//! CORRECTED 2026-12-29 (task 102 review §4). This module was written on the
//! premise that `focus_adjacent_region` reaches an earlier stop *if and only
//! if* `valid_focused_region()` is `None`. **That is false**, and the rig's own
//! anomaly table disproves it: the `None` branch lands on `order.first()`, one
//! fixed region, and the five recorded anomalies land on two different ones
//! (four Search -> Create, one **Pins -> Workspaces**). All five are a move of
//! **-1 mod 4** -- which is also **+3 mod 4**, and the timing in the same log
//! picks the second reading. Every anomaly, and only an anomaly, is a Tab whose
//! press->release gap crosses the compositor's `repeat_info(25, 600)` delay
//! (653, 997, 998, 999, 1000 ms; the longest clean Tab in the run is 583 ms).
//! winit synthesises key repeat client-side on a timer, so **the repeats never
//! appear on the wire**, iced carries `repeat` through, and
//! `global_key_message_on` passes a repeated Tab straight to `TabPressed` --
//! `Enter` filters `repeat`, Tab deliberately does not (task 089/D-84). A hold
//! of 653 ms is 2 repeats (3 moves, +3) and ~997 ms is 10 (11 moves, +3).
//! So D-96 is **one keystroke arriving as several**, not a model that wanders,
//! and these tests are right to be green: `update` does exactly what it is told.
//! They cannot reach it, because `Runtime::tap` models the keystroke the rig
//! *intended* -- see the note on `tap`.
//!
//! Boundary decision: single-responsibility — one harness and what it can ask of
//! the Dashboard's four stops: the cycle the keys drive, and (task 112, D-98) whether
//! the pointer can move native focus and the region cursor apart, which is the same
//! state the keys move; it does not belong with the layout matrix or the typing cases,
//! which never ask what the *sequence* of keys does to the cursor.

use super::*;
use iced::keyboard::key::Named;
use iced::keyboard::{Key as KbKey, Modifiers};
use iced::{Event, Size, mouse};
use iced_test::Selector as _;
use iced_test::futures::futures::{FutureExt as _, StreamExt as _};
use iced_test::runtime::core::renderer::Headless as _;
use iced_test::runtime::core::widget::operation;
use iced_test::runtime::core::{Font, Pixels, clipboard};
use iced_test::runtime::{UserInterface, user_interface};
use iced_test::selector::Candidate;
use iced_test::simulator::{press_key, release_key};

use crate::regions::Region;

const WINDOW: Size = Size::new(1280.0, 720.0);
/// The four stops, in the order `regions.rs` declares (`Region::order_for`).
const STOPS: [Region; 4] = [
    Region::DashboardCreate,
    Region::DashboardSearch,
    Region::DashboardWorkspaces,
    Region::DashboardPins,
];

struct Runtime {
    app: App,
    renderer: iced::Renderer,
    cache: user_interface::Cache,
    /// Execute the widget operations `update_and_dispatch` returns. Off, the
    /// search field never takes native focus (the other half of the variation
    /// the task asks for).
    run_tasks: bool,
    /// The `text` a Tab key press carries (winit gives "\t"; a test has to say).
    tab_text: Option<&'static str>,
    /// Taken before anything is focused, and sent as the redraw's time: a caret
    /// blinks on `now - focused_at` and `Instant` subtraction saturates, so this
    /// pins the caret to "visible" however slow the machine is.
    epoch: std::time::Instant,
    /// How the runtime may order things that the first harness serialised:
    /// `Deferred` runs a message's widget operations only when the NEXT event
    /// arrives (they are tasks, scheduled after `update`); `Batched` delivers a
    /// key's press and release in ONE `ui.update`, so the second is judged
    /// against a tree the first has not yet changed.
    order: Order,
    pending: Vec<iced::Task<Message>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Order {
    Immediate,
    Deferred,
    Batched,
}

impl Runtime {
    fn new(app: App, run_tasks: bool, tab_text: Option<&'static str>) -> Self {
        let renderer = iced_test::futures::futures::executor::block_on(iced::Renderer::new(
            Font::with_name("Fira Sans"),
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("headless renderer");
        Runtime {
            app,
            renderer,
            cache: user_interface::Cache::default(),
            run_tasks,
            tab_text,
            epoch: std::time::Instant::now(),
            order: Order::Immediate,
            pending: Vec::new(),
        }
    }

    fn dispatch(&mut self, message: Message) {
        let task = self.app.update_and_dispatch(message);
        if !self.run_tasks {
            return;
        }
        if self.order == Order::Deferred {
            self.pending.push(task);
            return;
        }
        self.run(task);
    }

    fn run(&mut self, task: iced::Task<Message>) {
        let Some(mut stream) = iced_test::runtime::task::into_stream(task) else {
            return;
        };
        // A stream that is not ready is a timer or an I/O wait: not something the
        // Dashboard's Tab produces, and not something a headless test can wait for.
        while let Some(Some(action)) = stream.next().now_or_never() {
            match action {
                iced_test::runtime::Action::Output(m) => self.dispatch(m),
                iced_test::runtime::Action::Widget(mut op) => {
                    let mut ui = UserInterface::build(
                        self.app.view(),
                        WINDOW,
                        std::mem::take(&mut self.cache),
                        &mut self.renderer,
                    );
                    ui.operate(&self.renderer, op.as_mut());
                    self.cache = ui.into_cache();
                }
                _ => {}
            }
        }
    }

    /// One event the way the runtime delivers it: to the widgets, then (with the
    /// status they returned) to the subscription, then the messages to `update`.
    fn send(&mut self, event: Event) {
        self.send_all(&[event]);
    }

    fn send_all(&mut self, events: &[Event]) {
        self.send_all_at(events, mouse::Cursor::Unavailable);
    }

    /// `send_all` with the pointer somewhere (task 112): a click needs a cursor,
    /// and a mouse area only publishes when the pointer is over it.
    fn send_all_at(&mut self, events: &[Event], cursor: mouse::Cursor) {
        // Deferred operations land just before the next key PRESS: after the
        // release of the key that caused them, and before the next Tab acts.
        if events
            .iter()
            .any(|e| matches!(e, Event::Keyboard(iced::keyboard::Event::KeyPressed { .. })))
        {
            for task in std::mem::take(&mut self.pending) {
                self.run(task);
            }
        }
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            self.app.view(),
            WINDOW,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let (_, statuses) = ui.update(
            events,
            cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        self.cache = ui.into_cache();
        let mut queue = messages;
        for (event, status) in events.iter().zip(statuses) {
            if let Some(m) =
                global_key_message_on(event, status, crate::accelerator::Platform::current())
            {
                queue.push(m);
            }
        }
        for m in queue {
            self.dispatch(m);
        }
    }

    /// One keystroke as the rig intends it: a press, a release.
    fn tap(&mut self, key: Named) {
        self.tap_held(key, 0, false);
    }

    /// One keystroke as the APPLICATION may receive it (task 103, D-96). A key held
    /// past the compositor's repeat delay is, to `update`, a press followed by
    /// `repeats` MORE presses with `repeat: true` (winit synthesises them on a
    /// client-side timer, so they never appear on the wire), then one release.
    /// `shift` is a real Shift: `ModifiersChanged`, and the modifier on every press.
    /// `tap` above is the rig's intent; this is what arrived when the machine was slow.
    fn tap_held(&mut self, key: Named, repeats: usize, shift: bool) {
        let text = (key == Named::Tab).then_some(self.tab_text).flatten();
        let mods = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::empty()
        };
        let press = |repeat: bool| {
            let mut event = press_key(KbKey::Named(key), text.map(Into::into));
            if let Event::Keyboard(iced::keyboard::Event::KeyPressed {
                modifiers,
                repeat: flag,
                ..
            }) = &mut event
            {
                *modifiers = mods;
                *flag = repeat;
            }
            event
        };
        if shift {
            self.send(Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
                mods,
            )));
        }
        let mut events = vec![press(false)];
        events.extend((0..repeats).map(|_| press(true)));
        events.push(release_key(KbKey::Named(key)));
        if self.order == Order::Batched {
            self.send_all(&events);
        } else {
            for event in events {
                self.send(event);
            }
        }
        if shift {
            self.send(Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
                Modifiers::empty(),
            )));
        }
    }

    /// The frame as pixels: what the window would draw, from the live tree
    /// (native focus included). A `text_input` draws with the status it last saw
    /// on a `RedrawRequested` (`last_status`), so one is delivered first, as the
    /// runtime does every frame; without it the field would draw as it was.
    fn pixels(&mut self) -> Vec<u8> {
        let mut ui = UserInterface::build(
            self.app.view(),
            WINDOW,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let _ = ui.update(
            &[Event::Window(iced::window::Event::RedrawRequested(
                self.epoch,
            ))],
            mouse::Cursor::Unavailable,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        let theme = self.app.theme();
        ui.draw(
            &mut self.renderer,
            &theme,
            &iced_test::runtime::core::renderer::Style {
                text_color: iced::Color::BLACK,
            },
            mouse::Cursor::Unavailable,
        );
        self.cache = ui.into_cache();
        self.renderer.screenshot(
            iced::Size::new(WINDOW.width as u32, WINDOW.height as u32),
            1.0,
            iced::Color::WHITE,
        )
    }

    /// Take native focus away from whatever has it, as the runtime does when a
    /// region without a text field is entered.
    fn release_native_focus(&mut self) {
        let mut ui = UserInterface::build(
            self.app.view(),
            WINDOW,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        ui.operate(&self.renderer, &mut operation::focusable::unfocus::<()>());
        self.cache = ui.into_cache();
    }

    /// The pointer pressing at `at` and, a moment later, releasing at `to`
    /// (the same point is a click; two points are a drag).
    fn mouse_press_release(&mut self, at: iced::Point, to: iced::Point) {
        use iced::mouse::{Button, Event as M};
        self.send_all_at(
            &[Event::Mouse(M::ButtonPressed(Button::Left))],
            mouse::Cursor::Available(at),
        );
        self.send_all_at(
            &[Event::Mouse(M::ButtonReleased(Button::Left))],
            mouse::Cursor::Available(to),
        );
    }

    /// Where the Dashboard's search field is, from the live tree.
    fn search_bounds(&mut self) -> iced::Rectangle {
        let mut found = None;
        let mut ui = UserInterface::build(
            self.app.view(),
            WINDOW,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        {
            let mut find = (|c: Candidate<'_>| -> Option<()> {
                if let Candidate::Focusable {
                    id: Some(id),
                    bounds,
                    ..
                } = c
                    && format!("{id:?}").contains(crate::screens::dashboard::SEARCH_INPUT_ID)
                {
                    found = Some(bounds);
                }
                None
            })
            .find();
            ui.operate(&self.renderer, &mut operation::black_box(&mut find));
        }
        self.cache = ui.into_cache();
        found.expect("the Dashboard's search input is in the tree")
    }

    /// Does the Dashboard's search `text_input` hold native focus right now?
    fn search_has_native_focus(&mut self) -> bool {
        let mut focused = None;
        let mut ui = UserInterface::build(
            self.app.view(),
            WINDOW,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        {
            let mut find = (|c: Candidate<'_>| -> Option<()> {
                if let Candidate::Focusable {
                    id: Some(id),
                    state,
                    ..
                } = c
                    && format!("{id:?}").contains(crate::screens::dashboard::SEARCH_INPUT_ID)
                {
                    focused = Some(state.is_focused());
                }
                None
            })
            .find();
            ui.operate(&self.renderer, &mut operation::black_box(&mut find));
        }
        self.cache = ui.into_cache();
        focused.expect("the Dashboard's search input is in the tree")
    }
}

/// How the Dashboard is reached.
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// What the rig sends from a fresh Guided launch: Tab (first card), Return
    /// (choose it), Tab (Welcome's action), Return (open the Dashboard).
    RigKeys,
    /// The messages those keys produce, sent straight to `update_and_dispatch`.
    Messages,
}

fn at_dashboard(entry: Entry, run_tasks: bool, tab_text: Option<&'static str>) -> Runtime {
    at_dashboard_ordered(entry, run_tasks, tab_text, Order::Immediate)
}

fn at_dashboard_ordered(
    entry: Entry,
    run_tasks: bool,
    tab_text: Option<&'static str>,
    order: Order,
) -> Runtime {
    let mut rt = Runtime::new(App::new().0, run_tasks, tab_text);
    rt.order = order;
    match entry {
        Entry::RigKeys => {
            for key in [Named::Tab, Named::Enter, Named::Tab, Named::Enter] {
                rt.tap(key);
            }
        }
        Entry::Messages => {
            for m in [
                Message::TabPressed,
                Message::EnterPressed,
                Message::TabPressed,
                Message::EnterPressed,
            ] {
                rt.dispatch(m);
            }
        }
    }
    assert_eq!(
        rt.app.view,
        AppView::Dashboard,
        "{entry:?}: the entry did not reach the Dashboard (mode {:?})",
        rt.app.audience_mode
    );
    rt
}

/// `cycles` times round the four stops. After **every** Tab: the model's
/// `focused_region` is the stop `regions.rs` declares, `valid_focused_region` is
/// the same, the cursor belongs to it, and the search field holds native focus
/// exactly at the search stop (when operations run).
fn drive(entry: Entry, run_tasks: bool, tab_text: Option<&'static str>, cycles: usize) {
    drive_ordered(entry, run_tasks, tab_text, cycles, Order::Immediate);
}

fn drive_ordered(
    entry: Entry,
    run_tasks: bool,
    tab_text: Option<&'static str>,
    cycles: usize,
    order: Order,
) {
    let mut rt = at_dashboard_ordered(entry, run_tasks, tab_text, order);
    let label = format!("{entry:?}, tasks={run_tasks}, tab text={tab_text:?}, {order:?}");
    for cycle in 0..cycles {
        for (i, stop) in STOPS.iter().enumerate() {
            rt.tap(Named::Tab);
            assert_eq!(
                rt.app.focused_region,
                Some(*stop),
                "{label}: cycle {cycle}, Tab {} — the model is not on the stop the order declares",
                i + 1
            );
            assert_eq!(
                rt.app.valid_focused_region(),
                Some(*stop),
                "{label}: cycle {cycle}, Tab {} — focused_region is not a valid stop",
                i + 1
            );
            assert!(
                rt.app.dash_search.is_empty(),
                "{label}: cycle {cycle}, Tab {} — the Tab typed into the search field: {:?}",
                i + 1,
                rt.app.dash_search
            );
            if order == Order::Deferred && *stop == Region::DashboardSearch {
                // The deferral is real: the focus operation has not run yet.
                assert!(
                    !rt.search_has_native_focus(),
                    "{label}: the deferred focus operation ran early, so this variant tests nothing"
                );
            }
            if run_tasks && order == Order::Immediate {
                assert_eq!(
                    rt.search_has_native_focus(),
                    *stop == Region::DashboardSearch,
                    "{label}: cycle {cycle}, Tab {} — native focus of the search field disagrees with the model",
                    i + 1
                );
            }
        }
    }
}

#[test]
fn rig_keys_with_operations_executed_and_winit_tab_text_never_leave_the_four_stops() {
    drive(Entry::RigKeys, true, Some("\t"), 250);
}

#[test]
fn rig_keys_with_operations_executed_and_no_tab_text_never_leave_the_four_stops() {
    drive(Entry::RigKeys, true, None, 250);
}

#[test]
fn rig_keys_without_operations_never_leave_the_four_stops() {
    drive(Entry::RigKeys, false, Some("\t"), 250);
}

#[test]
fn widget_operations_that_run_one_event_late_never_leave_the_four_stops() {
    drive_ordered(Entry::RigKeys, true, Some("\t"), 250, Order::Deferred);
}

#[test]
fn a_tabs_press_and_release_in_one_batch_never_leave_the_four_stops() {
    drive_ordered(Entry::RigKeys, true, Some("\t"), 250, Order::Batched);
}

#[test]
fn entry_by_messages_then_keys_never_leave_the_four_stops() {
    drive(Entry::Messages, true, None, 250);
    drive(Entry::Messages, false, None, 250);
}

// ── D-98: the search stop draws no evidence of the region cursor ──────────
//
// `screens/dashboard.rs` reads `focused_region` for the Create button, the
// workspace rows and the pin toggles, and never for the search field: its only
// indicator is the native focus ring (`theme::text_input_style` has no access to
// the application). So with the field natively focused, the frame is the same
// whether the region cursor is on Search, nowhere, or anywhere outside the
// Dashboard's four stops. A person cannot tell either, and neither can the rig:
// its "Search" reference frame is a *class* of model states (task 097).
//
// THIS TEST PINS A DEFECT ON PURPOSE. Its failure is the signal: when D-98 is
// fixed (the field's border takes the region-cursor colour when
// `focused_region == Some(DashboardSearch)`), `the_search_frame_cannot_tell_the_
// region_cursor_from_none` MUST fail, and must then be INVERTED (the two frames
// differ), not deleted — the same treatment as the pointer shield's guard.
//
// What the comparison can see, established before it was trusted: `inspect`
// collects text and bounds from a fresh tree with no native focus; it carries no
// colour, so it would pass whether or not any ring existed and is not used here.
// The comparison is on **pixels of the live tree**, and `the_comparison_can_see_
// the_focus_ring` shows it does see a border: native focus on and off differ.

fn search_stop() -> Runtime {
    let mut rt = at_dashboard(Entry::RigKeys, true, Some("\t"));
    rt.tap(Named::Tab);
    rt.tap(Named::Tab);
    assert_eq!(rt.app.focused_region, Some(Region::DashboardSearch));
    assert!(
        rt.search_has_native_focus(),
        "setup: the field holds native focus"
    );
    rt
}

fn differing_pixels(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len(), "the two frames are different sizes");
    let (a, b) = (a.as_chunks::<4>().0, b.as_chunks::<4>().0);
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}

#[test]
fn the_comparison_can_see_the_focus_ring() {
    let mut rt = search_stop();
    let ringed = rt.pixels();
    rt.release_native_focus();
    assert!(
        !rt.search_has_native_focus(),
        "setup: native focus released"
    );
    let bare = rt.pixels();
    assert!(
        differing_pixels(&ringed, &bare) > 100,
        "a pixel comparison that cannot tell a focused field from an unfocused one proves nothing about the cursor"
    );
}

/// D-98, fixed at task 112: this was `the_search_frame_cannot_tell_the_region_cursor_from_none`
/// (task 102), whose message said to invert it, not delete it, when the defect was fixed. The
/// field now draws the region cursor as the ring (`theme::cursor_style` on a wrapper; task 113
/// replaced task 112's 3 px border with it, and these assertions did not change).
#[test]
fn the_search_frame_tells_the_region_cursor_from_none() {
    let mut rt = search_stop();
    let on_search = rt.pixels();
    let mut counts = Vec::new();
    for (label, region, cursor) in [
        ("focused_region = None", None, None),
        (
            "None, cursor left where it was",
            None,
            rt.app.region_cursor.clone(),
        ),
        (
            "a region outside the Dashboard's four",
            Some(Region::WelcomeActions),
            None,
        ),
    ] {
        rt.app.focused_region = region;
        rt.app.region_cursor = cursor;
        assert!(
            rt.search_has_native_focus(),
            "{label}: native focus is untouched"
        );
        let other = rt.pixels();
        let n = differing_pixels(&on_search, &other);
        counts.push((label, n));
        assert!(
            n > 100,
            "{label}: the frame with the region cursor on the search field must differ from the \
             one without it (D-98); only {n} pixels do"
        );
    }
    println!("search frame, cursor on vs off, differing pixels: {counts:?}");
    // Two frames that both lack the cursor are still identical: the field draws nothing
    // else for "a region outside the Dashboard" than for "none".
    rt.app.focused_region = None;
    let none = rt.pixels();
    rt.app.focused_region = Some(Region::WelcomeActions);
    let elsewhere = rt.pixels();
    assert_eq!(differing_pixels(&none, &elsewhere), 0);
}

#[test]
fn the_cursor_is_visible_on_the_search_field_even_when_native_focus_has_gone() {
    // The state D-98 was about, reached the way the product reaches it: a click on empty
    // space. The region cursor is on the field, the ring is gone, and the frame says so.
    let mut rt = search_stop();
    rt.mouse_press_release(EMPTY_SPACE, EMPTY_SPACE);
    assert_eq!(rt.app.focused_region, Some(Region::DashboardSearch));
    assert!(!rt.search_has_native_focus());
    let cursor_without_focus = rt.pixels();
    rt.app.focused_region = None;
    let nothing = rt.pixels();
    let n = differing_pixels(&cursor_without_focus, &nothing);
    println!("search frame, cursor on without native focus vs none: {n} pixels");
    assert!(
        n > 100,
        "with native focus gone the frame must still show the region cursor ({n} pixels differ)"
    );
}

#[test]
fn nothing_moves_when_the_cursor_arrives_on_the_search_field() {
    // No wrapper, no padding, no layout change: the field's own bounds are the same
    // with the cursor on and off (and a border is drawn inside them).
    let mut rt = search_stop();
    let on = rt.search_bounds();
    rt.app.focused_region = None;
    let off = rt.search_bounds();
    assert_eq!(on, off, "the search field moved when the cursor arrived");
}

#[test]
fn the_search_field_still_fills_the_page_inside_its_ring_gap() {
    // Task 113: the wrapper has `Length::Fill`; one that shrank would silently stop the
    // field filling the page, and bounds-equality between the two states would not see
    // it. Before the wrapper the field was 24 px in from each side (the page padding,
    // `space::S6`) and 1232 px wide in the 1280 px window; now the ring's gap
    // (`space::S1`) is inside that, on every side, in both states.
    let mut rt = search_stop();
    let gap = crate::theme::space::S1;
    let page = crate::theme::space::S6;
    for (label, region) in [
        ("cursor on", Some(Region::DashboardSearch)),
        ("cursor off", None),
    ] {
        rt.app.focused_region = region;
        let b = rt.search_bounds();
        assert_eq!(b.x, page + gap, "{label}: the field's left edge");
        assert_eq!(
            b.width,
            WINDOW.width - 2.0 * (page + gap),
            "{label}: the field fills the page inside the ring's gap"
        );
    }
}

#[test]
fn the_ring_s_gap_is_not_part_of_the_regions_hit_area() {
    // `mouse_area` is innermost: this task changed what is drawn, not what is clickable.
    let mut rt = at_dashboard(Entry::RigKeys, true, Some("\t"));
    rt.tap(Named::Tab);
    assert_eq!(rt.app.focused_region, Some(Region::DashboardCreate));
    let field = rt.search_bounds();
    let in_the_gap = iced::Point::new(field.x - crate::theme::space::S1 / 2.0, field.center_y());
    rt.mouse_press_release(in_the_gap, in_the_gap);
    assert_eq!(
        rt.app.focused_region,
        Some(Region::DashboardCreate),
        "a click in the 4 px gap beside the field entered the search region"
    );
    assert!(!rt.search_has_native_focus());
}

// ── Task 103 (D-96): the keystroke the application RECEIVED ───────────────
//
// D-96 was never a model that wanders. Under load a Tab stayed down past the
// compositor's repeat delay (`repeat_info(25, 600)`), winit synthesised repeats on
// a client-side timer (they never appear on the wire), iced carried `repeat`
// through, and `global_key_message_on` passes a repeated Tab straight to
// `TabPressed` (Enter filters `repeat`; Tab deliberately does not, task 089).
// So ONE keystroke moved the cursor 1 + r stops. These tests are the signature of
// that, NOT a defect in `update`, which does exactly what it is told, r + 1 times.
// Whether Tab should filter `repeat` is a product question and is not asked here.
// If the design authority decides it should, the first two tests below are the ones
// that then go red, and they are to be INVERTED (a held Tab moves one stop), not
// deleted: they are the record of what the application did on the day.

/// Stops from `from` after `moves` forward moves.
fn stop_after(from: usize, moves: usize) -> Region {
    STOPS[(from + moves) % 4]
}

/// A Dashboard with the region cursor on `STOPS[at]`.
fn on_stop(at: usize) -> Runtime {
    let mut rt = at_dashboard(Entry::RigKeys, true, Some("\t"));
    for _ in 0..=at {
        rt.tap(Named::Tab);
    }
    assert_eq!(rt.app.focused_region, Some(STOPS[at]), "setup");
    rt
}

#[test]
fn a_tab_held_past_the_repeat_delay_from_search_lands_on_create_and_from_pins_on_workspaces() {
    // The two recorded signatures, the ones that started this: 653 ms is two
    // repeats (three moves). Search (1) + 3 = Create; Pins (3) + 3 = Workspaces.
    for (from, to) in [
        (1, Region::DashboardCreate),
        (3, Region::DashboardWorkspaces),
    ] {
        let mut rt = on_stop(from);
        rt.tap_held(Named::Tab, 2, false);
        assert_eq!(
            rt.app.focused_region,
            Some(to),
            "one Tab with two repeats from {:?} (three moves)",
            STOPS[from]
        );
    }
}

#[test]
fn a_tab_that_repeats_r_times_moves_the_cursor_r_plus_one_stops_from_every_stop() {
    // 0..=12 repeats: 2 and 10 are the recorded ones (+3 mod 4); 3 and 11 would not
    // have been visible as a move of 3, which is why the fit is not a free parameter.
    for (from, stop) in STOPS.iter().enumerate() {
        for repeats in 0..=12 {
            let mut rt = on_stop(from);
            rt.tap_held(Named::Tab, repeats, false);
            assert_eq!(
                rt.app.focused_region,
                Some(stop_after(from, repeats + 1)),
                "from {:?}, {repeats} repeats",
                stop
            );
        }
    }
}

#[test]
fn shift_tab_from_each_stop_lands_one_step_back() {
    // Correct behaviour, pinned so that "-1 mod 4" is never again read as a
    // phantom Shift+Tab: a real Shift+Tab is one step back, and its repeats go
    // further back (r + 1 moves backwards).
    for from in 0..4 {
        let mut rt = on_stop(from);
        rt.tap_held(Named::Tab, 0, true);
        assert_eq!(
            rt.app.focused_region,
            Some(STOPS[(from + 3) % 4]),
            "Shift+Tab from {:?}",
            STOPS[from]
        );
        let mut rt = on_stop(from);
        rt.tap_held(Named::Tab, 2, true);
        assert_eq!(
            rt.app.focused_region,
            Some(STOPS[(from + 4 - 3) % 4]),
            "Shift+Tab held to two repeats from {:?}",
            STOPS[from]
        );
    }
}

/// How many repeated presses winit synthesises for a key held `hold_ms` when the
/// compositor advertised `repeat_info(rate, delay_ms)` (the same arithmetic as
/// `key-stress.py repeats`, which the rig gates on). winit arms a timer for the
/// delay on the press, then reschedules it `1_000_000 / rate` microseconds after
/// each firing; `rate == 0` is `RepeatInfo::Disable` and arms nothing. This is the
/// IDEAL count: each repeat is rescheduled from when its callback ran, so drift
/// only ever costs repeats.
fn repeated_presses(hold_ms: f64, rate: u32, delay_ms: f64) -> usize {
    if rate == 0 || hold_ms < delay_ms {
        return 0;
    }
    let gap_ms = f64::from(1_000_000 / rate) / 1000.0;
    ((hold_ms - delay_ms) / gap_ms).floor() as usize + 1
}

#[test]
fn the_holds_recorded_in_task_097s_run_cross_the_repeat_delay_exactly_when_the_tab_misbehaved() {
    // Every Tab hold in the task 097 run, measured from the wire log
    // (`wl_keyboard#19.key` press -> release; `repeat_info(25, 600)`). The two
    // longest CLEAN holds bracket the threshold from below; the five anomalies
    // are the five holds above it. (hold ms, ideal repeats, the cursor moved by
    // 1 + repeats; the anomaly rows all moved -1 = +3 mod 4.)
    const RATE: u32 = 25;
    const DELAY: f64 = 600.0;
    let clean = [297.96, 557.89, 582.87];
    let anomalous = [652.6, 997.3, 998.0, 999.5, 1000.1];
    for hold in clean {
        assert_eq!(
            repeated_presses(hold, RATE, DELAY),
            0,
            "a {hold} ms hold is under the delay and was clean"
        );
    }
    for hold in anomalous {
        assert!(
            repeated_presses(hold, RATE, DELAY) > 0,
            "a {hold} ms hold crosses the delay and was an anomaly"
        );
    }
    // The fit: 1 + repeats == 3 (mod 4), i.e. repeats == 2 (mod 4).
    for (hold, ideal) in [(652.6, 2), (997.3, 10), (998.0, 10), (999.5, 10)] {
        let repeats = repeated_presses(hold, RATE, DELAY);
        assert_eq!(repeats, ideal, "{hold} ms");
        assert_eq!((1 + repeats) % 4, 3, "{hold} ms moved the cursor +3 mod 4");
    }
    // The one loose row, said as what it is: 1000.1 ms is 11 IDEAL repeats (12
    // moves, which would show no change at all), but the anomaly moved +3, i.e.
    // 10 repeats. winit reschedules each repeat from when its callback ran, so the
    // eleventh lands later than ideal and, at this boundary, past the release.
    // The ideal count is an upper bound.
    let ideal = repeated_presses(1000.1, RATE, DELAY);
    assert_eq!(ideal, 11);
    // These two are computed from the implementation's own answer, so a wrong helper
    // fails them: the ideal count predicts no visible move (12 moves = 0 mod 4), and
    // the anomaly that was recorded (+3) is one repeat fewer than ideal.
    assert_eq!((1 + ideal) % 4, 0, "ideal says no visible move");
    assert_eq!(
        (1 + ideal - 1) % 4,
        3,
        "observed: one repeat fewer than ideal"
    );
    // Boundary convention (unmeasurable: a release at exactly the delay is a
    // race): a hold of exactly the delay has had its first repeat.
    assert_eq!(repeated_presses(600.0, RATE, DELAY), 1);
    // Disabled repeat arms nothing, however long the hold.
    assert_eq!(repeated_presses(5_000.0, 0, DELAY), 0);
}

// ── Task 112 (D-98): can the two disagree in the product? ─────────────────────
//
// D-98 rests on native widget focus and `focused_region` being able to disagree.
// `focus_release_decision` keeps them in step on every REGION transition; the
// question is whether the pointer can move one without the other. Established
// here, on the real widget tree with real pointer events, before anything was
// changed (task 112's first deliverable is this answer, not a patch):
//
// * iced's `text_input` sets `is_focused = None` on ANY left press that is not over
//   it (`iced_widget::text_input`, the `ButtonPressed` arm), and publishes nothing.
//   A click on empty space produces no message at all, so `focused_region` stays.
// * `mouse_area` publishes `on_release` only while the pointer is over it. A press
//   inside the field and a release outside it focuses the field and publishes no
//   `RegionClicked`.

/// A point on the Dashboard that no widget occupies: the bottom-right of the window.
const EMPTY_SPACE: iced::Point = iced::Point::new(1270.0, 715.0);

#[test]
fn a_click_on_empty_space_leaves_the_region_cursor_on_search_and_takes_native_focus_away() {
    let mut rt = search_stop();
    let ringed = rt.pixels();
    rt.mouse_press_release(EMPTY_SPACE, EMPTY_SPACE);
    assert_eq!(
        rt.app.focused_region,
        Some(Region::DashboardSearch),
        "a click on nothing publishes no RegionClicked, so the region cursor does not move"
    );
    assert!(
        !rt.search_has_native_focus(),
        "...but the field lost native focus (iced releases it on any press outside the field)"
    );
    let after = rt.pixels();
    assert!(
        differing_pixels(&ringed, &after) > 100,
        "the ring went with the focus"
    );
}

#[test]
fn a_press_in_the_field_released_outside_it_leaves_native_focus_with_the_region_cursor_elsewhere() {
    let mut rt = at_dashboard(Entry::RigKeys, true, Some("\t"));
    rt.tap(Named::Tab);
    assert_eq!(rt.app.focused_region, Some(Region::DashboardCreate));
    let field = rt.search_bounds().center();
    rt.mouse_press_release(field, EMPTY_SPACE);
    assert!(
        rt.search_has_native_focus(),
        "the press landed on the field and focused it"
    );
    assert_eq!(
        rt.app.focused_region,
        Some(Region::DashboardCreate),
        "the release was outside the mouse area, so no RegionClicked entered the search region"
    );
}

#[test]
fn a_click_on_the_field_itself_keeps_the_two_together() {
    // The control: the ordinary path still works, so the two tests above are about
    // the pointer leaving the field, not about the harness's pointer being broken.
    let mut rt = at_dashboard(Entry::RigKeys, true, Some("\t"));
    rt.tap(Named::Tab);
    let field = rt.search_bounds().center();
    rt.mouse_press_release(field, field);
    assert!(rt.search_has_native_focus());
    assert_eq!(rt.app.focused_region, Some(Region::DashboardSearch));
}
