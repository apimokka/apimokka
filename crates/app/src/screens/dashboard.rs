//! MK-025 — S-01 Dashboard.
use crate::app::App;
use crate::message::Message;
use crate::regions::{Cursor, Region, dashboard_filtered_workspaces};
use crate::theme::{self, size, space};
use crate::widgets;
use apimokka_i18n::Key;
use iced::widget::{
    Space, button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Length, Padding};

/// Task 028 §3.1: the `Id` `App::update_and_dispatch` focuses when
/// `DashboardSearch` becomes the focused region, and unfocuses when it stops
/// being one.
pub const SEARCH_INPUT_ID: &str = "mk023-dashboard-search";

/// Task 028 §3.3: the `Id` `App::update_and_dispatch` scrolls, via the same
/// linear relative-offset approximation D-5 established for the command
/// palette's results list.
pub const WORKSPACES_SCROLLABLE_ID: &str = "mk023-dashboard-workspaces";

pub fn view(app: &App) -> Element<'_, Message> {
    let create_has_cursor = app.focused_region == Some(Region::DashboardCreate)
        && app.region_cursor == Some(Cursor::Index(0));
    let header = row![
        text(app.t(Key::DashTitle))
            .size(size::TITLE)
            .width(Length::Fill),
        // `space::S1` gives `cursor_style`'s border room to show — without
        // it the button's own opaque background (rendered on top, as its
        // child) paints straight over the wrapping container's border.
        container(widgets::primary_btn(
            app.t(Key::BtnCreateWorkspace),
            Message::GoWizard
        ))
        .padding(space::S1)
        .style(if create_has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        }),
    ]
    .align_y(Alignment::Center);

    // The region cursor is the ring (`theme::cursor_style`, a detached ring at a
    // `space::S1` gap): the one device for it everywhere, so a user who has learned
    // it on the buttons reads it here. A widget's OWN border never carries it. The
    // field's native focus ring is a different thing (native FOCUS), and the two can
    // disagree, so the ring is drawn on the wrapper from `focused_region`, not from
    // focus. The padding is unconditional and only the style switches, so nothing
    // moves between states; the wrapper fills like the field did; `mouse_area` stays
    // innermost, so the gap is not part of the region's hit area.
    // D-18 (task 032): `on_release`, not `on_press` — a focused `text_input`
    // captures `ButtonPressed` itself (positioning its native cursor), but
    // not `ButtonReleased`, so `on_release` is the one mouse-area hook that
    // still fires for a click landing on the field, confirmed at
    // `iced_widget::text_input`'s own source rather than assumed.
    let search_has_cursor = app.focused_region == Some(Region::DashboardSearch);
    let search: Element<Message> = container(
        mouse_area(
            text_input(app.t(Key::DashSearchPlaceholder), &app.dash_search)
                .id(SEARCH_INPUT_ID)
                .on_input(Message::DashSearch)
                .style(theme::text_input_style)
                .size(size::BODY)
                .padding(Padding::from([space::S2, space::S3]))
                .width(Length::Fill),
        )
        .on_release(Message::RegionClicked(Region::DashboardSearch)),
    )
    .padding(space::S1)
    .width(Length::Fill)
    .style(if search_has_cursor {
        theme::cursor_style
    } else {
        |_: &iced::Theme| iced::widget::container::Style::default()
    })
    .into();

    // The one source this view and `Region::DashboardWorkspaces`'s cursor
    // logic both read (the D-9 lesson) — see `regions.rs`.
    let workspaces = dashboard_filtered_workspaces(app);

    let rows: Vec<Element<Message>> = workspaces
        .into_iter()
        .map(|ws| {
            let has_cursor = app.focused_region == Some(Region::DashboardWorkspaces)
                && app.region_cursor == Some(Cursor::WorkspaceName(ws.name.clone()));
            let pin_has_cursor = app.focused_region == Some(Region::DashboardPins)
                && app.region_cursor == Some(Cursor::WorkspacePin(ws.name.clone()));
            let pin = pin_toggle(app, ws.name.clone(), ws.pinned, pin_has_cursor);
            let open = workspace_row(app, ws.name, ws.path, ws.last_opened, has_cursor);
            row![open, pin]
                .spacing(space::S2)
                .align_y(Alignment::Center)
                .into()
        })
        .collect();

    let content = if rows.is_empty() {
        widgets::empty_state(app.t(Key::DashNoWorkspacesFound))
    } else {
        column(rows).spacing(space::S2).into()
    };

    let page = column![
        header,
        search,
        Space::new().height(space::S4),
        scrollable(content)
            .id(WORKSPACES_SCROLLABLE_ID)
            .height(Length::Fill),
    ]
    .spacing(space::S4)
    .padding(Padding::from([space::S6, space::S6]));

    container(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn workspace_row(
    app: &App,
    name: String,
    path: String,
    last: String,
    has_cursor: bool,
) -> Element<'static, Message> {
    let display_name = name.clone();
    let row_msg = Message::OpenWorkspace(name.clone());

    let btn = button(
        container(
            iced::widget::row![
                iced::widget::column![
                    iced::widget::text(display_name).size(size::BODY),
                    iced::widget::text(path)
                        .size(size::CAPTION)
                        .color(theme::muted(&app.theme())),
                    iced::widget::text(format!("{}: {}", app.t(Key::DashLastOpened), last))
                        .size(size::CAPTION)
                        .color(theme::muted(&app.theme())),
                ]
                .spacing(space::S1)
                .width(iced::Length::Fill),
            ]
            .spacing(space::S3)
            .align_y(iced::Alignment::Center),
        )
        .padding(Padding::from([space::S3, space::S4]))
        .style(theme::card_style)
        .width(iced::Length::Fill),
    )
    .on_press(row_msg)
    .padding(0)
    .style(theme::naked)
    .width(iced::Length::Fill);

    // Same `space::S1` gap as the header's Create button — `card_style`'s
    // own opaque surface would otherwise paint over the cursor border.
    container(btn)
        .padding(space::S1)
        .style(if has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        })
        .width(iced::Length::Fill)
        .into()
}

