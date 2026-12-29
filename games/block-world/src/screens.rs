//! The title and the pause menu.
use crate::{LOGO, Play};
use porpoise::prelude::*;

const NO_SEED: u32 = 0;

#[derive(Default)]
pub struct Title;

impl Scene for Title {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(262);
        let seed = load("seed", NO_SEED);
        if seed != NO_SEED && menu.button("Go on in your world") {
            go(Play::new(seed));
        }
        if menu.button("Make a new world") {
            go(Play::new(random(1, 999_999) as u32));
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(60, "BLOCK WORLD");
        draw(LOGO, vec2(320, 180));
        text_color(GRAY);
        center!(346, "Stick: walk      C-stick: look      A: jump");
        center!(374, "R: dig      L: put a block      D-pad: which block");
        center!(402, "START: save and pause");
    }
}

#[derive(Default)]
pub struct Pause;

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(250);
        if menu.button("Go on") {
            close();
        }
        if menu.button("Leave this world") {
            go(Title);
        }
    }

    fn draw(&self) {
        dim(0.6);
        title!(120, "Paused");
        center!(190, "Your changes are saved to the memory card");
    }
}
