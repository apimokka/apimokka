//! MK-029 / MK-042 — Trace screen (S-11) + Match detail panel (S-12).
//!
//! MK-042 completes the screen:
//! - Live filter on url_path, method, and outcome label.
//! - Outcome-aware detail panel (Matched / Fallback / Miss / Error).
//! - Dropped-count warning.

use apimokka_i18n::Key;
use apimokka_model::{MatchTraceEvent, TraceOutcome};
use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Padding};

use crate::app::App;
use crate::message::Message;
use crate::regions::{Cursor, Region, filtered_trace_events};
use crate::theme::{self, size, space};
use crate::widgets;

/// Task 030 §4/§5: the `Id` `App::update_and_dispatch` focuses when
/// `TraceFilter` becomes the focused region, and unfocuses when it stops
/// being one (via `Region::focus_id`).
pub const FILTER_INPUT_ID: &str = "mk023-trace-filter";

/// Task 032 (D-20): the `Id`s `App::update_and_dispatch` scrolls when the
/// event list's or the match-detail panel's keyboard cursor moves — same
/// D-5 approximation the sidebar/Dashboard/palette scrollables already use.
pub const EVENTS_SCROLLABLE_ID: &str = "mk023-trace-events";
pub const DETAIL_SCROLLABLE_ID: &str = "mk023-trace-detail";

/// Task 120 (D-79): the note strip's own background, so a test reads the edge it
/// means from `bounds()` instead of guessing which of several nested containers
/// (the strip's, its column's, the inset wrapper's) is the painted one. Only one
/// note is ever on screen (`the_two_notes_are_never_on_screen_together`).
pub const NOTE_ID: &str = "mk120-trace-note";

pub fn view(app: &App) -> Element<'_, Message> {
    let events = filtered_trace_events(app);
    let event_list = event_stream(app, &events);
    let detail = match_detail(app);
    row![event_list, detail].height(Length::Fill).into()
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// `cursor_style`'s border is drawn at the wrapping container's own bounds;
/// without a gap an opaque sibling (a button's own background, a selected
/// card's fill) paints over it — the fix task 028 §6 found, reused here.
const CURSOR_GAP: f32 = space::S1;

/// The event list's own horizontal padding.
const LIST_INSET: f32 = space::S4;

/// Where a card's **background** starts (D-79, task 120): the list's padding plus
/// the cursor gap each row is wrapped in. A note about the list is drawn between
/// the same two edges as the cards, so it is derived from the two constants that
/// make the card's edge and from nothing typed. (The task's arithmetic said
/// `LIST_INSET` alone; the frames' 24 px and 19 px are 20 and 16 logical at scale
/// 1.2, and the gap is the 4 the arithmetic left out.)
const CARD_EDGE: f32 = LIST_INSET + CURSOR_GAP;

fn cursor_wrap<'a>(has_cursor: bool, el: Element<'a, Message>) -> Element<'a, Message> {
    container(el)
        .padding(CURSOR_GAP)
        .style(if has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        })
        .into()
}

// ── Event stream ──────────────────────────────────────────────────────────────

/// The note above the list (D-79, task 120). Both notes are this one shape, so
/// a change to one cannot leave the pair inconsistent: the background spans the
/// cards' own edges (`CARD_EDGE` on both sides), and the text sits where the
/// cards' text sits, `space::S4` inside it.
fn strip<'a>(content: Element<'a, Message>) -> Element<'a, Message> {
    container(
        container(content)
            .id(NOTE_ID)
            .padding(Padding::from([space::S2, space::S4]))
            .width(Length::Fill)
            .style(theme::strip_style),
    )
    .padding(Padding::from([0.0, CARD_EDGE]))
    .width(Length::Fill)
    .into()
}

/// Task 077 (D-69): Pause is disabled — present, not hidden — while recording
/// is off, because it would pause a stream the screen has just said is not
/// running. The strip under the filter bar says why. Built so the `on_press`
/// stays a literal call the control census counts.
fn pause_button(app: &App) -> Element<'_, Message> {
    let caption = if app.trace_is_paused() {
        app.t(Key::TraceResume)
    } else {
        app.t(Key::TracePause)
    };
    // D-80 (task 120): the caption flips between Pause and Resume, which are not
    // the same width in either locale, and the filter field beside the button
    // fills what it leaves. The button is as wide as the wider of the two.
    let other = if app.trace_is_paused() {
        app.t(Key::TracePause)
    } else {
        app.t(Key::TraceResume)
    };
    let pause = button(widgets::reserve_width(
        text(caption).size(size::BODY),
        text(other).size(size::BODY),
    ))
    .padding(Padding::from([space::S2, space::S3]));
    if app.trace_pause_available() {
        pause.on_press(Message::TracePauseToggle).into()
    } else {
        pause.into()
    }
}

