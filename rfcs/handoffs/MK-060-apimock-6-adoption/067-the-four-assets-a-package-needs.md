# Task 067 — the four assets a package needs, and the app id that is missing

**RFC:** none of its own; C6's packaging inputs, pulled forward into **C4** by the
owner's authorization 2026-12-19. **Written:** 2026-12-19, architect.
**Independent of tasks 065 and 066** — it touches no dependency and they touch
no asset, so run it in either order or alongside.

## Why now, when publication is still C6

The owner drafted a Flatpak manifest for Flathub and expects publication at
**0.11.0 or later**. Its `install` commands read four things from
`packaging/linux/` that **do not exist**, and those same four are what **AUR
preparation is held on**. Building them once serves both, and lets 0.11.0 be
*built* as a Flatpak locally — which proves the manifest — while submitting
nothing. **Nothing in this task publishes, tags, or uploads.**

**The application ID is `io.github.apimokka.apimokka`**, not the draft's
`io.github.nabbisen.apimokka`: for an `io.github.` ID the second component is the
GitHub owner, and the canonical remote is `apimokka/apimokka`. Every filename
below uses it.

## Do

### 1. The app id the window does not set — D-64

`crates/app/src/main.rs` calls `iced::application(..).run()` and sets no window
settings, so `window::settings::linux::PlatformSpecific::application_id` is
`String::default()` — **empty**. `iced_winit` passes that field to winit's
`with_name` on both Wayland and X11 (`conversion.rs:150-160`), and iced's own
doc says to *"select an application id that match the basename of the
application's .desktop file"*. Empty means a Wayland compositor cannot match our
window to a desktop file at all: generic icon in the bar, generic entry in the
switcher.

- Set it to `io.github.apimokka.apimokka` through the window settings.
- **One constant, one source.** The id is declared once and the `.desktop`
  file's basename must equal it; assert that at **compile time** with
  `include_str!` on the desktop file rather than at run time — we open no files.
  A rename of either then breaks the build, which is the point.
- Verify on this machine that the window reports the id (`niri msg windows`, or
  `xprop WM_CLASS` under X11) — a screenshot of the bar is not evidence.

### 2. `packaging/linux/io.github.apimokka.apimokka.desktop`

`Type=Application`, `Name=apimokka`, `Exec=apimokka`,
`Icon=io.github.apimokka.apimokka`, `Terminal=false`,
`Categories=Development;WebDevelopment;`, `StartupWMClass` equal to the id, and
`Keywords` worth typing (`mock;api;http;rest;apimock;`). `Comment` is **one
line and true today** — see §4 on what is true today.

### 3. `packaging/linux/io.github.apimokka.apimokka.metainfo.xml`

`<component type="desktop-application">` with: the id; `<name>`; `<summary>`;
`<metadata_license>CC0-1.0</metadata_license>`;
`<project_license>Apache-2.0</project_license>` — **check `Cargo.toml` and
`LICENSE`, do not copy that from here**; `<developer id="io.github.apimokka">`;
`<launchable type="desktop-id">`; `<content_rating type="oars-1.1"/>`;
`<url>` for homepage, bugtracker and vcs-browser; `<supports><control>keyboard`
and `pointing`; and a `<releases>` entry for **0.11.0 with the date left for the
tagging step to fill**, since the tag does not exist yet.

**No `<screenshots>`.** Flathub requires at least one at submission, and
submission is C6; C8 still has two pixel-moving tasks (D-35, D-56) ahead of it,
so any screenshot committed now is a screenshot regenerated later. Leave an XML
comment saying exactly that.

Validate with `appstreamcli validate` and report its output verbatim, warnings
included. A missing-screenshot warning is expected and is not a failure here.

### 4. The words, which are mine to constrain

The `Comment` and `<summary>`/`<description>` are the application's own claim
about itself, and at 0.11.0 **the application still has no file I/O, no
subprocess control and no network**. So the description carries the README's
scope line — no file I/O, no live server, nothing persisted — in plain words, and
promises nothing about opening a config or starting a server. Write it so that
**C6 deletes a paragraph rather than rewrites a lie**.

### 5. `packaging/linux/icons/hicolor/512x512/apps/io.github.apimokka.apimokka.png`

A 512×512 flat PNG, built from snora's own tokens — **no new colour is
invented**. The repository has never had an icon: `git log --all` for `*.ico`,
`*.svg`, `*logo*`, `*icon*` returns nothing, so there is no mark to inherit and
one cannot be derived from the design system alone. **Treat what you produce as
a placeholder and say so in the review request**; the mark itself is the owner's
decision, and I will put it to them with yours as the starting point. Keep it
under 100 KB.

## Do not

- Do not submit to Flathub, do not create a tag, do not add `--share=network` or
  any `--filesystem=` to the manifest draft, and do not copy the manifest into
  the repository — it stays the owner's file at
  `.git-exclude/tasks/owner/flathub-draft/` until C6.
- Do not generate `cargo-sources.json`. It is derived from `Cargo.lock` **at the
  tag**, and C4's own task 066 may still move the lockfile.
- Do not add a screenshot, a `<branding>` block, or an AppStream `<requires>`
  display-length constraint. The last one would claim a minimum window size we
  have not measured.

## Evidence I will check

1. Gate exit 0; CI green on six legs. The default six frames must still
   reproduce `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33` —
   the app id must not move a pixel.
2. The compile-time assertion in §1, and a mutation of it: rename the desktop
   file and show the build fails.
3. `appstreamcli validate` output, and `desktop-file-validate` on the `.desktop`.
4. The window's id read from the live compositor, as §1 says.
5. The icon at 512×512, with its byte size.

## What this does not finish

The Flatpak is not built here. Once these four exist I will decide whether
building it locally with `flatpak-builder` is C4's last task or the first of C6 —
it needs a network-enabled build host and a generated sources file, so it is a
different kind of work from everything above.
