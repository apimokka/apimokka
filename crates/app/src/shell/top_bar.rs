//! MK-027 — Top bar.
//!
//! Follows the "less is more" principle: only workspace identity, server/save
//! status, and server action buttons. Theme, locale, and command palette are
//! in Settings (they are rare settings, not constant workflow controls).
//! ⌘K keyboard shortcut still works via the keyboard subscription.

use crate::app::{App, RuntimeAction};
use crate::message::Message;
use crate::regions::{Cursor, Region, TopBarField};
use crate::shell::name_fit;
use crate::theme::{self, pad, size, space};
use apimokka_i18n::Key;
use iced::widget::{Space, button, container, row, text};
use iced::{Alignment, Element, Length, Padding};

// ── The workspace name's budget (task 083, D-35) ─────────────────────────
//
// The name is the one unbounded element in the bar: user text, drawn without
// a limit. Everything else in the row is fixed (the buttons, the chips) and
// does not shrink, so the name is what gives way, and the room it has depends
// on what else the bar is carrying. **Measured** at the enforced floor
// (`MIN_SIZE`, 880 logical px wide), headless, in both locales, in every
// server state, with the dirty count at 0, 1 and 99, as the room left for the
// name text once everything else is placed (`top_bar_name_tests.rs` re-measures
// it on every run):
//
//   no runtime effect pending ......... 235 px  (Ja; En is 241+)
//   Reload/Restart pending, no button .. 37 px  (Ja, Stopped, Reload, unsaved;
//                                                 En 43, and 92+ unless Stopped)
//   pending, Reload/Restart button ..... 2 px   (En, Running, Restart, 99
//                                                 unsaved; 8–48 px otherwise)
//
// The pending effect is a chip and, only while the server is running, a third
// button; together they leave the name almost nothing. The numbers below are
// those rooms less a few px, in px at the name's `size::SECTION`.

/// The room for the name with no runtime effect pending: 235 px measured.
const NAME_ROOM_IDLE_PX: f32 = 220.0;
/// With a Reload/Restart chip and no button: 37 px measured.
const NAME_ROOM_PENDING_PX: f32 = 34.0;
/// With the chip and the button: 2 px measured at worst, less than the bare
/// ellipsis needs (13 px), so the name is reduced to that. In the cells where
/// the room is below even that, nothing the name does can help; they are
/// listed and recorded in `top_bar_name_tests.rs`.
const NAME_ROOM_PENDING_BUTTON_PX: f32 = 18.0;

/// The two measured rooms, for the test that re-measures them.
#[cfg(test)]
pub(crate) fn name_rooms_px() -> (f32, f32) {
    (NAME_ROOM_IDLE_PX, NAME_ROOM_PENDING_PX)
}

/// The name's budget in em for the bar as it is now.
pub(crate) fn name_budget_em(app: &App) -> f32 {
    let px = match (
        app.runtime_phase() != apimokka_model::RuntimeEffect::None,
        reload_or_restart(app).is_some(),
    ) {
        (false, _) => NAME_ROOM_IDLE_PX,
        (true, false) => NAME_ROOM_PENDING_PX,
        (true, true) => NAME_ROOM_PENDING_BUTTON_PX,
    };
    px / size::SECTION
}

/// Same shape as `rule_editor.rs`'s own `cursor_wrap` (task 034). All four
/// of this bar's controls are one-item regions.
fn cursor_wrap<'a>(
    app: &App,
    field: TopBarField,
    el: Element<'a, Message>,
) -> Element<'a, Message> {
    let has_cursor = app.focused_region == Some(Region::TopBar(field))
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

/// The Reload/Restart action, if the current runtime phase has one
/// available right now — the one source both `view` (below) and
/// `regions::top_bar_fields`/`activation_message` read, so a disabled or
/// absent phase can never be reachable from one and not the other.
pub(crate) fn reload_or_restart(app: &App) -> Option<(Key, Message)> {
    match app.runtime_phase() {
        apimokka_model::RuntimeEffect::Reload
            if app.runtime_request_available(RuntimeAction::Reload) =>
        {
            Some((Key::BtnReload, Message::ReloadConfig))
        }
        apimokka_model::RuntimeEffect::Restart
            if app.runtime_request_available(RuntimeAction::Restart) =>
        {
            Some((Key::BtnRestart, Message::RestartServer))
        }
        _ => None,
    }
}

/// The Start/Stop server action's own message, gated the same way
/// `view`'s own `server_btn` is — `None` when it is not actionable right
/// now, the same "present always, inert when not applicable" shape the
/// fallback editor's `Revert`/`Save` already established.
pub(crate) fn start_stop_message(app: &App) -> Option<Message> {
    let server_action = if app.server_state == ServerState::Running {
        RuntimeAction::Stop
    } else {
        RuntimeAction::Start
    };
    app.runtime_request_available(server_action)
        .then_some(Message::StartStopServer)
}

