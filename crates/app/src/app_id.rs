//! The application id: declared once, and tied to the packaging files at
//! compile time.
//!
//! A Wayland compositor matches a window to its `.desktop` file by this id, and
//! iced says to choose one that is the file's basename. We open no files at run
//! time, so the tie is made by the compiler: both packaging files are named
//! from [`app_id!`] and read with `include_str!`, so renaming either the id or
//! a file breaks the build. The assertions below also check what the files say.

/// The one place the id is written. A macro rather than a `const` only because
/// `include_str!(concat!(..))` needs a literal, and this keeps the path derived
/// from the same text the window gets.
macro_rules! app_id {
    () => {
        "io.github.apimokka.apimokka"
    };
}

/// The id the window reports (`window::settings::PlatformSpecific::application_id`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub const APP_ID: &str = app_id!();

/// The desktop file, read at build time. Its name is derived from the id.
const DESKTOP_FILE: &str =
    include_str!(concat!("../../../packaging/linux/", app_id!(), ".desktop"));

/// The AppStream metainfo file, read at build time. Its name is derived from
/// the id.
const METAINFO_FILE: &str = include_str!(concat!(
    "../../../packaging/linux/",
    app_id!(),
    ".metainfo.xml"
));

/// Whether `haystack` contains `needle`; `const` so the assertions run in the
/// compiler.
const fn contains(haystack: &str, needle: &str) -> bool {
    let (h, n) = (haystack.as_bytes(), needle.as_bytes());
    if n.len() > h.len() {
        return false;
    }
    let mut start = 0;
    while start + n.len() <= h.len() {
        let mut i = 0;
        while i < n.len() && h[start + i] == n[i] {
            i += 1;
        }
        if i == n.len() {
            return true;
        }
        start += 1;
    }
    false
}

const _: () = {
    assert!(
        contains(DESKTOP_FILE, concat!("\nStartupWMClass=", app_id!(), "\n")),
        "the .desktop file's StartupWMClass must be the application id"
    );
    assert!(
        contains(DESKTOP_FILE, concat!("\nIcon=", app_id!(), "\n")),
        "the .desktop file's Icon must be the application id"
    );
    assert!(
        contains(METAINFO_FILE, concat!("<id>", app_id!(), "</id>")),
        "the metainfo's <id> must be the application id"
    );
    assert!(
        contains(
            METAINFO_FILE,
            concat!(
                "<launchable type=\"desktop-id\">",
                app_id!(),
                ".desktop</launchable>"
            )
        ),
        "the metainfo's launchable must be the desktop file"
    );
};
