//! Rule editor — WHEN / RESPOND columns and their card builders.
//!
//! Boundary decision: single-responsibility — `rule_editor()` plus its nine
//! card-builder helpers, all exclusively used within this file (confirmed
//! crate-wide), are one screen's construction vocabulary. Deferred to this
//! step by slice 4's review.

use super::trace_activity::trace_activity_section;
use crate::app::{App, PerRuleNumber, RuleMatchDraftField, UnappliedField};
use crate::message::Message;
use crate::regions::{Cursor, EditorField, Region, editor_text_field_id};
use crate::theme::{self, pad, size, space};
use crate::widgets;
use apimokka_i18n::Key;
use apimokka_model::{BodyOp, HeaderOp, UrlPathOp, respond::RespondMode, settings::Strategy};
use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Alignment, Color, Element, Length, Padding};

/// `cursor_style`'s border is drawn at the wrapping container's own bounds;
/// without a gap an opaque sibling paints over it — the fix task 028 §6
/// found, reused here for the editor's one-item regions and each item of
/// its two multi-item groups (`Method`, `RespondMode`).
fn cursor_wrap<'a>(
    app: &App,
    field: EditorField,
    el: Element<'a, Message>,
) -> Element<'a, Message> {
    let has_cursor = app.focused_region == Some(Region::Editor(field))
        && app.region_cursor == Some(Cursor::Index(0));
    container(el)
        .padding(space::S1)
        .style(if has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        })
        .into()
}

/// Same as `cursor_wrap`, for one item of a multi-item group (`Method`,
/// `RespondMode`) at position `index` within it.
fn cursor_wrap_group<'a>(
    app: &App,
    field: EditorField,
    index: usize,
    el: Element<'a, Message>,
) -> Element<'a, Message> {
    let has_cursor = app.focused_region == Some(Region::Editor(field))
        && app.region_cursor == Some(Cursor::Index(index));
    container(el)
        .padding(space::S1)
        .style(if has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        })
        .into()
}

/// D-18 (task 032): a click on a text-field region's own widget enters that
/// region. `on_release`, not `on_press` — see `Message::RegionClicked`'s own
/// doc comment for why `on_press` would not fire on a click landing on the
/// field itself. None of this editor's text fields use `cursor_wrap` **yet**,
/// so this wraps the bare widget directly — D-101, the open half of *one
/// meaning, one device*. Until task 113 this comment justified that by the
/// field's native focus ring being its own cursor indicator, *"same as
/// `DashboardSearch`"*; both halves are **false** — focus and `focused_region`
/// can disagree (D-98), and the Dashboard search now draws the region cursor
/// as the ring (`theme::cursor_style`). These eleven fields wait for M6's
/// capture pass, because `04-editor` is one of the six baseline frames.
fn click_focus<'a>(
    field: EditorField,
    el: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    mouse_area(el)
        .on_release(Message::RegionClicked(Region::Editor(field)))
        .into()
}

