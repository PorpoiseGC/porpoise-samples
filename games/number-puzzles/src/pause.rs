//! The menu over a puzzle.
use crate::{play::Play, *};

pub struct Pause {
    pub number: usize,
}

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn update(&mut self) {
        if just_pressed(START) || just_pressed(B) {
            close();
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.sounds(STEP, FILL);
        if menu.button("Go on") {
            close();
        }
        if menu.button("Empty the board") {
            go(Play::from_the_start(self.number));
        }
        if menu.button("Other puzzles") {
            go(Title::at(self.number));
        }
    }

    fn draw(&self) {
        dim(0.85);
        title!(110, "Paused");
    }
}