fn event_stream<'a>(app: &'a App, events: &[&'a MatchTraceEvent]) -> Element<'a, Message> {
    let filter_bar = container(
        row![
            // D-18 (task 032): `on_release`, same reasoning as
            // `dashboard.rs`'s search field.
            mouse_area(
                text_input(app.t(Key::TraceFilterPath), &app.trace_filter)
                    .id(FILTER_INPUT_ID)
                    .on_input(Message::TraceFilterChanged)
                    .style(theme::text_input_style)
                    .size(size::BODY)
                    .padding(Padding::from([space::S2, space::S3]))
                    .width(Length::Fill),
            )
            .on_release(Message::RegionClicked(Region::TraceFilter)),
            Space::new().width(space::S2),
            cursor_wrap(
                app.focused_region == Some(Region::TracePause),
                pause_button(app),
            ),
            cursor_wrap(
                app.focused_region == Some(Region::TraceClear),
                button(text(app.t(Key::TraceClear)).size(size::BODY))
                    .on_press(Message::TraceClear)
                    .padding(Padding::from([space::S2, space::S3]))
                    .into(),
            ),
        ]
        .spacing(space::S2)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([space::S3, space::S4]));

    let recording_off = app.trace_recording_off();
    let rows: Vec<Element<Message>> = if events.is_empty() {
        // Task 076 (D-62): with recording off, "trigger your app or curl the
        // server" would be advice to make a request that is not recorded.
        vec![widgets::empty_state(app.t(if recording_off {
            Key::TraceRecordingOffEmpty
        } else {
            Key::TraceEmptyMessage
        }))]
    } else {
        events
            .iter()
            .rev()
            .map(|ev| {
                let sel = app.selected_trace == Some(ev.event_id);
                let eid = ev.event_id;
                let has_cursor = app.focused_region == Some(Region::TraceEvents)
                    && app.region_cursor == Some(Cursor::TraceEvent(eid));
                let style: fn(&iced::Theme) -> iced::widget::container::Style = if sel {
                    theme::card_selected_style
                } else {
                    theme::card_style
                };

                let row_el = button(
                    container(
                        row![
                            text(ev.outcome.glyph()).size(size::BODY),
                            column![
                                row![
                                    text(ev.request.method.as_str()).size(size::BODY),
                                    text(ev.request.url_path.as_str())
                                        .size(size::BODY)
                                        .width(Length::Fill),
                                ]
                                .spacing(space::S2),
                                row![
                                    text(ev.time.as_str())
                                        .size(size::CAPTION)
                                        .color(theme::muted(&app.theme())),
                                    Space::new().width(Length::Fill),
                                    text(format!("{}ms", ev.duration_ms))
                                        .size(size::CAPTION)
                                        .color(theme::muted(&app.theme())),
                                ],
                            ]
                            .spacing(space::S1)
                            .width(Length::Fill),
                        ]
                        .spacing(space::S3)
                        .align_y(Alignment::Center),
                    )
                    .padding(Padding::from([space::S3, space::S4]))
                    .style(style)
                    .width(Length::Fill),
                )
                .on_press(Message::SelectTraceEvent(eid))
                .padding(0)
                .style(theme::naked)
                .width(Length::Fill);

                cursor_wrap(has_cursor, row_el.into())
            })
            .collect()
    };

    let mut stream = column![
        container(text(app.t(Key::TraceTitle)).size(size::TITLE),)
            .padding(Padding::from([space::S4, space::S4])),
        filter_bar,
        widgets::divider(),
    ]
    .width(Length::Fill);
    // Task 076 (D-62): the events stay listed, and this strip is what stops
    // history reading as a live feed. When there are none, the empty state
    // above already names the cause, so the strip would only repeat it.
    if recording_off && !events.is_empty() {
        // Task 077 (D-69): the clause under the note is why Pause is disabled.
        stream = stream.push(strip(
            column![
                text(app.t(Key::TraceRecordingOffNote))
                    .size(size::BODY_SMALL)
                    .line_height(theme::line_height::body_small()),
                text(app.t(Key::TracePauseUnavailable))
                    .size(size::BODY_SMALL)
                    .line_height(theme::line_height::body_small()),
            ]
            .spacing(space::S1)
            .into(),
        ));
    }
    // Task 077 (D-69): Pause pressed with recording on. Nothing arrives to be
    // held back, so the caption flipping to Resume must not stand alone as a
    // claim; this says what the press did. Same strip, same shape.
    if app.trace_is_paused() {
        stream = stream.push(strip(
            text(app.t(Key::TracePausedNote))
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .into(),
        ));
    }
    stream
        .push(
            scrollable(
                column(rows)
                    .spacing(space::S2)
                    .padding(Padding::from([space::S2, LIST_INSET])),
            )
            .id(EVENTS_SCROLLABLE_ID)
            .height(Length::Fill),
        )
        .into()
}

// ── Match detail panel ────────────────────────────────────────────────────────

fn match_detail(app: &App) -> Element<'_, Message> {
    let empty = || {
        container(widgets::empty_state(app.t(Key::DetailTitle)))
            .width(Length::Fixed(380.0))
            .height(Length::Fill)
            .style(theme::panel_style)
            .into()
    };

    let Some(eid) = app.selected_trace else {
        return empty();
    };
    let Some(ev) = app.trace.iter().find(|e| e.event_id == eid) else {
        return empty();
    };

    let mut col = column![
        text(app.t(Key::DetailTitle)).size(size::SECTION),
        widgets::divider(),
        // ── Request summary ──────────────────────────────────────────────
        text(app.t(Key::DetailRequest)).size(size::BODY_STRONG),
        text(format!("{} {}", ev.request.method, ev.request.url_path)).size(size::BODY),
    ]
    .spacing(space::S2)
    .padding(Padding::from([space::S4, space::S4]));

    for (k, v) in &ev.request.headers {
        col = col.push(
            text(format!("{k}: {v}"))
                .size(size::CAPTION)
                .color(theme::muted(&app.theme())),
        );
    }
    if let Some(body) = &ev.request.body_preview {
        col = col.push(
            text(body.as_str())
                .size(size::CAPTION)
                .font(iced::Font::MONOSPACE),
        );
    }

    // ── Outcome — variant-specific content ──────────────────────────────
    col = col.push(widgets::divider());
    col = col.push(text(app.t(Key::DetailOutcome)).size(size::BODY_STRONG));

    match &ev.outcome {
        TraceOutcome::Matched {
            rule_set_index,
            rule_index,
        } => {
            col = outcome_matched(app, col, *rule_set_index, *rule_index);
        }
        TraceOutcome::Fallback { file_path, status } => {
            col = outcome_fallback(app, col, file_path, status);
        }
        TraceOutcome::Miss { status } => {
            col = outcome_miss(app, col, status, &ev.request.url_path);
        }
        TraceOutcome::Error { kind, message } => {
            col = outcome_error(app, col, kind, message);
        }
    }

    // ── Dropped-count warning ────────────────────────────────────────────
    if ev.dropped_count > 0 {
        col = col.push(widgets::divider());
        col = col.push(
            container(
                text(format!(
                    "{} {}",
                    ev.dropped_count,
                    app.t(Key::DetailDroppedWarning)
                ))
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small()),
            )
            .padding(Padding::from([space::S2, space::S3]))
            .style(theme::banner_style)
            .width(Length::Fill),
        );
    }

    // ── Actions ──────────────────────────────────────────────────────────
    col = col.push(widgets::divider());
    col = col.push(cursor_wrap(
        app.focused_region == Some(Region::TraceReplay),
        widgets::secondary_btn(
            app.t(Key::BtnReplayAsTestInput),
            Message::ReplayAsTestInput(eid),
        ),
    ));

    container(
        scrollable(col)
            .id(DETAIL_SCROLLABLE_ID)
            .height(Length::Fill),
    )
    .width(Length::Fixed(380.0))
    .height(Length::Fill)
    .style(theme::panel_style)
    .into()
}