pub(super) fn rule_editor<'a>(
    app: &'a App,
    rule: &'a apimokka_model::snapshot::RuleView,
    p: &'a apimokka_model::RulePayload,
) -> Element<'a, Message> {
    let t = |k| app.t(k);
    let rule_id = rule.id;
    let response_delay = app
        .snapshot
        .as_ref()
        .and_then(|session| session.rule_draft(rule_id))
        .map(|draft| draft.response_delay.as_str());
    let weight_text = app
        .snapshot
        .as_ref()
        .and_then(|session| session.rule_draft(rule_id))
        .and_then(|draft| draft.weight_text.as_deref());
    let priority_text = app
        .snapshot
        .as_ref()
        .and_then(|session| session.rule_draft(rule_id))
        .and_then(|draft| draft.priority_text.as_deref());
    let rule_prototype = app
        .snapshot
        .as_ref()
        .and_then(|session| session.prototype.rule_extras.get(&rule_id));

    // MK-043: active strategy drives conditional per-rule field visibility.
    let active_strategy = app
        .snapshot
        .as_ref()
        .map(|s| s.root_settings.strategy)
        .unwrap_or(Strategy::FirstMatch);

    // ── Validation issues strip ────────────────────────────────────────────
    // Shown above the action header when the rule has issues. Uses the
    // non-empty validation.issues from the mock data (e.g. missing weight).
    let validation_strip: Option<Element<Message>> = if !rule.validation.issues.is_empty() {
        let msgs: Vec<Element<Message>> = rule
            .validation
            .issues
            .iter()
            .map(|issue| {
                row![
                    // D-21 round 2 (task 036, F1b): was a hard-coded orange
                    // (0.85, 0.45, 0.0) — never measured against any fill,
                    // let alone this container's `banner_style`. Dropped so
                    // it inherits the container's `text_color` (`banner_text`,
                    // guaranteed against the `warning` fill) the same way
                    // the message text below already does.
                    text("⚠").size(size::LABEL),
                    // RFC MK-059 decision 4: a validation message is
                    // arbitrary-length explanatory prose, same as the
                    // bottom drawer's diagnostic list.
                    text(issue.message.as_str())
                        .size(size::BODY_SMALL)
                        .line_height(theme::line_height::body_small()),
                ]
                .spacing(space::S2)
                .into()
            })
            .collect();
        Some(
            container(
                column![
                    // D-21 round 2 (task 036, F1b): was `theme::muted`,
                    // guaranteed only against the three neutral surfaces —
                    // exactly the reasoning round 1 used to move the
                    // banner's own detail text *off* this fill. Dropped
                    // for the same reason: it now inherits `banner_style`'s
                    // `text_color`, the one role this fill guarantees.
                    text(t(Key::RuleEditorValidationWarning)).size(size::LABEL),
                    column(msgs).spacing(space::S1),
                ]
                .spacing(space::S1),
            )
            .padding(Padding::from([space::S2, space::S5]))
            .width(Length::Fill)
            .style(theme::banner_style)
            .into(),
        )
    } else {
        None
    };

    // ── Rule action header (ABOVE WHEN/RESPOND) ───────────────────────────
    // Test rule is the primary action. It is gated when the rule has no match
    // criteria at all — and the reason is shown rather than a dead button.
    let has_when = !p.url_path.is_empty()
        || !p.method.is_empty()
        || !p.headers.is_empty()
        || !p.body.is_empty();
    let test_ready = if has_when {
        Some(Message::TestRuleOpen)
    } else {
        None
    };

    let action_header = container(
        row![
            text(rule.summary()).size(size::BODY).width(Length::Fill),
            // Test rule — primary; disabled with a reason when WHEN is empty.
            cursor_wrap(
                app,
                EditorField::TestRule,
                widgets::action_with_reason(
                    &app.theme(),
                    t(Key::TestRuleTitle),
                    test_ready,
                    t(Key::DisabledNeedUrlPath),
                ),
            ),
            cursor_wrap(
                app,
                EditorField::Duplicate,
                button(text(t(Key::BtnDuplicate)).size(size::LABEL))
                    .on_press(Message::DuplicateRule(rule_id))
                    .padding(Padding::from(pad::BUTTON))
                    .style(iced::widget::button::text)
                    .into(),
            ),
            cursor_wrap(
                app,
                EditorField::MoveUp,
                button(text("▲").size(size::LABEL))
                    .on_press(Message::MoveRuleUp(rule_id))
                    .padding(Padding::from(pad::BUTTON))
                    .style(iced::widget::button::text)
                    .into(),
            ),
            cursor_wrap(
                app,
                EditorField::MoveDown,
                button(text("▼").size(size::LABEL))
                    .on_press(Message::MoveRuleDown(rule_id))
                    .padding(Padding::from(pad::BUTTON))
                    .style(iced::widget::button::text)
                    .into(),
            ),
            cursor_wrap(
                app,
                EditorField::Delete,
                widgets::danger_btn(t(Key::BtnDelete), Message::DeleteRule(rule_id)),
            ),
        ]
        .spacing(space::S2)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([space::S2, space::S5]))
    .width(Length::Fill)
    .style(theme::panel_style);

    // ── WHEN column (FillPortion 3 — more fields than RESPOND) ───────────
    // MK-041: In Guided mode, headers and body conditions start collapsed
    // behind a "More matching criteria" toggle to reduce initial visual load.
    // Expert mode shows all four cards directly (no change from v0.9.0).
    let when_col = {
        let mut cards: Vec<Element<Message>> = vec![
            section_head(t(Key::WhenLabel)),
            url_path_card(app, p),
            method_card(app, &p.method),
        ];

        if app.shows_scaffolding() {
            // Guided: show headers + body only when expanded.
            let header_count = p.headers.len();
            let body_count = p.body.len();
            let active_hidden = header_count + body_count;

            if app.rule_when_more {
                // Expanded: show both advanced cards then a "Fewer" toggle.
                cards.push(headers_card(app, p));
                cards.push(body_card(app, p));
                cards.push(cursor_wrap(
                    app,
                    EditorField::MoreWhenToggle,
                    button(
                        row![
                            text("▾")
                                .size(size::LABEL)
                                .color(theme::muted(&app.theme())),
                            text(t(Key::LayoutFewerWhen))
                                .size(size::LABEL)
                                .color(theme::muted(&app.theme())),
                        ]
                        .spacing(space::S2)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::ToggleRuleWhenMore)
                    .padding(Padding::from([space::S2, space::S3]))
                    .style(iced::widget::button::text)
                    .into(),
                ));
            } else {
                // Collapsed: show the "More" toggle + active-condition badge.
                let badge: Option<Element<Message>> = if active_hidden > 0 {
                    // Build a count string: "1 header · 2 body active"
                    let mut parts = Vec::new();
                    if header_count > 0 {
                        parts.push(format!("{} {}", header_count, t(Key::LayoutActiveHeader)));
                    }
                    if body_count > 0 {
                        parts.push(format!("{} {}", body_count, t(Key::LayoutActiveBody)));
                    }
                    let count_str = parts.join(" · ") + " active";
                    Some(
                        text(count_str)
                            .size(size::CAPTION)
                            .color(theme::muted(&app.theme()))
                            .into(),
                    )
                } else {
                    None
                };

                cards.push(
                    row![cursor_wrap(
                        app,
                        EditorField::MoreWhenToggle,
                        button(
                            row![
                                text("▸")
                                    .size(size::LABEL)
                                    .color(theme::muted(&app.theme())),
                                text(t(Key::LayoutMoreWhen))
                                    .size(size::LABEL)
                                    .color(theme::muted(&app.theme())),
                            ]
                            .spacing(space::S2)
                            .align_y(Alignment::Center),
                        )
                        .on_press(Message::ToggleRuleWhenMore)
                        .padding(Padding::from([space::S2, space::S3]))
                        .style(iced::widget::button::text)
                        .into(),
                    ),]
                    .extend(badge)
                    .spacing(space::S3)
                    .align_y(Alignment::Center)
                    .into(),
                );
            }
        } else {
            // Expert: always show all four cards.
            cards.push(headers_card(app, p));
            cards.push(body_card(app, p));
        }

        cards.push(Space::new().height(space::S4).into());

        container(
            scrollable(
                column(cards)
                    .spacing(space::S3)
                    .padding(Padding::from([space::S4, space::S3])),
            )
            .id(super::WHEN_SCROLLABLE_ID)
            .height(Length::Fill),
        )
        .width(Length::FillPortion(3))
        .height(Length::Fill)
    };

    // ── RESPOND column (FillPortion 2 — fewer fields) ─────────────────────
    // MK-043: when strategy is WeightedRandom or Priority, a per-rule numeric
    // field appears below the respond card. In Guided mode it follows the
    // rule_when_more toggle (advanced field, hidden by default).
    let per_rule_field: Option<Element<Message>> = if active_strategy.needs_per_rule_field()
        && (!app.shows_scaffolding() || app.rule_when_more)
    {
        // Build each variant directly so the compiler has unambiguous types.
        let (label_key, hint_key, field_el): (Key, Key, Element<Message>) = match active_strategy {
            Strategy::WeightedRandom => {
                let current = weight_text.map(str::to_owned).unwrap_or_else(|| {
                    rule_prototype
                        .and_then(|prototype| prototype.weight)
                        .map(|w| w.to_string())
                        .unwrap_or_default()
                });
                let inp = text_input("", &current)
                    .id(editor_text_field_id(EditorField::PerRuleField).unwrap())
                    .on_input(Message::RuleWeightChanged)
                    .style(theme::text_input_style)
                    .size(size::BODY)
                    .padding(Padding::from([space::S2, space::S3]))
                    .width(Length::Fixed(100.0));
                (
                    Key::RuleWeightLabel,
                    Key::RuleWeightHint,
                    click_focus(EditorField::PerRuleField, inp),
                )
            }
            Strategy::Priority => {
                let current = priority_text.map(str::to_owned).unwrap_or_else(|| {
                    rule_prototype
                        .and_then(|prototype| prototype.priority)
                        .map(|pr| pr.to_string())
                        .unwrap_or_default()
                });
                let inp = text_input("", &current)
                    .id(editor_text_field_id(EditorField::PerRuleField).unwrap())
                    .on_input(Message::RulePriorityChanged)
                    .style(theme::text_input_style)
                    .size(size::BODY)
                    .padding(Padding::from([space::S2, space::S3]))
                    .width(Length::Fixed(100.0));
                (
                    Key::RulePriorityLabel,
                    Key::RulePriorityHint,
                    click_focus(EditorField::PerRuleField, inp),
                )
            }
            _ => unreachable!(),
        };
        let per_rule_lines =
            widgets::unapplied_lines(app, &app.selected_rule_unapplied(), false, |field| {
                matches!(
                    (field, active_strategy),
                    (
                        UnappliedField::PerRule {
                            field: PerRuleNumber::Weight,
                            ..
                        },
                        Strategy::WeightedRandom
                    ) | (
                        UnappliedField::PerRule {
                            field: PerRuleNumber::Priority,
                            ..
                        },
                        Strategy::Priority
                    )
                )
            });
        Some(
            container(
                column![
                    widgets::label_with_hint(&app.theme(), t(label_key), t(hint_key)),
                    field_el,
                ]
                .extend(per_rule_lines)
                .spacing(space::S2),
            )
            .padding(Padding::from(pad::CARD))
            .style(theme::card_style)
            .width(Length::Fill)
            .into(),
        )
    } else {
        None
    };

    let respond_col = container(
        scrollable({
            let mut col = column![
                section_head(t(Key::RespondLabel)),
                respond_card(app, p, response_delay),
            ];
            if let Some(prf) = per_rule_field {
                col = col.push(prf);
            }
            col = col.push(Space::new().height(space::S4));
            col.spacing(space::S3)
                .padding(Padding::from([space::S4, space::S3]))
        })
        .id(super::RESPOND_SCROLLABLE_ID)
        .height(Length::Fill),
    )
    .width(Length::FillPortion(2))
    .height(Length::Fill);

    // Arrow divider — centred vertically
    let arrow: Element<Message> = container(
        column![
            Space::new().height(Length::Fill),
            text("→")
                .size(size::TITLE)
                .color(theme::muted(&app.theme())),
            Space::new().height(Length::Fill),
        ]
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(44.0))
    .height(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .into();

    let editor_row = row![when_col, arrow, respond_col].height(Length::Fill);

    // ── Recent trace activity (jump-links to Trace tab) ───────────────────
    let trace_section = trace_activity_section(app, rule);

    // D-40: the strip's place is permanent, for the reason the banner's is
    // (shell/view.rs). The first successful edit clears the rule's issues; a
    // strip pushed only when present left on that keystroke, moved every
    // sibling up one place and rebuilt the field being typed into.
    let strip: Element<Message> = validation_strip.unwrap_or_else(|| Space::new().into());
    column![
        strip,
        action_header,
        widgets::divider(),
        editor_row,
        widgets::divider(),
        trace_section,
    ]
    .into()
}

