mod accelerator;
mod app;
mod app_id;
mod match_test;
mod message;
mod palette_commands;
mod regions;
mod screens;
mod selection;
mod shell;
mod theme;
mod widgets;

use app::App;

fn main() -> iced::Result {
    iced::application(App::new, App::update_and_dispatch, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .window(window_settings())
        .run()
}

/// The window's launch size: 1280×720. Not invented — the GUI rules name "a
/// fixed window size (1280×720 unless a test needs another)", and it is the
/// geometry of every frame this programme has graded, so a participant's first
/// sight of the application is the thing that was reviewed (task 082, D-58).
/// Before this the launch size was iced's own default, 1024×768.
const LAUNCH_SIZE: iced::Size = iced::Size::new(1280.0, 720.0);

/// The smallest the window may be made: 1040×700.
///
/// **Width, 1040 (task 084, D-35):** the smallest multiple of 16 at which the
/// *worst* reachable top bar still leaves the workspace name its whole budget of
/// 8 em (144 px). Measured headless, as `top_bar_name_tests.rs` re-measures on
/// every run, over both locales, the four server states and eight sequences of
/// the user's own actions (unsaved edits, a saved Reload, a saved Restart, and
/// combinations, up to 999 unsaved); the worst cell is English, server running,
/// a saved Restart pending and 999 unsaved, which needs 1029.3 px (1021.9 with
/// two-digit counts, which would have put the floor at 1024 with 2.1 px to
/// spare — three digits were taken as the worst so that the headroom is 10.7 px).
/// The previous 880 came from task 041's audit, which did not exercise a pending
/// chip together with the Reload/Restart button; task 083 did, and found the bar
/// leaving the name 2–48 px there.
///
/// **Height, 700:** unchanged from task 041; nothing in the measurement touched
/// the vertical.
const MIN_SIZE: iced::Size = iced::Size::new(1040.0, 700.0);

/// iced's default window, with a launch size and a floor of our own, plus the
/// application id on Linux, where a compositor uses it to find the `.desktop`
/// file (icon, name in the switcher). Everything else stays iced's default:
/// not maximised, not fullscreen, no position (the window manager places
/// windows), no maximum, and `resizable` stays true — the launch size is a
/// starting point, not a cage.
fn window_settings() -> iced::window::Settings {
    #[allow(unused_mut)]
    let mut settings = iced::window::Settings {
        size: LAUNCH_SIZE,
        min_size: Some(MIN_SIZE),
        ..iced::window::Settings::default()
    };
    #[cfg(target_os = "linux")]
    {
        settings.platform_specific.application_id = app_id::APP_ID.to_string();
    }
    settings
}

#[cfg(test)]
mod window_tests {
    use super::*;

    /// Task 082 (D-58): the numbers are pinned, as `app_id.rs` pins the desktop
    /// file, so none of them changes silently.
    #[test]
    fn the_window_launches_at_1280_by_720_with_a_floor_of_1040_by_700() {
        let w = window_settings();
        assert_eq!(w.size, iced::Size::new(1280.0, 720.0));
        assert_eq!(w.min_size, Some(iced::Size::new(1040.0, 700.0)));
    }

    #[test]
    fn the_window_is_still_resizable_and_nothing_else_is_imposed() {
        let w = window_settings();
        let d = iced::window::Settings::default();
        assert!(
            w.resizable,
            "a fixed launch size is a starting point, not a cage"
        );
        assert!(!w.maximized && !w.fullscreen, "the window manager decides");
        assert_eq!(w.max_size, None, "no maximum");
        assert_eq!(
            format!("{:?}", w.position),
            format!("{:?}", d.position),
            "no imposed position"
        );
        assert_eq!(w.decorations, d.decorations);
        assert_eq!(w.minimizable, d.minimizable);
    }

    /// Task 067 tied the packaging files to the id; nothing checked that the
    /// window is *given* it. (Found by mutation W9 in task 082.)
    #[cfg(target_os = "linux")]
    #[test]
    fn the_window_carries_the_application_id() {
        assert_eq!(
            window_settings().platform_specific.application_id,
            app_id::APP_ID
        );
    }

    #[test]
    fn the_floor_is_below_the_launch_size_so_the_window_opens_inside_it() {
        let w = window_settings();
        let min = w.min_size.unwrap();
        assert!(w.size.width >= min.width && w.size.height >= min.height);
    }
}