/// The row's pin toggle (task 080, D-72): a pressable control on every row,
/// pinned or not — filled when pinned, an outlined secondary button when not
/// (`theme::pin_toggle_style`), so both states are legible and neither is an
/// empty cell. The hover bubble says what pressing does (`pin_label`). Pinning
/// is session state; see `App::pinned_workspaces`.
pub(crate) fn pin_toggle(
    app: &App,
    name: String,
    pinned: bool,
    has_cursor: bool,
) -> Element<'static, Message> {
    let glyph = text("📌")
        .size(size::BODY)
        .shaping(iced::widget::text::Shaping::Advanced);
    let btn = button(glyph)
        .on_press(Message::DashPinToggle(name))
        .padding(Padding::from([space::S2, space::S3]))
        .style(theme::pin_toggle_style(pinned));
    let bubble = pin_bubble(app, pinned);
    // `space::S1` gives the cursor border room, as for the Create button.
    container(
        iced::widget::tooltip(btn, bubble, iced::widget::tooltip::Position::Top).gap(space::S1),
    )
    .padding(space::S1)
    .style(if has_cursor {
        theme::cursor_style
    } else {
        |_: &iced::Theme| iced::widget::container::Style::default()
    })
    .into()
}

/// What pressing the toggle will do, as words (D-73): "Pin" on an unpinned row,
/// "Unpin" on a pinned one. The label is a name for the *press*, so it is
/// never the opposite of what the press does.
pub(crate) fn pin_label(app: &App, pinned: bool) -> &'static str {
    app.t(if pinned {
        Key::DashUnpinToggle
    } else {
        Key::DashPinToggle
    })
}

/// The toggle's label, drawn as a bubble on hover. Its own function because
/// the tooltip overlay's contents cannot be reached by the headless harness
/// (the overlay does not implement `operate`), so the text is tested here.
pub(crate) fn pin_bubble(app: &App, pinned: bool) -> Element<'static, Message> {
    container(
        text(pin_label(app, pinned).to_owned())
            .size(size::BODY_SMALL)
            .line_height(theme::line_height::body_small()),
    )
    .padding(Padding::from([space::S2, space::S3]))
    .style(theme::card_style)
    .into()
}
