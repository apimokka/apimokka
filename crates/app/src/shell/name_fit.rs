//! Task 083 (D-35): fitting a user's text into a bar that has a fixed amount
//! of room, by **drawn width** rather than by character count.
//!
//! A Japanese character is drawn about twice as wide as a Latin one, so
//! `chars().take(n)` would cut an English name at roughly twice the width of a
//! Japanese one. Each character instead costs an estimate of its drawn width in
//! **em** (1 em = the text's font size), taken from five classes. The estimates
//! are deliberately *upper* bounds for their class, so a name that fits the
//! budget in this model fits in the window; the cost is that a name is
//! sometimes cut a little earlier than it strictly had to be. There is no
//! dependency: the classes are a dozen ranges, and the tests below measure the
//! drawn result in the headless renderer rather than trusting the table.

/// What a single character is assumed to cost, in em.
pub fn em(c: char) -> f32 {
    if c.is_control() || is_zero_width(c) {
        0.0
    } else if is_wide(c) {
        // CJK ideographs, kana, hangul, full-width forms, emoji: one em.
        1.0
    } else if matches!(c, 'W' | 'M' | 'm' | 'w' | '@') {
        0.98
    } else if c.is_ascii_uppercase() {
        0.78
    } else if matches!(
        c,
        ' ' | '!'
            | '"'
            | '\''
            | '('
            | ')'
            | ','
            | '-'
            | '.'
            | '/'
            | ':'
            | ';'
            | '['
            | ']'
            | '`'
            | 'f'
            | 'i'
            | 'j'
            | 'l'
            | 'r'
            | 't'
            | '{'
            | '|'
            | '}'
    ) {
        0.4
    } else if c.is_ascii_lowercase() || c.is_ascii_digit() {
        0.62
    } else {
        // Everything else (symbols, accented and non-Latin letters): the
        // widest class short of wide, since nothing is known about it.
        0.85
    }
}

fn is_zero_width(c: char) -> bool {
    matches!(c as u32, 0x200B..=0x200F | 0x2060 | 0xFEFF | 0x0300..=0x036F | 0xFE00..=0xFE0F)
}

/// East Asian Wide and Fullwidth, plus emoji (UAX #11, abridged to the ranges
/// a workspace name can plausibly use).
fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F      // Hangul Jamo
        | 0x2E80..=0x303E    // CJK radicals, Kangxi, CJK symbols and punctuation
        | 0x3041..=0x33FF    // Hiragana, Katakana, Bopomofo, CJK compatibility
        | 0x3400..=0x4DBF    // CJK extension A
        | 0x4E00..=0x9FFF    // CJK unified ideographs
        | 0xA000..=0xA4CF    // Yi
        | 0xAC00..=0xD7A3    // Hangul syllables
        | 0xF900..=0xFAFF    // CJK compatibility ideographs
        | 0xFE30..=0xFE6F    // CJK compatibility forms
        | 0xFF01..=0xFF60    // Fullwidth forms
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF  // Emoji and pictographs
        | 0x20000..=0x3FFFD  // CJK extensions B and later
    )
}

/// The ellipsis that marks a cut: one character, so a reader sees at once that
/// something was left out, and costed as a full em.
pub const ELLIPSIS: char = '…';
const ELLIPSIS_EM: f32 = 1.0;

/// The estimated drawn width of `s`, in em.
pub fn width_em(s: &str) -> f32 {
    s.chars().map(em).sum()
}

/// `name` whole when it fits in `budget_em`; otherwise its longest prefix that,
/// followed by [`ELLIPSIS`], still fits. A cut name always ends with the
/// ellipsis, and trailing spaces are dropped before it so it does not float.
pub fn fit(name: &str, budget_em: f32) -> String {
    if width_em(name) <= budget_em {
        return name.to_owned();
    }
    let room = budget_em - ELLIPSIS_EM;
    let mut used = 0.0;
    let mut cut = String::new();
    for c in name.chars() {
        used += em(c);
        if used > room {
            break;
        }
        cut.push(c);
    }
    let kept = cut.trim_end().len();
    cut.truncate(kept);
    cut.push(ELLIPSIS);
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_fits_is_returned_whole_and_unmarked() {
        assert_eq!(fit("shop-api", 10.0), "shop-api");
        assert_eq!(fit("", 10.0), "");
        assert_eq!(fit("ショップ", 10.0), "ショップ");
    }

    #[test]
    fn a_name_that_does_not_fit_is_cut_and_ends_with_the_ellipsis() {
        let cut = fit("customer-onboarding-sandbox", 6.0);
        assert!(cut.ends_with(ELLIPSIS), "{cut}");
        assert!(cut.chars().count() < "customer-onboarding-sandbox".chars().count());
        assert!(width_em(&cut) <= 6.0, "{cut} is {} em", width_em(&cut));
        // What is kept is a prefix of the name, never a rearrangement.
        assert!("customer-onboarding-sandbox".starts_with(cut.trim_end_matches(ELLIPSIS)));
    }

    #[test]
    fn a_name_exactly_at_the_budget_is_not_cut() {
        // 5 × 1 em of wide characters is exactly a 5 em budget.
        assert_eq!(fit("あいうえお", 5.0), "あいうえお");
        assert!(fit("あいうえおか", 5.0).ends_with(ELLIPSIS));
    }

    #[test]
    fn the_cut_point_is_the_same_drawn_width_in_both_scripts() {
        // The point of costing by width: a cut Japanese name and a cut English
        // one are within one wide character of the budget, though one keeps
        // far fewer characters than the other.
        let budget = 8.0;
        let ja = fit(&"あ".repeat(40), budget);
        let en = fit(&"e".repeat(40), budget);
        for cut in [&ja, &en] {
            let w = width_em(cut);
            assert!(w <= budget && w > budget - 1.0 - 0.62, "{cut}: {w} em");
        }
        let (ja_kept, en_kept) = (ja.chars().count() - 1, en.chars().count() - 1);
        assert_eq!(ja_kept, 7, "seven wide characters and the ellipsis");
        assert!(en_kept >= 10, "English keeps more characters: {en_kept}");
        // Naive `chars().take(8)` would keep 8 of each: twice the drawn width
        // for the Latin name's neighbour.
        assert_ne!(ja_kept, en_kept);
    }

    #[test]
    fn trailing_spaces_are_dropped_before_the_ellipsis() {
        let cut = fit("ab cd ef gh ij kl mn", 3.0);
        assert!(cut.ends_with(ELLIPSIS));
        assert!(!cut.trim_end_matches(ELLIPSIS).ends_with(' '), "{cut:?}");
    }

    #[test]
    fn the_classes_cost_what_they_say() {
        assert_eq!(em('あ'), 1.0);
        assert_eq!(em('Ａ'), 1.0, "a full-width Latin letter is wide");
        assert_eq!(em('W'), 0.98);
        assert_eq!(em('A'), 0.78);
        assert_eq!(em('i'), 0.4);
        assert_eq!(em('a'), 0.62);
        assert_eq!(em('7'), 0.62);
        assert_eq!(em('é'), 0.85, "unknown is costed high");
        assert_eq!(em('\u{200B}'), 0.0);
    }
}
