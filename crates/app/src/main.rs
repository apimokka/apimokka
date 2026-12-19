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

/// The default window, plus the application id on Linux, where a compositor
/// uses it to find the `.desktop` file (icon, name in the switcher). Other
/// platforms have no such field.
fn window_settings() -> iced::window::Settings {
    #[allow(unused_mut)]
    let mut settings = iced::window::Settings::default();
    #[cfg(target_os = "linux")]
    {
        settings.platform_specific.application_id = app_id::APP_ID.to_string();
    }
    settings
}
