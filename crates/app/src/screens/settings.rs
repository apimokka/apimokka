//! MK-030 — S-13 Settings.
use crate::app::App;
use crate::message::Message;
use crate::regions::{Region, SettingsField, settings_field_id};
use crate::theme::{self, size, space};
use crate::widgets;
use apimokka_i18n::{Key, Locale};
use iced::widget::{Space, button, checkbox, column, container, mouse_area, row, text, text_input};
use iced::{Alignment, Element, Length, Padding};

/// Task 032 (D-20): the `Id` `App::update_and_dispatch` scrolls when
/// Settings' keyboard cursor moves — same D-5 approximation the
/// sidebar/Dashboard/palette scrollables already use.
pub const SCROLLABLE_ID: &str = "mk023-settings";

/// `cursor_style`'s border is drawn at the wrapping container's own bounds;
/// without a gap an opaque sibling paints over it — the fix task 028 §6
/// found, reused here for Settings' one-item regions (task 031).
fn cursor_wrap<'a>(
    app: &App,
    field: SettingsField,
    el: Element<'a, Message>,
) -> Element<'a, Message> {
    let has_cursor = app.focused_region == Some(Region::Settings(field))
        && app.region_cursor == Some(crate::regions::Cursor::Index(0));
    container(el)
        .padding(space::S1)
        .style(if has_cursor {
            theme::cursor_style
        } else {
            |_: &iced::Theme| iced::widget::container::Style::default()
        })
        .into()
}

/// Same as `cursor_wrap`, for one item of a multi-item group (`Theme`,
/// `AudienceMode`) at position `index` within it.
fn cursor_wrap_group<'a>(
    app: &App,
    field: SettingsField,
    index: usize,
    el: Element<'a, Message>,
) -> Element<'a, Message> {
    let has_cursor = app.focused_region == Some(Region::Settings(field))
        && app.region_cursor == Some(crate::regions::Cursor::Index(index));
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
/// region, via `on_release` (see `Message::RegionClicked`'s doc comment for
/// why `on_press` would not fire on a click landing on the field itself).
/// None of Settings' text fields use `cursor_wrap` **yet** — D-101, the open
/// half of *one meaning, one device*, and not a decision. The reason this
/// comment used to give, that a field's native focus ring is its own cursor
/// indicator, is **false**: focus and `focused_region` can disagree (D-98),
/// and the region cursor is the ring (`theme::cursor_style`), as the Dashboard
/// search has drawn it since task 113. These fields wait for M6's capture
/// pass, because `02-settings` is one of the six baseline frames.
fn click_focus<'a>(
    field: SettingsField,
    el: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    mouse_area(el)
        .on_release(Message::RegionClicked(Region::Settings(field)))
        .into()
}

