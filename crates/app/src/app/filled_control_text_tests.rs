//! D-68 (task 075): no muted text inside a button that has a fill.
//!
//! `theme::muted` is guaranteed on the container surfaces (`muted_surfaces`),
//! not on a button's own fill; on the default (primary) button it measures
//! 1.36:1. The fixture in `theme/tests.rs` measures the pairings it lists;
//! this reads the source, so a *new* button that puts muted text on a filled
//! style fails the gate before anyone has to remember to list it.

use super::key_census::is_test_file;

/// Button styles that draw no fill of their own: a transparent wrapper
/// (`naked`, around a card the container styles already cover) or the
/// text-button style.
const NO_FILL: &[&str] = &["theme::naked", "iced::widget::button::text", "button::text"];

/// `(line, style arguments)` of every `button(...)` in `source` whose own
/// argument names `muted(`. Style arguments are those of the `.style(..)`
/// calls chained onto it; none means the default, primary-filled button.
fn muted_buttons(source: &str) -> Vec<(usize, Vec<String>)> {
    let production = source.split("#[cfg(test)]").next().unwrap();
    let bytes = production.as_bytes();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = production[from..].find("button(") {
        let start = from + at;
        from = start + "button(".len();
        // Not `radio_button(`, `my_button(` and so on.
        if start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
            continue;
        }
        let mut depth = 1usize;
        let mut end = from;
        while end < bytes.len() && depth > 0 {
            match bytes[end] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            end += 1;
        }
        if !production[start..end].contains("muted(") {
            continue;
        }
        // The chain after the call, to the end of the expression.
        let (mut depth, mut chain_end) = (0usize, end);
        while chain_end < bytes.len() {
            match bytes[chain_end] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' if depth == 0 => break,
                b')' | b']' | b'}' => depth -= 1,
                b',' | b';' if depth == 0 => break,
                _ => {}
            }
            chain_end += 1;
        }
        let chain = &production[end..chain_end];
        let mut styles = Vec::new();
        let mut rest = chain;
        while let Some(s) = rest.find(".style(") {
            let args = &rest[s + ".style(".len()..];
            let close = args.find(')').unwrap_or(args.len());
            styles.push(args[..close].trim().to_string());
            rest = &args[close..];
        }
        found.push((production[..start].matches('\n').count() + 1, styles));
    }
    found
}

#[test]
fn no_filled_button_carries_muted_text() {
    let mut offenders = Vec::new();
    let mut seen = 0;
    for (name, source) in &crate::app::tests_mk023::all_source_files() {
        if is_test_file(name, source) {
            continue;
        }
        for (line, styles) in muted_buttons(source) {
            seen += 1;
            if styles.is_empty() || !styles.iter().all(|s| NO_FILL.contains(&s.as_str())) {
                offenders.push(format!("{name}:{line} style {styles:?}"));
            }
        }
    }
    assert!(
        seen > 10,
        "the scan reads the tree it means to ({seen} sites)"
    );
    assert!(
        offenders.is_empty(),
        "muted text inside a button with a fill (D-68): {offenders:?}"
    );
}

#[test]
fn the_scan_sees_the_defect_it_was_written_for() {
    let old = r#"
        button(row![text(x), text(y).color(theme::muted(&t))])
            .on_press(Message::Undo)
            .padding(1),
    "#;
    assert_eq!(
        muted_buttons(old),
        vec![(2, vec![])],
        "default style = filled"
    );
    let fine = r#"
        button(text(y).color(theme::muted(&t))).style(theme::naked),
    "#;
    assert_eq!(
        muted_buttons(fine),
        vec![(2, vec!["theme::naked".to_string()])]
    );
}

#[test]
fn both_banner_shortcuts_use_the_button_foreground() {
    let (_, view) = crate::app::tests_mk023::all_source_files()
        .into_iter()
        .find(|(name, _)| name.ends_with("shell/view.rs"))
        .expect("shell/view.rs is in the tree");
    let production = view.split("#[cfg(test)]").next().unwrap();
    let mut sites = 0;
    let mut rest = production;
    while let Some(at) = rest.find("accelerator::display(") {
        sites += 1;
        // The shortcut's own text expression: from the call to its `.color(..)`.
        let tail = &rest[at..];
        let expression = &tail[..tail
            .find("),\n")
            .map_or(tail.len(), |i| i + 3)
            .max(150)
            .min(tail.len())];
        assert!(
            expression.contains(".color(theme::on_primary(") && !expression.contains("muted("),
            "a shortcut on a button must take the button's foreground: {expression}"
        );
        rest = &tail["accelerator::display(".len()..];
    }
    assert_eq!(sites, 2, "the Undo and the Redo button");
}
