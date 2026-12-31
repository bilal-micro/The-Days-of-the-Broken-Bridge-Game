//! Width-aware runtime RTL word wrapping and visual reordering for
//! pre-shaped Arabic Presentation Forms-B strings.
use crate::generated::story_shaped as story;

fn mirror_bidi_char(c: char) -> char {
    match c {
        '«' => '»',
        '»' => '«',
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        _ => c,
    }
}

/// Reorder one logical-order shaped Arabic line into visual LTR order,
/// mirroring paired punctuation and keeping ASCII alphanumeric runs (and
/// numeric `.` / `:` / `/` / `-` separators flanked by alphanumerics) LTR.
pub fn reorder_rtl_line(logical_shaped: &str) -> String {
    let mut chars: Vec<char> = logical_shaped.chars().rev().map(mirror_bidi_char).collect();
    let is_num_sep = |c: char| matches!(c, '.' | ':' | '/' | '-');
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_alphanumeric() {
            let start = i;
            while i < chars.len() {
                let is_sep = is_num_sep(chars[i])
                    && i + 1 < chars.len()
                    && chars[i + 1].is_ascii_alphanumeric();
                if chars[i].is_ascii_alphanumeric() || is_sep {
                    i += 1;
                } else {
                    break;
                }
            }
            chars[start..i].reverse();
        } else {
            i += 1;
        }
    }
    chars.into_iter().collect()
}

/// Measure a string's advance width in pixels using baked MSDF metrics.
pub fn measure_px(text: &str, font_size_px: f32) -> f32 {
    story::measure_text_px(text, font_size_px)
}

/// Wrap a logical-order shaped string so each visual line fits within
/// `max_inner_width_px` at `font_size_px`. Explicit `\n` starts a new paragraph.
pub fn wrap_rtl_for_width(
    logical_shaped: &str,
    max_inner_width_px: f32,
    font_size_px: f32,
) -> Vec<String> {
    let space_w = story::glyph_advance(' ', font_size_px);
    let mut out = Vec::new();
    for para in logical_shaped.split('\n') {
        let mut cur = String::new();
        let mut cur_w = 0.0f32;
        for word in para.split_whitespace() {
            let word_w = measure_px(word, font_size_px);
            if cur.is_empty() {
                cur.push_str(word);
                cur_w = word_w;
            } else if cur_w + space_w + word_w <= max_inner_width_px {
                cur.push(' ');
                cur.push_str(word);
                cur_w += space_w + word_w;
            } else {
                out.push(reorder_rtl_line(&cur));
                cur.clear();
                cur.push_str(word);
                cur_w = word_w;
            }
        }
        if !cur.is_empty() {
            out.push(reorder_rtl_line(&cur));
        }
    }
    out
}

/// Partition `count` U+061F question marks into width-safe lines
/// containing strictly U+061F characters with exact total character count `count`.
pub fn wrap_qmarks_for_width(
    count: usize,
    max_inner_width_px: f32,
    font_size_px: f32,
) -> Vec<String> {
    if count == 0 {
        return Vec::new();
    }
    let q_adv = story::glyph_advance('\u{061F}', font_size_px).max(1.0);
    let per_line = ((max_inner_width_px / q_adv).floor() as usize).max(1);
    let mut out = Vec::with_capacity(count.div_ceil(per_line));
    let mut remaining = count;
    while remaining > 0 {
        let take = remaining.min(per_line);
        out.push("\u{061F}".repeat(take));
        remaining -= take;
    }
    out
}
