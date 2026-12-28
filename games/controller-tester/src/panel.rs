//! Draws the four controllers, each in a panel of its own.
//!
//! All boxes are drawn first, then all round things, then all words. The chip then gets three large pieces instead of dozens of small ones.
use crate::{
    DISC, PLAYERS, RING,
    seen::{PARTS, Seen, Sides},
};
use porpoise::{
    input::{Port, player},
    prelude::*,
};

const SIZE: Point = Point { x: 290.0, y: 178.0 };
const PANEL: Colour = rgb(24, 28, 48);
const UNUSED: Colour = rgb(58, 64, 92); // a part that nobody has tried yet
const WORKED: Colour = rgb(52, 124, 82); // a part that worked before
const ACTIVE: Colour = ACCENT; // a part that is used right now

const DISC_SIZE: f32 = 36.0;
const RING_SIZE: f32 = 64.0;

// Where the parts are, counted from the top left corner of the panel.
const STICK: Point = Point { x: 50.0, y: 90.0 };
const C_STICK: Point = Point { x: 164.0, y: 146.0 };
const LEFT_TRIGGER: Point = Point { x: 14.0, y: 38.0 };
const RIGHT_TRIGGER: Point = Point { x: 176.0, y: 38.0 };
const TRIGGER_WIDTH: f32 = 100.0;

/// The round buttons: which, its name, where its middle is, and how wide it is.
const ROUND: [(Button, &str, f32, f32, f32); 5] = [
    (A, "A", 232.0, 110.0, 36.0),
    (B, "B", 200.0, 126.0, 26.0),
    (X, "X", 266.0, 100.0, 26.0),
    (Y, "Y", 222.0, 76.0, 26.0),
    (START, "S", 144.0, 90.0, 26.0),
];

/// The square ones: which, and where the top left corner is.
const D_PAD: [(Button, f32, f32); 4] =
    [(UP, 109.0, 118.0), (DOWN, 109.0, 150.0), (LEFT, 93.0, 134.0), (RIGHT, 125.0, 134.0)];
const D_PAD_SIZE: f32 = 15.0;

pub fn draw_all(seen: &[Seen; PLAYERS]) {
    for number in 1..=PLAYERS {
        draw_box(number);
    }
    let there = || (1..=PLAYERS).filter(|number| player(*number).connected());
    for number in there() {
        draw_boxes(corner(number), player(number), &seen[number - 1]);
    }
    for number in there() {
        draw_round_parts(corner(number), player(number), &seen[number - 1]);
    }
    for number in there() {
        draw_words(corner(number), player(number), &seen[number - 1]);
    }
}

/// The top left corner of a panel: 1 and 2 above, 3 and 4 below.
fn corner(number: usize) -> Point {
    let (column, row) = ((number - 1) % 2, (number - 1) / 2);
    point(26 + column * 298, 58 + row * 184)
}

fn colour_of(active: bool, worked: bool) -> Colour {
    if active {
        ACTIVE
    } else if worked {
        WORKED
    } else {
        UNUSED
    }
}

fn draw_box(number: usize) {
    let at = corner(number);
    rectangle(at.x, at.y, SIZE.x, SIZE.y, PANEL);
    ink(if player(number).connected() { WHITE } else { GREY });
    text!(at.x + 14.0, at.y + 6.0, "Port {number}");
    if !player(number).connected() {
        right!(at.x + SIZE.x - 14.0, at.y + 6.0, "Empty");
    }
}

fn draw_boxes(at: Point, pad: &Port, seen: &Seen) {
    draw_trigger(at + LEFT_TRIGGER, pad.left, pad.held(L), seen.left && seen.button(L));
    draw_trigger(at + RIGHT_TRIGGER, pad.right, pad.held(R), seen.right && seen.button(R));
    for (button, x, y) in D_PAD {
        let colour = colour_of(pad.held(button), seen.button(button));
        rectangle(at.x + x, at.y + y, D_PAD_SIZE, D_PAD_SIZE, colour);
    }
    let z = colour_of(pad.held(Z), seen.button(Z));
    rectangle(at.x + 248.0, at.y + 58.0, 28, 20, z);
}

/// A bar that fills up. It gets the accent colour once the button at the end clicks.
fn draw_trigger(at: Point, pull: f32, clicks: bool, worked: bool) {
    rectangle(at.x, at.y, TRIGGER_WIDTH, 12, colour_of(false, worked));
    rectangle(at.x, at.y, TRIGGER_WIDTH * pull, 12, if clicks { ACTIVE } else { SKY });
}

fn draw_round_parts(at: Point, pad: &Port, seen: &Seen) {
    draw_stick(at + STICK, 64.0, pad.stick, &seen.stick, WHITE);
    draw_stick(at + C_STICK, 44.0, pad.c_stick, &seen.c_stick, ACCENT);
    for (button, _, x, y, width) in ROUND {
        let colour = colour_of(pad.held(button), seen.button(button));
        draw(DISC.scale(width / DISC_SIZE).tint(colour), at + point(x, y));
    }
}

/// A ring with a knob in it, and a mark at each side that turns green when the stick has been there.
fn draw_stick(middle: Point, width: f32, stick: Point, seen: &Sides, colour: Colour) {
    draw(RING.scale(width / RING_SIZE).tint(UNUSED), middle);
    let edge = width * 0.5 - 2.0;
    for (x, y, worked) in [(-1, 0, seen.left), (1, 0, seen.right), (0, -1, seen.up), (0, 1, seen.down)] {
        let mark = if worked { GREEN } else { UNUSED };
        draw(DISC.scale(0.25).tint(mark), middle + point(x, y) * edge);
    }
    draw(DISC.scale(0.4).tint(colour), middle + stick * (edge - 4.0));
}

fn draw_words(at: Point, pad: &Port, seen: &Seen) {
    ink(if seen.is_complete() { GREEN } else { WHITE });
    right!(at.x + SIZE.x - 14.0, at.y + 6.0, "{} of {PARTS}", seen.count());

    for (button, name, x, y, _) in ROUND {
        write_name(at + point(x, y), name, pad.held(button));
    }
    write_name(at + point(262, 68), "Z", pad.held(Z));
    write_name(at + point(126, 44), "L", false);
    write_name(at + point(164, 44), "R", false);

    ink(GREY);
    text!(at.x + 14.0, at.y + 134.0, "{} {}", percent(pad.stick.x), percent(-pad.stick.y));
    font(&TINY);
    text!(at.x + 14.0, at.y + 156.0, "raw {} {}", pad.raw.x, pad.raw.y); // before Porpoise evens it out, to find a worn stick
}

/// The name of a button with its middle at this place, dark while it lies on the accent colour.
fn write_name(at: Point, words: &str, active: bool) {
    ink(if active { NIGHT } else { WHITE });
    center_at!(at.x, at.y - SMALL.height as f32 * 0.5, "{words}");
}

fn percent(part: f32) -> i32 {
    (part * 100.0) as i32
}