pub fn view(app: &App) -> Element<'_, Message> {
    let snap = match &app.snapshot {
        Some(s) => s,
        None => return widgets::empty_state(app.t(Key::EmptyNoWorkspaceOpen)),
    };
    let s = &snap.root_settings;
    let drafts = &snap.root_drafts;

    // ── Appearance section controls ───────────────────────────────────────
    let theme_btns: Element<Message> = {
        use crate::app::ThemeChoice;
        // MK-050: four-option theme picker (Light / Dark / HC Light / HC Dark).
        let mut row_el = row![].spacing(space::S1);
        for (i, choice) in ThemeChoice::all().into_iter().enumerate() {
            let selected = app.theme_choice == choice;
            let btn = button(text(app.t(choice.label_key())).size(size::LABEL))
                .on_press_maybe(if selected {
                    None
                } else {
                    Some(Message::SetTheme(choice))
                })
                .padding(Padding::from([space::S2, space::S3]))
                .style(if selected {
                    theme::seg_active
                } else {
                    theme::seg_inactive
                });
            row_el = row_el.push(cursor_wrap_group(app, SettingsField::Theme, i, btn.into()));
        }
        row_el.wrap().into()
    };

    let guidance_btns: Element<Message> = {
        use apimokka_model::AudienceMode;
        let guided = matches!(app.audience_mode, Some(AudienceMode::Guided));
        let expert = matches!(app.audience_mode, Some(AudienceMode::Expert));
        row![
            cursor_wrap_group(
                app,
                SettingsField::AudienceMode,
                0,
                button(text(app.t(Key::ModeGuidedTitle)).size(size::BODY))
                    .on_press(Message::ChooseAudienceMode(AudienceMode::Guided))
                    .padding(Padding::from([space::S2, space::S4]))
                    .style(if guided {
                        theme::seg_active
                    } else {
                        theme::seg_inactive
                    })
                    .into(),
            ),
            cursor_wrap_group(
                app,
                SettingsField::AudienceMode,
                1,
                button(text(app.t(Key::ModeExpertTitle)).size(size::BODY))
                    .on_press(Message::ChooseAudienceMode(AudienceMode::Expert))
                    .padding(Padding::from([space::S2, space::S4]))
                    .style(if expert {
                        theme::seg_active
                    } else {
                        theme::seg_inactive
                    })
                    .into(),
            ),
        ]
        .spacing(space::S1)
        .into()
    };

    // ── Build page column imperatively so mode-aware sections can be pushed ─
    let mut page: iced::widget::Column<Message> = column![]
        .spacing(space::S4)
        .padding(Padding::from([space::S5, space::S6]));

    page = page.push(text(app.t(Key::SettingsTitle)).size(size::TITLE));

    page = page.push(widgets::field(
        app.t(Key::SettingsWorkspaceName),
        text(snap.identity.name.as_str()).size(size::BODY).into(),
    ));

    // Always visible: Appearance + Server
    page = page.push(section(
        app,
        Key::SettingsSectionAppearance,
        Key::SettingsImpactSaveOnly,
        column![
            widgets::field(app.t(Key::SettingsTheme), theme_btns),
            widgets::field(app.t(Key::SettingsAudienceMode), guidance_btns),
            widgets::field(
                app.t(Key::SettingsLocale),
                cursor_wrap(
                    app,
                    SettingsField::Locale,
                    widgets::cycler_pick_list(
                        Locale::all().to_vec(),
                        Some(app.locale),
                        Message::ChangeLocale
                    )
                    .text_size(size::BODY)
                    .padding(Padding::from([space::S2, space::S3]))
                    .width(Length::Fixed(100.0))
                    .into()
                )
            ),
            row![
                text(app.t(Key::SettingsKeyboardSection))
                    .size(size::BODY)
                    .width(Length::Fill),
                text(app.t(Key::SettingsPaletteShortcut))
                    .size(size::LABEL)
                    .color(theme::muted(&app.theme())),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(space::S3)
        .into(),
    ));

    page = page.push(section(
        app,
        Key::SettingsSectionServer,
        Key::SettingsImpactRestart,
        column![
            row![
                widgets::field(
                    app.t(Key::SettingsHost),
                    click_focus(
                        SettingsField::Host,
                        text_input("127.0.0.1", &drafts.listener_ip)
                            .id(settings_field_id(SettingsField::Host).unwrap())
                            .on_input(Message::SettingsSetHost)
                            .style(theme::text_input_style)
                            .size(size::BODY)
                            .padding(Padding::from([space::S2, space::S3]))
                            .width(Length::Fill),
                    )
                ),
                Space::new().width(space::S3),
                widgets::field(
                    app.t(Key::SettingsPort),
                    click_focus(
                        SettingsField::Port,
                        text_input("8080", &drafts.listener_port)
                            .id(settings_field_id(SettingsField::Port).unwrap())
                            .on_input(Message::SettingsSetPort)
                            .style(theme::text_input_style)
                            .size(size::BODY)
                            .padding(Padding::from([space::S2, space::S3]))
                            .width(Length::Fixed(100.0)),
                    )
                ),
            ]
            .align_y(Alignment::End),
        ]
        // MK-064 §4c: below the Host/Port row, before the TLS checkbox, so
        // nothing is inserted above either input. Each line names its field.
        .extend(widgets::unapplied_lines(
            app,
            &app.snapshot
                .as_ref()
                .map(|session| session.unapplied_root())
                .unwrap_or_default(),
            true,
            |_| true,
        ))
        .push(cursor_wrap(
            app,
            SettingsField::Tls,
            checkbox(s.tls_enabled)
                .label(app.t(Key::SettingsTls))
                .on_toggle(Message::SettingsSetTls)
                .size(size::BODY)
                .into(),
        ))
        .spacing(space::S3)
        .into(),
    ));

    // MK-041: Logs + Trace — always visible in Expert, gated in Guided.
    if app.shows_scaffolding() {
        let (chevron, label) = if app.settings_advanced_more {
            ("▾", app.t(Key::LayoutFewerSettings))
        } else {
            ("▸", app.t(Key::LayoutMoreSettings))
        };
        let toggle_btn: Element<Message> = cursor_wrap(
            app,
            SettingsField::AdvancedToggle,
            button(
                row![
                    text(chevron)
                        .size(size::LABEL)
                        .color(theme::muted(&app.theme())),
                    text(label)
                        .size(size::LABEL)
                        .color(theme::muted(&app.theme())),
                ]
                .spacing(space::S2)
                .align_y(Alignment::Center),
            )
            .on_press(Message::ToggleSettingsAdvancedMore)
            .padding(Padding::from([space::S2, space::S3]))
            .style(iced::widget::button::text)
            .into(),
        );

        if app.settings_advanced_more {
            page = push_logs_trace_sections(app, s, page);
            page = page.push(toggle_btn);
        } else {
            page = page.push(toggle_btn);
        }
    } else {
        page = push_logs_trace_sections(app, s, page);
    }

    page = page.push(Space::new().height(space::S4));
    iced::widget::scrollable(page)
        .id(SCROLLABLE_ID)
        .height(Length::Fill)
        .into()
}

fn section<'a>(
    app: &'a App,
    heading: Key,
    impact: Key,
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    column![
        row![
            text(app.t(heading)).size(size::SECTION).width(Length::Fill),
            container(text(app.t(impact)).size(size::LABEL))
                .padding(Padding::from([2.0, 8.0]))
                .style(theme::chip_style),
        ]
        .align_y(Alignment::Center),
        container(body)
            .padding(Padding::from([space::S4, space::S5]))
            .style(theme::card_style)
            .width(Length::Fill),
    ]
    .spacing(space::S2)
    .into()
}

