//! Task 099: the premise of `scripts/ux/pointer-shield-proof.sh`, as a test.
//!
//! The proof needs a state in which a *stock-hover* control (a text input,
//! which paints a different border when hovered) lies under the logical point
//! (521, 572) where the owner's pointer was seen to rest, at 1280 x 720. It
//! found one on paper: in Guided Settings, nine Tabs from a fresh app reach the
//! `Port` stop, the cursor's snap scrolls the page by 0.67 of its overflow, and
//! the `Host` input then spans that point. If a layout change moves any of those,
//! the proof would report "nothing changed when the shield came down" and
//! someone would go looking for a pointer bug that is really a moved input; this
//! test says which premise broke instead.
//!
//! The point is not magic: it is the position the shield logged on the day. If
//! the pointer rests elsewhere the proof still works (it reads the position from
//! the shield's own log) but this particular state may no longer be under it.
//!
//! Boundary decision: single-responsibility — the one premise of the pointer
//! proof; it does not belong with the keyboard-reach or layout matrices, which
//! would then be about the rig.

use super::tests_headless::{SURFACES, Surface, inspect, setup, viewports};
use super::*;
use apimokka_i18n::Locale;
use apimokka_model::AudienceMode;
use iced::Size;

const POINTER: (f32, f32) = (521.0, 572.0);
const TABS_TO_PORT: usize = 9;

#[test]
fn nine_tabs_in_guided_settings_put_the_host_input_under_the_pointers_resting_point() {
    let _ = (SURFACES, Surface::Trace);
    let size = Size::new(1280.0, 720.0);
    let mut a = setup(
        Surface::Settings,
        Some(AudienceMode::Guided),
        Locale::En,
        ThemeChoice::Light,
    );
    let settings = |a: &App| {
        viewports(a, size)
            .into_iter()
            .find(|v| {
                v.id.as_deref()
                    .is_some_and(|i| i.contains("mk023-settings"))
            })
            .expect("the Settings scrollable is drawn")
    };
    let v = settings(&a);
    let max = (v.content.height - v.viewport.height).max(0.0);
    let host = inspect(&a, size)
        .items
        .into_iter()
        .find(|i| i.is_input && i.text == "127.0.0.1")
        .expect("the Host input is drawn");

    for _ in 0..TABS_TO_PORT {
        a.update(Message::TabPressed);
    }
    assert_eq!(
        a.focused_region,
        Some(crate::regions::Region::Settings(
            crate::regions::SettingsField::Port
        )),
        "{TABS_TO_PORT} Tabs from a fresh Guided Settings no longer reach Port"
    );
    let (_, y) = a
        .scroll_snap_target(true)
        .expect("the Port stop snaps the Settings page");
    let offset = y * max;
    let (px, py) = POINTER;
    assert!(
        host.bounds.x <= px && px <= host.bounds.x + host.bounds.width,
        "the Host input no longer spans x = {px}: {:?}",
        host.bounds
    );
    assert!(
        host.bounds.y - offset <= py && py <= host.bounds.y + host.bounds.height - offset,
        "after the snap ({offset:.0} px) the Host input spans y {:.0}..{:.0}, not {py}",
        host.bounds.y - offset,
        host.bounds.y + host.bounds.height - offset,
    );
}