/// MK-035 server state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum ServerState {
    #[default]
    Stopped,
    Starting,
    Running,
    Error,
}
impl ServerState {
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Stopped => "■",
            Self::Starting => "◔",
            Self::Running => "●",
            Self::Error => "!",
        }
    }
    pub fn label(self, app: &App) -> &'static str {
        match self {
            Self::Stopped => app.t(Key::StatusStopped),
            Self::Starting => app.t(Key::StatusStarting),
            Self::Running => app.t(Key::StatusRunning),
            Self::Error => app.t(Key::StatusError),
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    view_with_budget(app, name_budget_em(app))
}

/// `view` with the workspace name's budget as a parameter, so a test can sweep
/// it. Production calls `view`, which passes [`name_budget_em`].
pub(crate) fn view_with_budget(app: &App, name_budget_em: f32) -> Element<'_, Message> {
    // ── Identity: app name (label) + workspace name (button) ─────────────
    // These are separate: app name is static identity; workspace name opens
    // the workspace switcher menu.
    let app_label = text(app.t(Key::AppName)).size(size::SECTION);

    let ws_section: Option<Element<Message>> = if let Some(snap) = &app.snapshot {
        let chevron = if app.workspace_menu_open {
            "▲"
        } else {
            "▼"
        };
        let ws_btn = cursor_wrap(
            app,
            TopBarField::Switcher,
            button(
                row![
                    text(name_fit::fit(snap.identity.name.as_str(), name_budget_em))
                        .size(size::SECTION),
                    text(chevron)
                        .size(size::LABEL)
                        .color(theme::muted(&app.theme())),
                ]
                .spacing(space::S1)
                .align_y(Alignment::Center),
            )
            .on_press(Message::ToggleWorkspaceMenu)
            .padding(Padding::from([space::S1, space::S2]))
            .style(iced::widget::button::text)
            .into(),
        );
        Some(
            row![
                text("·")
                    .size(size::SECTION)
                    .color(theme::muted(&app.theme())),
                ws_btn,
            ]
            .spacing(space::S2)
            .align_y(Alignment::Center)
            .into(),
        )
    } else {
        None
    };

    // ── Status chips ──────────────────────────────────────────────────────
    let save_label = if app.dirty_count > 0 {
        format!("{} ({})", app.t(Key::StatusUnsaved), app.dirty_count)
    } else {
        app.t(Key::StatusSaved).to_string()
    };
    let save_glyph = if app.dirty_count > 0 { "●" } else { "✓" };
    let server_label = app.server_state.label(app).to_string();
    let server_chip = chip(app.server_state.glyph().to_string(), server_label);
    let save_chip = chip(save_glyph.to_string(), save_label);
    let phase = app.runtime_phase();
    let phase_chip: Option<Element<'_, Message>> = match phase {
        apimokka_model::RuntimeEffect::None => None,
        apimokka_model::RuntimeEffect::Reload => Some(chip(
            "↻".into(),
            app.t(if app.server_state == ServerState::Stopped {
                Key::StatusReloadOnStart
            } else {
                Key::StatusReloadPending
            })
            .into(),
        )),
        apimokka_model::RuntimeEffect::Restart => Some(chip(
            "⏻".into(),
            app.t(if app.server_state == ServerState::Stopped {
                Key::StatusRestartOnStart
            } else {
                Key::StatusRestartRequired
            })
            .into(),
        )),
    };

    // ── Action buttons ────────────────────────────────────────────────────
    let save_btn = cursor_wrap(
        app,
        TopBarField::SaveAll,
        action_btn(app.t(Key::BtnSaveAll), Message::Save, app.dirty_count > 0),
    );
    let config_btn: Option<Element<'_, Message>> = reload_or_restart(app).map(|(key, msg)| {
        cursor_wrap(
            app,
            TopBarField::ReloadOrRestart,
            action_btn(app.t(key), msg, true),
        )
    });
    let srv_label = match app.server_state {
        ServerState::Running => app.t(Key::BtnStopServer),
        _ => app.t(Key::BtnStartServer),
    };
    let server_btn = cursor_wrap(
        app,
        TopBarField::StartStop,
        action_btn(
            srv_label,
            Message::StartStopServer,
            start_stop_message(app).is_some(),
        ),
    );

    // `extend` adds zero or one child: an absent chip or button leaves no gap.
    let bar = row![app_label]
        .extend(ws_section)
        .push(Space::new().width(space::S4))
        .push(server_chip)
        .extend(phase_chip)
        .push(save_chip)
        .push(Space::new().width(Length::Fill))
        .push(save_btn)
        .extend(config_btn)
        .push(server_btn)
        .spacing(space::S2)
        .align_y(Alignment::Center);

    container(bar)
        .width(Length::Fill)
        .padding(Padding::from([space::S3, space::S5]))
        .style(theme::panel_style)
        .into()
}

fn chip(glyph: String, label: String) -> Element<'static, Message> {
    container(
        row![text(glyph).size(size::LABEL), text(label).size(size::LABEL),]
            .spacing(space::S1)
            .align_y(Alignment::Center),
    )
    .padding(Padding::from([4.0, 10.0]))
    .style(theme::chip_style)
    .into()
}

fn action_btn<'a>(label: &'a str, msg: Message, enabled: bool) -> Element<'a, Message> {
    let b = button(text(label).size(size::LABEL)).padding(Padding::from(pad::BUTTON));
    if enabled {
        b.on_press(msg).into()
    } else {
        b.into()
    }
}