/// MK-041: push the Logs and Trace sections onto `page`. Extracted as a
/// free function so the borrow checker can see that both callers (Expert
/// always, Guided when expanded) build the same sections.
fn push_logs_trace_sections<'a>(
    app: &'a App,
    s: &'a apimokka_model::RootSettings,
    mut page: iced::widget::Column<'a, Message>,
) -> iced::widget::Column<'a, Message> {
    use crate::theme::{size, space};
    use crate::widgets;
    use apimokka_i18n::Key;
    use iced::widget::{checkbox, column, text_input};
    use iced::{Length, Padding};
    let trace = app
        .snapshot
        .as_ref()
        .and_then(|session| session.prototype.trace.as_ref());

    use crate::regions::SettingsField;

    // D-42: the text as typed, like the host and port above it.
    let log_file = app
        .snapshot
        .as_ref()
        .map_or(s.log_file.as_str(), |session| {
            session.root_drafts.log_file.as_str()
        });

    page = page.push(section(
        app,
        Key::SettingsSectionLogs,
        Key::SettingsImpactReload,
        widgets::field(
            app.t(Key::SettingsLogFile),
            cursor_wrap(
                app,
                SettingsField::LogFile,
                click_focus(
                    SettingsField::LogFile,
                    text_input("", log_file)
                        .id(crate::regions::settings_field_id(SettingsField::LogFile).unwrap())
                        .on_input(Message::SettingsSetLogFile)
                        .style(theme::text_input_style)
                        .size(size::BODY)
                        .padding(Padding::from([space::S2, space::S3]))
                        .width(Length::Fill),
                ),
            ),
        ),
    ));
    page = page.push(section(
        app,
        Key::SettingsSectionTrace,
        Key::SettingsImpactReload,
        column![
            cursor_wrap(
                app,
                SettingsField::TraceEnable,
                checkbox(trace.map(|trace| trace.enabled).unwrap_or(false))
                    .label(app.t(Key::SettingsTraceEnable))
                    .on_toggle(crate::message::Message::SettingsSetTraceEnabled)
                    .size(size::BODY)
                    .into(),
            ),
            // Task 062: the queue size is a readout, not a field. Nothing in
            // the engine or the port takes it, so a control would change
            // nothing; it is shown as the value the trace runs with.
            widgets::field(
                app.t(Key::SettingsTraceQueueSize),
                text(
                    trace
                        .map(|trace| trace.queue_size)
                        .unwrap_or_default()
                        .to_string(),
                )
                .size(size::BODY)
                .into(),
            ),
        ]
        .spacing(space::S3)
        .into(),
    ));
    page
}
