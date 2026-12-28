//! Fits long text into a box. The kit writes one line at a time.
use kit::prelude::*;

/// Breaks text into lines that are at most this wide, between words where that is possible.
pub fn in_lines(text: &str, width: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_inclusive(' ') {
        if !fits(&lines[lines.len() - 1], word, width) {
            lines.push(String::new());
        }
        for letter in word.chars() {
            if !fits(&lines[lines.len() - 1], letter, width) {
                lines.push(String::new()); // one word that is wider than the box
            }
            let last = lines.len() - 1;
            lines[last].push(letter);
        }
    }
    lines
}

fn fits(line: &str, more: impl core::fmt::Display, width: f32) -> bool {
    line.is_empty() || SMALL.width(format_args!("{line}{more}")) <= width
}