fn section_head(label: &str) -> Element<'_, Message> {
    text(label).size(size::SECTION).into()
}

fn card<'a>(title: &'a str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(
        column![
            text(title).size(size::BODY_STRONG),
            Space::new().height(space::S2),
            body,
        ]
        .spacing(0),
    )
    .padding(Padding::from(pad::CARD))
    .style(theme::card_style)
    .width(Length::Fill)
    .into()
}

/// MK-039: a card whose heading carries an ⓘ concept hint. The hint is opt-in
/// (revealed on hover) so the default view stays uncluttered.
fn card_with_hint<'a>(
    app: &'a App,
    title: &'a str,
    hint: &'a str,
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    // MK-040: Guided mode expands the hint inline as a plain gloss under the
    // heading; Expert mode shows only the ⓘ marker (hint on hover). The hint
    // text is identical in both — only its visibility differs.
    let heading: Element<Message> = if app.shows_scaffolding() {
        column![
            text(title).size(size::BODY_STRONG),
            text(hint)
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .color(theme::muted(&app.theme())),
        ]
        .spacing(space::S1)
        .into()
    } else {
        widgets::label_with_hint(&app.theme(), title, hint)
    };

    container(column![heading, Space::new().height(space::S2), body,].spacing(0))
        .padding(Padding::from(pad::CARD))
        .style(theme::card_style)
        .width(Length::Fill)
        .into()
}

