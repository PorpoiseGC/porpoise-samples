//! What every button does.
use super::words::*;
use porpoise::prelude::*;

const CONTROLS: [(&str, &str); 10] = [
    ("C", "Turn the console"),
    ("stick", "Down: closer. Up: further away"),
    ("R", "Pull it apart. Squeeze harder to go faster"),
    ("L", "Put it back together"),
    ("pad", "List of all parts. Right opens, left closes"),
    ("Z", "Hold it: C slides the view, stick points"),
    ("A", "Use the part: lid, power, disc, or pick it up"),
    ("Y", "Pick a part up, or put it down"),
    ("X", "See through the case"),
    ("B", "Let go of the part, or reset the view"),
];

pub fn draw() {
    let left = margin();
    rectangle(0, 0, page_width(), 480, SHADE);
    rounded(left - 6.0, 26.0, page_width() - 2.0 * left + 12.0, 394.0, 14.0, PANEL);
    large(left + 12.0, 34.0, LIGHT, "Controls");
    for (i, (name, what)) in CONTROLS.into_iter().enumerate() {
        let y = 82.0 + i as f32 * 33.0;
        button(left + 14.0, y - 1.0, name, 1.0);
        small(left + 64.0, y, LIGHT, what);
    }
    hint_row(&[("B", "Back")]);
}
