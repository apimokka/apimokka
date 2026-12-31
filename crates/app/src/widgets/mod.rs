//! Shared widget helpers using MK-022 design tokens.

use apimokka_model::Severity;
use iced::widget::{Space, button, container, row, text};
use iced::{Color, Element, Length, Padding};

use crate::app::App;
use crate::app::{Unapplied, UnappliedField};
use crate::message::Message;
use crate::theme::{self, pad, size, space};

mod reserve_width;
pub use reserve_width::reserve_width;

// ── Value-cycling pick list (D-90, task 112) ─────────────────────────────────

/// The only way this application makes a `pick_list`: the cycler handle (D-19)
/// and the border that takes no `primary` (`theme::cycler_pick_list_style`, D-90).
/// A source test (`widgets::tests::no_pick_list_is_built_outside_the_constructor`)
/// fails on a `pick_list(` anywhere else, so a sixth picker without the style is a
/// deliberate act and not an oversight.
///
/// **A limitation, not a style (D-100, task 114), true of iced 0.14.2's
/// `iced_widget` and checkable there.** The picker's *open list* fills one row with
/// `primary.strong`, and that one appearance means three things:
///
/// 1. *this is the current value*: on open, `hovered_option` is seeded with the index
///    of the selected value (`pick_list.rs:467-471`), and the pointer is still over
///    the control, so no motion inside the list has happened yet;
/// 2. *this is what a click would pick*: from the first pointer motion inside the list
///    on, every `CursorMoved` reassigns it to the row under the pointer
///    (`overlay/menu.rs:422-450`);
/// 3. *this is the last row the pointer crossed*: that arm only fires while the pointer
///    is inside the list and the `match` has no pointer-left arm (it ends in
///    `_ => {}`, `menu.rs:475`), so when the pointer leaves, the fill **stays**, and
///    nothing redraws it away (`is_hovered`, `menu.rs:481-485`, is never read by `draw`).
///
/// States 1 and 3 look the same, so a list the pointer has swept and left can say
/// "this is the current value" about a row that is not. The current value is not lost:
/// while the list is open it is still read from the control itself, which keeps showing
/// it (the list is placed in the space below or above the control and never over it,
/// `menu.rs:244-270`). `iced::overlay::menu::Style` has one highlighted pair and no per-option styling,
/// and `hovered_option` is iced's own state, so **no menu style can separate the two
/// meanings**; none is applied, and the test
/// `widgets::tests::the_open_menu_style_still_has_one_highlight_and_six_fields`
/// fails to compile if upstream grows a seventh field. The menu is also
/// **mouse- and touch-only** (`menu.rs` handles no key events), the same fact D-19's
/// handle is about; the keyboard cycles the value without opening it. What a
/// replacement needs, a picker whose open list marks the current option, is a C7
/// requirement against snora's controls, not a local workaround.
pub fn cycler_pick_list<'a, T, L, V, M>(
    options: L,
    selected: Option<V>,
    on_select: impl Fn(T) -> M + 'a,
) -> iced::widget::PickList<'a, T, L, V, M, iced::Theme, iced::Renderer>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone,
{
    iced::widget::pick_list(options, selected, on_select)
        .handle(theme::cycler_handle())
        .style(theme::cycler_pick_list_style)
}

// ── Divider ──────────────────────────────────────────────────────────────────

pub fn divider<'a>() -> Element<'a, Message> {
    container(Space::new().height(Length::Fixed(1.0)))
        .width(Length::Fill)
        .style(theme::hairline_style)
        .into()
}

// ── Empty state ───────────────────────────────────────────────────────────────

pub fn empty_state<'a>(msg: &'a str) -> Element<'a, Message> {
    // RFC MK-059 decision 5: every caller passes a full-sentence message
    // ("No matching commands", "Create a workspace to start...") -- the
    // wrapping-prose case `body`'s line-height targets.
    container(
        text(msg)
            .size(size::BODY)
            .line_height(theme::line_height::body())
            .color(Color::from_rgb(0.52, 0.52, 0.52)),
    )
    .padding(Padding::from([space::S5, space::S6]))
    .width(Length::Fill)
    .align_x(iced::alignment::Horizontal::Center)
    .into()
}

// ── Dirty dot ─────────────────────────────────────────────────────────────────

pub fn dirty_dot<'a>() -> Element<'a, Message> {
    text("●")
        .size(size::LABEL)
        .color(Color::from_rgb(0.90, 0.55, 0.10))
        .into()
}

// ── Severity badge ─────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub fn severity_badge<'a>(t: &iced::Theme, sev: Severity, msg: &'a str) -> Element<'a, Message> {
    let color = theme::severity_color(t, sev);
    container(
        row![
            text(sev.glyph()).size(size::CAPTION).color(color),
            text(msg).size(size::CAPTION).color(color),
        ]
        .spacing(space::S1),
    )
    .padding(Padding::from(pad::CHIP))
    .into()
}

// ── Button helpers (MK-022 §4.6) ─────────────────────────────────────────────

pub fn primary_btn<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(size::BODY))
        .on_press(msg)
        .padding(Padding::from(pad::BUTTON_PRIMARY))
        .style(iced::widget::button::primary)
        .into()
}

pub fn secondary_btn<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(size::BODY))
        .on_press(msg)
        .padding(Padding::from(pad::BUTTON))
        .style(iced::widget::button::secondary)
        .into()
}

pub fn ghost_btn<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(size::BODY))
        .on_press(msg)
        .padding(Padding::from(pad::BUTTON))
        .style(iced::widget::button::text)
        .into()
}