fn url_path_card<'a>(app: &'a App, p: &'a apimokka_model::RulePayload) -> Element<'a, Message> {
    let ops = UrlPathOp::all().to_vec();

    card_with_hint(
        app,
        app.t(Key::UrlPathCardTitle),
        app.t(Key::HintUrlOp),
        column![
            row![
                click_focus(
                    EditorField::UrlPath,
                    text_input(app.t(Key::UrlPathField), &p.url_path)
                        .id(editor_text_field_id(EditorField::UrlPath).unwrap())
                        .on_input(Message::RuleSetUrlPath)
                        .style(theme::text_input_style)
                        .size(size::BODY)
                        .padding(Padding::from([space::S2, space::S3]))
                        .width(Length::Fill),
                ),
                cursor_wrap(
                    app,
                    EditorField::UrlPathOp,
                    widgets::cycler_pick_list(ops, p.url_path_op, Message::RuleSetUrlPathOp)
                        .text_size(size::CAPTION)
                        .padding(Padding::from([space::S2, space::S3]))
                        .width(Length::Fixed(140.0))
                        .into(),
                ),
            ]
            .spacing(space::S2)
            .align_y(Alignment::Center),
            text(app.t(Key::UrlPathHint))
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .color(theme::muted(&app.theme())),
        ]
        // MK-064 §4c: appended below, never inserted above the input.
        .extend(widgets::unapplied_lines(
            app,
            &app.selected_rule_unapplied(),
            true,
            |field| {
                matches!(
                    field,
                    UnappliedField::RuleMatch {
                        field: RuleMatchDraftField::UrlPath | RuleMatchDraftField::UrlPathOp,
                        ..
                    }
                )
            },
        ))
        .spacing(space::S2)
        .into(),
    )
}

