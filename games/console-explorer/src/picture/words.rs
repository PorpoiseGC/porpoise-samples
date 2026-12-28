//! Words, buttons and panels. Everything stays 36 pixels from the sides and 24 from the top and bottom, because a TV cuts off the edges.
use crate::{
    CROSS, DISC, NAMES, ROUND_LOW_LEFT, ROUND_LOW_RIGHT, ROUND_TOP_LEFT, ROUND_TOP_RIGHT, STICK, TRIGGER, WORDS,
};
use porpoise::{image::Image, prelude::*};

pub use porpoise::prelude::draw as draw_at;

pub const LIGHT: Colour = rgb(244, 245, 250);
pub const QUIET: Colour = rgb(182, 187, 206);
pub const AMBER: Colour = rgb(255, 196, 92);
pub const CURSOR: Colour = rgb(92, 82, 190);
pub const PANEL: Colour = Colour(0x12131ED6);
pub const CLEAR: Colour = Colour(0x12131E00);
pub const SHADE: Colour = Colour(0x0A0A125A);
const KEY: Colour = rgb(168, 172, 184);
const INK: Colour = rgb(24, 25, 34);

pub const LINE: f32 = 23.0;
pub const NAME_LINE: f32 = 35.0;
/// Where the row of hints at the bottom begins.
pub const HINTS: f32 = 480.0 - 24.0 - 26.0;

/// How far things stay from the sides. A wide page is squeezed by the TV, so there it is more.
pub fn margin() -> f32 {
    if page_width() > 640.0 { 48.0 } else { 36.0 }
}

pub fn small(x: f32, y: f32, colour: Colour, words: &str) -> f32 {
    WORDS.write(x, y, colour, words)
}
pub fn large(x: f32, y: f32, colour: Colour, words: &str) -> f32 {
    NAMES.write(x, y, colour, words)
}
pub fn width(words: &str) -> f32 {
    WORDS.width(format_args!("{words}"))
}
pub fn width_of_name(words: &str) -> f32 {
    NAMES.width(format_args!("{words}"))
}

/// A box with round corners.
pub fn rounded(x: f32, y: f32, wide: f32, high: f32, corner: f32, colour: Colour) {
    let (right, low) = (x + wide - corner, y + high - corner);
    let corners =
        [(ROUND_TOP_LEFT, x, y), (ROUND_TOP_RIGHT, right, y), (ROUND_LOW_LEFT, x, low), (ROUND_LOW_RIGHT, right, low)];
    for (quarter, x, y) in corners {
        picture(quarter, x, y, corner, corner, colour);
    }
    rectangle(x + corner, y, wide - 2.0 * corner, high, colour);
    rectangle(x, y + corner, corner, high - 2.0 * corner, colour);
    rectangle(right, y + corner, corner, high - 2.0 * corner, colour);
}

fn picture(image: Image, x: f32, y: f32, wide: f32, high: f32, colour: Colour) {
    draw_at(image.corner().size(wide, high).tint(colour), point(x, y));
}

/// A button as it looks on the controller, in its own colour. Returns where the next thing goes.
pub fn button(x: f32, y: f32, name: &str, solid: f32) -> f32 {
    const PALE: Colour = rgb(186, 190, 200);
    const DARK: Colour = rgb(40, 42, 52);
    const METAL: Colour = rgb(196, 200, 210);
    let plain = rgb(255, 255, 255);
    let (image, back, front) = match name {
        "A" => (DISC, rgb(46, 178, 140), Some(plain)),
        "B" => (DISC, rgb(214, 62, 66), Some(plain)),
        "X" | "Y" => (DISC, PALE, Some(DARK)),
        "L" | "R" => (TRIGGER, KEY, Some(DARK)),
        "Z" => (TRIGGER, rgb(104, 92, 200), Some(plain)),
        "C" => (DISC, rgb(240, 192, 60), Some(rgb(60, 44, 8))),
        "stick" => (STICK, METAL, None),
        "pad" => (CROSS, METAL, None),
        _ => {
            let wide = width(name) + 18.0;
            rounded(x, y + 1.0, wide, 23.0, 11.0, KEY.fade(solid));
            small(x + 9.0, y + 1.0, INK.fade(solid), name);
            return x + wide + 7.0;
        }
    };
    let (wide, high) = if matches!(name, "L" | "R" | "Z") { (31.0, 22.0) } else { (25.0, 25.0) };
    picture(image, x, y + (25.0 - high) / 2.0, wide, high, back.fade(solid));
    if let Some(front) = front {
        small(x + (wide - width(name)) / 2.0, y + 1.0, front.fade(solid), name);
    }
    x + wide + 7.0
}

/// A button and what it does.
pub fn hint(x: f32, y: f32, name: &str, what: &str) -> f32 {
    small(button(x, y, name, 1.0), y + 1.0, LIGHT, what) + 20.0
}

/// A whole row of them, at the bottom.
pub fn hint_row(hints: &[(&str, &str)]) {
    hints.iter().fold(margin(), |x, (name, what)| hint(x, HINTS, name, what));
}
