use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub(crate) const WHITESPACE: [char; 5] = [' ', '\t', '\n', '\r', '\x0c'];

pub(crate) fn trim_whitespace(text: &str) -> &str {
    text.trim_matches(WHITESPACE)
}

pub(crate) fn is_blank(text: &str) -> bool {
    trim_whitespace(text).is_empty()
}

pub fn width(text: &str) -> usize {
    text.graphemes(true).map(UnicodeWidthStr::width).sum::<usize>()
        + text.chars().filter(|&char| matches!(char, '\u{FF9E}' | '\u{FF9F}')).count()
}

pub fn grouped(count: impl std::fmt::Display) -> String {
    let text = count.to_string();
    let (sign, digits) = text.split_at(text.len() - text.trim_start_matches('-').len());
    let groups: Vec<_> = digits.as_bytes().rchunks(3).rev().map(String::from_utf8_lossy).collect();
    format!("{sign}{}", groups.join(","))
}

#[cfg(test)]
mod tests {
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::Style;

    #[test]
    fn a_width_is_the_cells_the_buffer_draws_text_in() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 40, 1));
        for text in ["ｶﾞ", "ﾊﾟ", "aﾞﾟb"] {
            let (drawn, _) = buffer.set_stringn(0, 0, text, 40, Style::default());
            assert_eq!(super::width(text), usize::from(drawn), "{text}");
        }
    }

    #[test]
    fn a_grouped_count_puts_a_comma_every_three_digits_after_its_sign() {
        let counts = [0, 999, 1000, 12_345, 1_234_567, -1234, -999].map(super::grouped);
        assert_eq!(counts, ["0", "999", "1,000", "12,345", "1,234,567", "-1,234", "-999"]);
    }
}