/// D-31: the six method choices (Any + the five HTTP methods) as one group.
/// A plain `row` clipped it at 880x700 — the card is 308 logical px there —
/// silently dropping PATCH and DELETE, so the group wraps onto a second line
/// instead: every choice stays drawn, reachable and in cursor order at any
/// width, with no breakpoint.
fn method_group<'a>(app: &'a App, method: &'a str) -> Element<'a, Message> {
    let methods = crate::regions::editor_method_group("Any");
    let btns: Vec<Element<Message>> = methods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let active = if *m == "Any" {
                method.is_empty()
            } else {
                method == *m
            };
            let msg = if *m == "Any" {
                Message::RuleSetMethod(String::new())
            } else {
                Message::RuleSetMethod(m.to_string())
            };
            let label = if *m == "Any" {
                app.t(Key::MethodAny)
            } else {
                *m
            };
            let btn = button(text(label).size(size::LABEL))
                .on_press(msg)
                .padding(Padding::from([space::S2, space::S3 + 2.0]))
                .style(if active {
                    theme::seg_active
                } else {
                    theme::seg_inactive
                });
            cursor_wrap_group(app, EditorField::Method, i, btn.into())
        })
        .collect();

    row(btns)
        .spacing(space::S1)
        .wrap()
        .vertical_spacing(space::S1)
        .into()
}

fn method_card<'a>(app: &'a App, method: &'a str) -> Element<'a, Message> {
    card(
        app.t(Key::MethodCardTitle),
        column![method_group(app, method)]
            // MK-064 §4c: below the group, which keeps its own position.
            .extend(widgets::unapplied_lines(
                app,
                &app.selected_rule_unapplied(),
                false,
                |field| {
                    matches!(
                        field,
                        UnappliedField::RuleMatch {
                            field: RuleMatchDraftField::Method,
                            ..
                        }
                    )
                },
            ))
            .spacing(space::S2)
            .into(),
    )
}

/// D-33: one header condition as two lines, at every width — line 1
/// `[name][op]`, line 2 `[value (Fill)][✕]`. The single row it replaces put
/// two fixed 110 px inputs, the value `Fill` and the remove button on one line;
/// at 880x700 the card's inner width (~273 logical px) left the value 0 px, so
/// the rule matched on `"application/json"` while the editor showed nothing.
/// `Wrapping` cannot serve (it lays children out under loose limits, so a
/// `Fill` child takes a whole line), and two explicit lines keep the value
/// `Fill`, the shape identical at every width, and the cursor order
/// (name, op, value, remove) exactly as `regions.rs` declares it.
fn header_condition<'a>(
    app: &'a App,
    i: usize,
    h: &'a apimokka_model::HeaderConditionPayload,
) -> Element<'a, Message> {
    let show_val = !h.op.value_irrelevant();
    let name_op = row![
        click_focus(
            EditorField::HeaderName(i),
            text_input(app.t(Key::HeaderColumnName), &h.name)
                .id(editor_text_field_id(EditorField::HeaderName(i)).unwrap())
                .on_input(move |v| Message::HeaderSetName { index: i, value: v })
                .style(theme::text_input_style)
                .size(size::CAPTION)
                .padding(Padding::from([space::S2, space::S2]))
                .width(Length::Fixed(110.0)),
        ),
        cursor_wrap(
            app,
            EditorField::HeaderOp(i),
            widgets::cycler_pick_list(HeaderOp::all().to_vec(), Some(h.op), move |op| {
                Message::HeaderSetOp { index: i, op }
            })
            .text_size(size::CAPTION)
            .padding(Padding::from([space::S2, space::S2]))
            .width(Length::Fixed(110.0))
            .into(),
        ),
    ]
    .spacing(space::S1)
    .align_y(Alignment::Center);
    let val_el: Element<Message> = if show_val {
        click_focus(
            EditorField::HeaderValue(i),
            text_input(app.t(Key::HeaderColumnValue), &h.value)
                .id(editor_text_field_id(EditorField::HeaderValue(i)).unwrap())
                .on_input(move |v| Message::HeaderSetValue { index: i, value: v })
                .style(theme::text_input_style)
                .size(size::CAPTION)
                .padding(Padding::from([space::S2, space::S2]))
                .width(Length::Fill),
        )
    } else {
        Space::new().width(Length::Fill).into()
    };
    let value_remove = row![
        val_el,
        cursor_wrap(
            app,
            EditorField::HeaderRemove(i),
            widgets::icon_btn("✕", Message::HeaderRemove(i)),
        ),
    ]
    .spacing(space::S1)
    .align_y(Alignment::Center);
    column![name_op, value_remove]
        // MK-064 §4c: below both lines, the way the JSONPath warning is.
        .extend(widgets::unapplied_lines(
            app,
            &app.selected_rule_unapplied(),
            false,
            |field| matches!(field, UnappliedField::Header { index, .. } if *index == i),
        ))
        .spacing(space::S1)
        .into()
}

