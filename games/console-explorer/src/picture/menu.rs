//! The menu.
use super::words::*;
use crate::{
    behaviour::menu::{PAGES, Row},
    explorer::*,
};
use porpoise::prelude::*;

const WIDE: f32 = 380.0;
const TOP: f32 = 40.0;

pub fn draw(explorer: &Explorer) {
    let x = margin();
    rectangle(0, 0, page_width(), 480, SHADE);
    rounded(x - 6.0, TOP - 10.0, WIDE + 12.0, 380.0, 14.0, PANEL);
    let page = explorer.row.page();
    tabs(x, page);
    for (i, row) in PAGES[page].1.iter().enumerate() {
        draw_row(explorer, *row, x, TOP + 46.0 + i as f32 * 35.0);
    }
    let what = if explorer.value(explorer.row).is_some() { "Change" } else { "Choose" };
    hint_row(&[("A", what), ("B", "Back")]);
}

/// The names of the pages, with the triggers that turn to them at the ends.
fn tabs(x: f32, page: usize) {
    let half = (WIDE - 88.0) / 2.0;
    for (i, (name, _)) in PAGES.iter().enumerate() {
        let (left, is_here) = (x + 44.0 + i as f32 * half, i == page);
        if is_here {
            rounded(left, TOP, half, 32.0, 11.0, rgb(60, 56, 108));
        }
        small(left + (half - width(name)) / 2.0, TOP + 5.0, if is_here { LIGHT } else { QUIET }, name);
        let (at, trigger) = if i == 0 { (x + 6.0, "L") } else { (x + WIDE - 38.0, "R") };
        button(at, TOP + 4.0, trigger, if is_here { 0.4 } else { 1.0 });
    }
}

fn draw_row(explorer: &Explorer, row: Row, x: f32, y: f32) {
    let is_here = row == explorer.row;
    if is_here {
        rounded(x, y - 3.0, WIDE, 31.0, 10.0, CURSOR);
    }
    small(x + 12.0, y, if is_here { LIGHT } else { QUIET }, row.name());
    let Some(value) = explorer.value(row) else { return };
    let wide = width(value);
    let at = x + WIDE - 26.0 - wide;
    small(at, y, LIGHT, value);
    if is_here {
        small(at - 15.0, y, LIGHT, "<");
        small(at + wide + 5.0, y, LIGHT, ">");
    }
}