// ── Outcome variant renderers ─────────────────────────────────────────────────

fn outcome_matched<'a>(
    app: &'a App,
    mut col: iced::widget::Column<'a, Message>,
    rs_idx: usize,
    rule_idx: usize,
) -> iced::widget::Column<'a, Message> {
    col = col.push(text(format!("{} ✓", app.t(Key::TraceMatchedLabel))).size(size::BODY));

    if let Some(snap) = &app.snapshot
        && let Some(rs) = snap.rule_sets.get(rs_idx)
    {
        let rs_name = rs.file.path.rsplit('/').next().unwrap_or(&rs.file.path);
        col = col.push(widgets::field_row(
            app.t(Key::DetailMatchedRuleSet),
            rs_name,
        ));

        if let Some(rule) = rs.rules.get(rule_idx) {
            let rule_summary = rule.summary();
            col = col.push(
                row![
                    text(app.t(Key::DetailMatchedRule))
                        .size(size::CAPTION)
                        .color(theme::muted(&app.theme()))
                        .width(Length::Fixed(100.0)),
                    text(rule_summary).size(size::CAPTION).width(Length::Fill),
                ]
                .spacing(space::S2)
                .align_y(Alignment::Center),
            );
            let rule_id = rule.id;
            col = col.push(cursor_wrap(
                app.focused_region == Some(Region::TraceOutcomeAction),
                button(text(app.t(Key::DetailJumpToRule)).size(size::BODY))
                    .on_press(Message::JumpToRule(rule_id))
                    .padding(Padding::from([space::S2, space::S3]))
                    .into(),
            ));
        }
    }
    col
}