fn headers_card<'a>(app: &'a App, p: &'a apimokka_model::RulePayload) -> Element<'a, Message> {
    let mut rows: Vec<Element<Message>> = p
        .headers
        .iter()
        .enumerate()
        .map(|(i, h)| header_condition(app, i, h))
        .collect();

    rows.push(cursor_wrap(
        app,
        EditorField::AddHeader,
        button(text(format!("+ {}", app.t(Key::BtnAddHeader))).size(size::LABEL))
            .on_press(Message::HeaderAdd)
            .padding(Padding::from([space::S2, space::S3]))
            .into(),
    ));

    card_with_hint(
        app,
        app.t(Key::HeadersCardTitle),
        app.t(Key::HintHeaderOp),
        column(rows).spacing(space::S2).into(),
    )
}

/// D-33: one body condition as two lines — line 1 `[path (Fill)][…][op]`,
/// line 2 `[value (Fill)][✕]` — for the same reason as `header_condition`
/// (path and value each collapsed to ~30 px at 880x700). The jsonpath
/// warning stays beneath both lines.
fn body_condition<'a>(
    app: &'a App,
    i: usize,
    b: &'a apimokka_model::BodyConditionPayload,
) -> Element<'a, Message> {
    let show_val = b.op != BodyOp::Exists && b.op != BodyOp::Absent;
    let jsonpath_warn: Option<Element<Message>> = b.path.starts_with("$.").then(|| {
        text(app.t(Key::BodyJsonpathWarn))
            .size(size::BODY_SMALL)
            .line_height(theme::line_height::body_small())
            .color(Color::from_rgb(0.85, 0.45, 0.0))
            .into()
    });
    let path_line = row![
        click_focus(
            EditorField::BodyPath(i),
            text_input("user.id", &b.path)
                .id(editor_text_field_id(EditorField::BodyPath(i)).unwrap())
                .on_input(move |v| Message::BodySetPath { index: i, value: v })
                .style(theme::text_input_style)
                .size(size::CAPTION)
                .padding(Padding::from([space::S2, space::S2]))
                .width(Length::Fill),
        ),
        cursor_wrap(
            app,
            EditorField::BodyPathAssistant(i),
            button(text("…").size(size::LABEL))
                .on_press(Message::PathAssistantOpen(i))
                .padding(Padding::from([space::S2, space::S2]))
                .into(),
        ),
        cursor_wrap(
            app,
            EditorField::BodyOp(i),
            widgets::cycler_pick_list(BodyOp::all().to_vec(), Some(b.op), move |op| {
                Message::BodySetOp { index: i, op }
            })
            .text_size(size::CAPTION)
            .padding(Padding::from([space::S2, space::S2]))
            .width(Length::Fixed(120.0))
            .into(),
        ),
    ]
    .spacing(space::S1)
    .align_y(Alignment::Center);
    let bval: Element<Message> = if show_val {
        click_focus(
            EditorField::BodyValue(i),
            text_input(app.t(Key::BodyValuePlaceholder), &b.value)
                .id(editor_text_field_id(EditorField::BodyValue(i)).unwrap())
                .on_input(move |v| Message::BodySetValue { index: i, value: v })
                .style(theme::text_input_style)
                .size(size::CAPTION)
                .padding(Padding::from([space::S2, space::S2]))
                .width(Length::Fill),
        )
    } else {
        Space::new().width(Length::Fill).into()
    };
    let value_line = row![
        bval,
        cursor_wrap(
            app,
            EditorField::BodyRemove(i),
            widgets::icon_btn("✕", Message::BodyRemove(i)),
        ),
    ]
    .spacing(space::S1)
    .align_y(Alignment::Center);
    column![path_line, value_line]
        .extend(jsonpath_warn)
        .extend(widgets::unapplied_lines(
            app,
            &app.selected_rule_unapplied(),
            false,
            |field| matches!(field, UnappliedField::Body { index, .. } if *index == i),
        ))
        .spacing(space::S1)
        .into()
}

