//! How everything looks.
mod backdrop;
mod console;
mod help;
mod intro;
mod list;
mod menu;
mod panel;
pub mod scenery;
mod words;

use crate::explorer::*;
use porpoise::prelude::*;
use words::*;

pub fn draw(explorer: &Explorer) {
    wide_screen(explorer.settings.wide);
    if explorer.mode == Mode::Intro {
        return intro::draw(explorer);
    }
    console::draw(explorer);
    let has_controller = connected() || explorer.still;
    if !has_controller {
        ask_for_controller();
    }
    match explorer.mode {
        Mode::Menu => return menu::draw(explorer),
        Mode::Help => return help::draw(),
        _ => {}
    }
    list::draw(explorer);
    panel::draw(explorer);
    if has_controller {
        panel::hints(explorer);
    }
    if explorer.intro.veil > 0.0 {
        intro::draw(explorer);
    } else if explorer.pointing {
        pointer(explorer.pointer_on_page());
    }
}

fn ask_for_controller() {
    let words = "Plug a controller into socket 1";
    let (middle, wide) = (page_width() / 2.0, width(words));
    rounded(middle - wide / 2.0 - 18.0, 40.0, wide + 36.0, 40.0, 14.0, PANEL);
    small(middle - wide / 2.0, 48.0, LIGHT, words);
}

fn pointer(at: Point) {
    let ring = crate::RING.corner().size(28.0, 28.0);
    draw_at(ring.tint(BLACK.fade(0.59)), at - point(13, 13));
    draw_at(ring.tint(LIGHT), at - point(14, 14));
    rectangle(at.x - 1.0, at.y - 1.0, 3, 3, LIGHT);
}
