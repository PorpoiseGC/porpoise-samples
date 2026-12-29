//! Everything around the game: the title, the pause menu and how it ends.
use crate::{BAT, KEY, Play, SLIME};
use porpoise::prelude::*;

const NO_TIME: u32 = 0; // nobody got out yet
const BEST: Saved<u32> = Saved::new("best", NO_TIME); // in seconds

#[derive(Default)]
pub struct Title;

impl Scene for Title {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(200);
        if menu.button("Play") {
            fade_to(Play::default());
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(70, "MAZE SHOOTER");
        center!(140, "Find the key, and get out of the cellar");
        draw(SLIME.frame(update_count() / 16 % 2, 2, 1).scale(1.5), vec2(75, 220));
        draw(BAT.frame(update_count() / 7 % 2, 2, 1).scale(1.5), vec2(565, 215));
        text_color(GRAY);
        center!(280, "Stick: walk        C-stick: look around");
        center!(308, "D-pad left and right: turn a quarter");
        center!(336, "A: shoot        START: pause");
        let best = BEST.load();
        if best != NO_TIME {
            text_color(GOLD);
            center!(396, "Fastest way out: {}", clock(best));
        }
    }
}

#[derive(Default)]
pub struct Pause;

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(270);
        if menu.button("Go on") {
            close();
        }
        if menu.button("Leave the cellar") {
            go(Title);
        }
    }

    fn draw(&self) {
        dim(0.6);
        title!(130, "Paused");
    }
}

#[derive(Default)]
pub struct Won {
    pub seconds: u32,
}

impl Scene for Won {
    fn enter(&mut self) {
        let best = BEST.load();
        if best == NO_TIME || self.seconds < best {
            BEST.save(self.seconds);
        }
        log!("out in {} seconds", self.seconds);
    }

    fn update(&mut self) {
        if just_pressed(A) {
            go(Title);
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(100, "FRESH AIR!");
        draw(KEY.scale(2.0), vec2(320, 225));
        center!(280, "You were out in {}", clock(self.seconds));
        center!(310, "Fastest way out: {}", clock(load("best", self.seconds)));
        text_color(GRAY);
        center!(390, "Press A");
    }
}

#[derive(Default)]
pub struct Lost;

impl Scene for Lost {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(270);
        if menu.button("Try again") {
            fade_to(Play::default());
        }
        if menu.button("Back to the title") {
            go(Title);
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(120, "SLIMED!");
        center!(200, "Slimes take three shots, bats only one");
    }
}

/// 75 seconds are 1:15.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