fn body_card<'a>(app: &'a App, p: &'a apimokka_model::RulePayload) -> Element<'a, Message> {
    let mut rows: Vec<Element<Message>> = p
        .body
        .iter()
        .enumerate()
        .map(|(i, b)| body_condition(app, i, b))
        .collect();

    if p.body.is_empty() {
        rows.push(
            text(app.t(Key::BodyDottedPathHint))
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .color(theme::muted(&app.theme()))
                .into(),
        );
    }
    rows.push(cursor_wrap(
        app,
        EditorField::AddBody,
        button(text(format!("+ {}", app.t(Key::BtnAddBodyCondition))).size(size::LABEL))
            .on_press(Message::BodyAdd)
            .padding(Padding::from([space::S2, space::S3]))
            .into(),
    ));

    card_with_hint(
        app,
        app.t(Key::BodyCardTitle),
        app.t(Key::HintBodyPath),
        column(rows).spacing(space::S2).into(),
    )
}

/// D-32: the RESPOND mode group (Inline text / Serve file). A plain `row`
/// let the second tab collapse to a ~29 logical-px column in Japanese at
/// 880x700; wrapping keeps each tab at its natural width and moves the second
/// to a new line when the first leaves no room.
fn respond_mode_group<'a>(app: &'a App, is_inline: bool) -> Element<'a, Message> {
    row![
        cursor_wrap_group(
            app,
            EditorField::RespondMode,
            0,
            mode_tab(
                app.t(Key::RespondModeInline),
                is_inline,
                RespondMode::InlineText
            ),
        ),
        cursor_wrap_group(
            app,
            EditorField::RespondMode,
            1,
            mode_tab(
                app.t(Key::RespondModeFile),
                !is_inline,
                RespondMode::ServeFile
            ),
        ),
    ]
    .spacing(space::S1)
    .wrap()
    .vertical_spacing(space::S1)
    .into()
}

fn respond_card<'a>(
    app: &'a App,
    p: &'a apimokka_model::RulePayload,
    response_delay: Option<&'a str>,
) -> Element<'a, Message> {
    let is_inline = p.respond.mode == RespondMode::InlineText;
    let mode_btns = respond_mode_group(app, is_inline);

    let respond_body_id = editor_text_field_id(EditorField::RespondBody).unwrap();
    let body_el: Element<Message> = if is_inline {
        click_focus(
            EditorField::RespondBody,
            text_input(app.t(Key::RespondBodyPlaceholder), &p.respond.text)
                .id(respond_body_id)
                .on_input(Message::RespondSetText)
                .style(theme::text_input_style)
                .size(size::BODY)
                .padding(Padding::from([space::S2, space::S3]))
                .width(Length::Fill),
        )
    } else {
        click_focus(
            EditorField::RespondBody,
            text_input("path/to/response.json", &p.respond.file_path)
                .id(respond_body_id)
                .on_input(Message::RespondSetFilePath)
                .style(theme::text_input_style)
                .size(size::BODY)
                .padding(Padding::from([space::S2, space::S3]))
                .width(Length::Fill),
        )
    };

    let delay_str = response_delay
        .map(str::to_owned)
        .unwrap_or_else(|| p.respond.delay_milliseconds.to_string());

    card(
        app.t(Key::RespondCardTitle),
        column![
            mode_btns,
            body_el,
            row![
                widgets::field(
                    app.t(Key::RespondStatusLabel),
                    click_focus(
                        EditorField::RespondStatus,
                        text_input("200 OK", &p.respond.status)
                            .id(editor_text_field_id(EditorField::RespondStatus).unwrap())
                            .on_input(Message::RespondSetStatus)
                            .style(theme::text_input_style)
                            .size(size::CAPTION)
                            .padding(Padding::from([space::S2, space::S3]))
                            .width(Length::Fixed(110.0)),
                    ),
                ),
                widgets::field(
                    app.t(Key::RespondDelayLabel),
                    row![
                        click_focus(
                            EditorField::RespondDelay,
                            text_input("0", &delay_str)
                                .id(editor_text_field_id(EditorField::RespondDelay).unwrap())
                                .on_input(Message::RespondSetDelay)
                                .style(theme::text_input_style)
                                .size(size::CAPTION)
                                .padding(Padding::from([space::S2, space::S3]))
                                .width(Length::Fixed(70.0)),
                        ),
                        text(app.t(Key::RespondDelayUnit)).size(size::LABEL),
                    ]
                    .spacing(space::S1)
                    .align_y(Alignment::Center)
                    .into(),
                ),
            ]
            // D-31/D-32's sibling in this card: Status (110) + Delay (70 + unit)
            // are all fixed-width, so they wrap like the groups above instead
            // of squeezing Delay to ~36 px and clipping its "ms" at 880x700.
            .spacing(space::S3)
            .align_y(Alignment::End)
            .wrap()
            .vertical_spacing(space::S3),
        ]
        // MK-064 §4c: below the fields, after the last input and before the
        // hint, so nothing is inserted above a field. Each line says whose it
        // is: five fields share this card.
        .extend(widgets::unapplied_lines(
            app,
            &app.selected_rule_unapplied(),
            true,
            |field| matches!(field, UnappliedField::Respond { .. }),
        ))
        .push(
            text(app.t(Key::RespondMutexHint))
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .color(theme::muted(&app.theme())),
        )
        .spacing(space::S3)
        .into(),
    )
}