fn outcome_fallback<'a>(
    app: &'a App,
    mut col: iced::widget::Column<'a, Message>,
    file_path: &'a str,
    status: &'a str,
) -> iced::widget::Column<'a, Message> {
    col = col.push(text(format!("{} ↩", app.t(Key::TraceFallbackLabel))).size(size::BODY));
    col = col.push(widgets::field_row(
        app.t(Key::DetailFallbackFile),
        file_path,
    ));
    col = col.push(widgets::field_row(app.t(Key::DetailFallbackStatus), status));
    col = col.push(
        text(app.t(Key::DetailFallbackExplanation))
            .size(size::BODY_SMALL)
            .line_height(theme::line_height::body_small())
            .color(theme::muted(&app.theme())),
    );

    let path_owned = file_path.to_string();
    col = col.push(cursor_wrap(
        app.focused_region == Some(Region::TraceOutcomeAction),
        button(text(app.t(Key::DetailJumpToFile)).size(size::BODY))
            .on_press(Message::JumpToFile(path_owned))
            .padding(Padding::from([space::S2, space::S3]))
            .into(),
    ));
    col
}

fn outcome_miss<'a>(
    app: &'a App,
    mut col: iced::widget::Column<'a, Message>,
    status: &'a str,
    url_path: &'a str,
) -> iced::widget::Column<'a, Message> {
    col = col.push(text(format!("{} ◯", app.t(Key::TraceMissLabel))).size(size::BODY));
    col = col.push(widgets::field_row(app.t(Key::DetailMissStatus), status));
    col = col.push(
        text(app.t(Key::DetailMissExplanation))
            .size(size::BODY_SMALL)
            .line_height(theme::line_height::body_small())
            .color(theme::muted(&app.theme())),
    );
    // CTA: create a rule pre-populated with this URL path.
    let path_for_rule = url_path.to_string();
    col = col.push(cursor_wrap(
        app.focused_region == Some(Region::TraceOutcomeAction),
        button(text(app.t(Key::DetailMissCreateCta)).size(size::BODY))
            .on_press(Message::AddRuleForPath(path_for_rule))
            .padding(Padding::from([space::S2, space::S3]))
            .into(),
    ));
    col
}

fn outcome_error<'a>(
    app: &'a App,
    mut col: iced::widget::Column<'a, Message>,
    kind: &'a str,
    message: &'a str,
) -> iced::widget::Column<'a, Message> {
    col = col.push(text(format!("{} !", app.t(Key::TraceErrorLabel))).size(size::BODY));
    col = col.push(widgets::field_row(app.t(Key::DetailErrorKind), kind));
    col = col.push(
        text(app.t(Key::DetailErrorMessage))
            .size(size::LABEL)
            .color(theme::muted(&app.theme())),
    );
    col = col.push(
        text(message)
            .size(size::CAPTION)
            .font(iced::Font::MONOSPACE)
            .color(theme::muted(&app.theme())),
    );
    col
}