pub fn danger_btn<'a>(label: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(size::BODY))
        .on_press(msg)
        .padding(Padding::from(pad::BUTTON))
        .style(iced::widget::button::danger)
        .into()
}

pub fn icon_btn<'a>(glyph: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(glyph).size(size::BODY))
        .on_press(msg)
        .padding(Padding::from([space::S1, space::S2]))
        .into()
}

// ── Labelled field ─────────────────────────────────────────────────────────────

pub fn field<'a>(label: &'a str, control: Element<'a, Message>) -> Element<'a, Message> {
    // RFC MK-059 decision 4: a field label, not a caption — `size::LABEL`.
    iced::widget::column![
        text(label)
            .size(size::LABEL)
            .color(Color::from_rgb(0.52, 0.52, 0.52)),
        control,
    ]
    .spacing(space::S1)
    .into()
}

// ── MK-039: info hint (ⓘ tooltip) ─────────────────────────────────────────────

/// A small ⓘ affordance that reveals a concept hint on hover. The hint teaches
/// a domain gotcha in technical language; it is opt-in so the default view
/// stays uncluttered ("less is more").
pub fn info_hint<'a>(theme: &iced::Theme, hint: &'a str) -> Element<'a, Message> {
    let marker = text("\u{24D8}") // ⓘ
        .size(size::LABEL)
        .color(theme::muted(theme));

    // RFC MK-059 decision 4: the bubble wraps at `max_width` and teaches a
    // domain concept in a full sentence — wrapping prose, not a caption.
    let bubble = container(
        text(hint)
            .size(size::BODY_SMALL)
            .line_height(theme::line_height::body_small()),
    )
    .padding(Padding::from([space::S2, space::S3]))
    .max_width(280.0)
    .style(theme::card_style);

    iced::widget::tooltip(marker, bubble, iced::widget::tooltip::Position::Top)
        .gap(space::S1)
        .into()
}

/// A label with a trailing ⓘ hint, for field headings.
pub fn label_with_hint<'a>(
    theme: &iced::Theme,
    label: &'a str,
    hint: &'a str,
) -> Element<'a, Message> {
    row![
        text(label).size(size::BODY_STRONG),
        Space::new().width(Length::Fixed(space::S1)),
        info_hint(theme, hint),
    ]
    .align_y(iced::Alignment::Center)
    .into()
}

// ── MK-039: primary action with a visible blocked reason ──────────────────────

/// Renders a primary action. When `ready` carries a message the button is
/// active; when it is `None` the button is disabled AND `reason` is shown
/// beside it, so no dead control ever appears without an explanation.
pub fn action_with_reason<'a>(
    theme: &iced::Theme,
    label: &'a str,
    ready: Option<Message>,
    reason: &'a str,
) -> Element<'a, Message> {
    let mut b = button(text(label).size(size::BODY))
        .padding(Padding::from(pad::BUTTON_PRIMARY))
        .height(Length::Fixed(theme::touch::COMFORTABLE));
    let blocked = ready.is_none();
    if let Some(msg) = ready {
        b = b.on_press(msg).style(iced::widget::button::primary);
    }
    if blocked {
        row![
            b,
            Space::new().width(Length::Fixed(space::S3)),
            text(reason).size(size::CAPTION).color(theme::muted(theme)),
        ]
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        b.into()
    }
}

// ── MK-042: two-column field row for trace detail ─────────────────────────────

/// A compact `label  value` row for the match detail panel.
pub fn field_row<'a>(label: &'a str, value: &'a str) -> Element<'a, Message> {
    row![
        // RFC MK-059 decision 4: a field label, not a caption. `value` stays
        // CAPTION -- it renders arbitrary metadata (paths, status codes,
        // error kinds), the genuine-caption case, not a control's own label.
        text(label)
            .size(size::LABEL)
            .color(iced::Color::from_rgb(0.55, 0.55, 0.55))
            .width(Length::Fixed(100.0)),
        text(value).size(size::CAPTION).width(Length::Fill),
    ]
    .spacing(space::S2)
    .align_y(iced::Alignment::Center)
    .into()
}

#[cfg(test)]
mod tests;

// ── MK-064 §4c: the field says what is stored ─────────────────────────────────

/// The standing lines for the fields `pick` chooses among `found` (`named`:
/// each says which field it is about): text, derived
/// from the draft and the store, never dismissed because it is still true.
///
/// **Append these below the field, with `.extend(...)`, never insert above
/// it.** A conditional child above a focused `text_input` rebuilds it and the
/// next keystroke is lost (D-37, D-40). An empty `Vec` adds no child at all,
/// which is the treatment task 047 blessed.
pub fn unapplied_lines<'a>(
    app: &App,
    found: &[Unapplied],
    named: bool,
    pick: impl Fn(&UnappliedField) -> bool,
) -> Vec<Element<'a, Message>> {
    found
        .iter()
        .filter(|unapplied| pick(&unapplied.field))
        .map(|unapplied| {
            // Where one card holds several fields the line says whose it is;
            // under a field that has its own label it does not need to.
            let line = app.unapplied_field_line(unapplied);
            let line = if named {
                format!("{}: {line}", app.unapplied_name(&unapplied.field))
            } else {
                line
            };
            text(line)
                .size(size::BODY_SMALL)
                .line_height(theme::line_height::body_small())
                .color(theme::unapplied_text(&app.theme()))
                .into()
        })
        .collect()
}