fn mode_tab(label: &str, active: bool, mode: RespondMode) -> Element<'_, Message> {
    button(text(label).size(size::LABEL))
        .on_press(Message::RespondSetMode(mode))
        .padding(Padding::from([space::S2, space::S3]))
        .style(if active {
            theme::seg_active
        } else {
            theme::seg_inactive
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    // D-31/D-32 guard. There is no layout engine in the suite, so "all six
    // are drawn at 880 logical px" is a capture (task 040 §5); what this
    // pins is the structure a future edit could quietly break: the Method
    // group is built from `editor_method_group`'s full six and the RESPOND
    // mode group from both modes, each as a wrapping group.
    #[test]
    fn method_group_builds_all_six_choices() {
        let app = App::new().0;
        let group = method_group(&app, "");
        assert_eq!(
            group.as_widget().children().len(),
            crate::regions::editor_method_group("Any").len(),
            "one child per editor_method_group entry"
        );
        assert_eq!(group.as_widget().children().len(), 6);
    }

    #[test]
    fn respond_mode_group_builds_both_modes() {
        let app = App::new().0;
        for is_inline in [true, false] {
            let group = respond_mode_group(&app, is_inline);
            assert_eq!(group.as_widget().children().len(), 2, "inline={is_inline}");
        }
    }

    // D-33 guard: a header condition is two lines of [name, op] and
    // [value-or-spacer, remove] — four controls; a body condition is
    // [path, assistant, op], [value-or-spacer, remove] and the warning slot —
    // five controls. Both `show_val` states are built, because the
    // `value_irrelevant()` operators replace the value input with a `Space`
    // and that path must keep the same shape (and so the same cursor order).
    fn line_sizes(el: &Element<'_, Message>) -> Vec<usize> {
        el.as_widget()
            .children()
            .iter()
            .map(|line| line.children.len())
            .collect()
    }

    #[test]
    fn header_condition_is_two_lines_of_four_controls_in_both_value_states() {
        use apimokka_model::HeaderConditionPayload;
        let app = App::new().0;
        for op in [HeaderOp::Contains, HeaderOp::Exists, HeaderOp::Absent] {
            let h = HeaderConditionPayload {
                name: "content-type".into(),
                op,
                value: "application/json".into(),
            };
            let el = header_condition(&app, 0, &h);
            assert_eq!(line_sizes(&el), vec![2, 2], "{op:?}");
        }
    }

    #[test]
    fn body_condition_is_two_lines_of_five_controls_in_both_value_states() {
        use apimokka_model::BodyConditionPayload;
        let app = App::new().0;
        for (op, path) in [
            (BodyOp::Equal, "action"),
            (BodyOp::Exists, "action"),
            (BodyOp::Absent, "$.action"),
        ] {
            let b = BodyConditionPayload {
                path: path.into(),
                op,
                value: "create".into(),
            };
            let el = body_condition(&app, 0, &b);
            // path line (3), value line (2), and the jsonpath warning only
            // when the path starts with "$." (iced drops the empty spacer).
            let sizes = line_sizes(&el);
            assert_eq!(&sizes[..2], &[3, 2], "{op:?} {path}");
            assert_eq!(
                sizes.len(),
                2 + usize::from(path.starts_with("$.")),
                "{op:?} {path}"
            );
        }
    }
}
