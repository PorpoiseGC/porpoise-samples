//! The screens around the game: title, pause, won, and lost.
use crate::{play::draw_far_away, *};

pub const DAY: Color = rgb(98, 170, 224);
const SHADE: Color = rgb(24, 44, 78);
const UPDATES_A_SECOND: u32 = 60;
pub const BEST_TIME: Saved<u32> = Saved::new("best time", 0); // in updates

#[derive(Default)]
pub struct Title;

impl Scene for Title {
    fn enter(&mut self) {
        background(DAY);
        stop_music();
    }

    fn update(&mut self) {
        if just_pressed(A) || just_pressed(START) {
            go(Play::default());
        }
    }

    fn draw(&self) {
        draw_far_away(vec2(0, 0));
        draw_floor();
        panel(90, 290);
        title!(110, "COIN RUN");
        match BEST_TIME.load() {
            0 => center!(180, "Reach the golden flag"),
            best => center!(180, "Best time {}", clock(best)),
        }
        center!(230, "Run with the stick");
        center!(260, "Jump with A, and hold it to jump higher");
        text_color(GOLD);
        center!(320, "Press A to start");
    }
}

#[derive(Default)]
pub struct Pause;

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn update(&mut self) {
        if just_pressed(START) {
            close();
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        if menu.button("Go on") {
            close();
        }
        if menu.button("Start again") {
            go(Play::default());
        }
        if menu.button("Leave") {
            go(Title);
        }
    }

    fn draw(&self) {
        dim(0.6);
        title!(120, "Paused");
    }
}

#[derive(Default)]
pub struct Won {
    updates: u32,
    coins: i32,
    all_coins: i32,
    is_best: bool,
}

impl Won {
    pub fn new(updates: u32, coins: i32, all_coins: i32) -> Won {
        let best = BEST_TIME.load();
        Won { updates, coins, all_coins, is_best: best == 0 || updates < best }
    }
}

impl Scene for Won {
    fn enter(&mut self) {
        stop_music();
        play(WIN);
        if self.is_best {
            BEST_TIME.save(self.updates);
        }
    }

    fn update(&mut self) {
        if just_pressed(A) {
            go(Title);
        }
    }

    fn draw(&self) {
        draw_far_away(vec2(0, 0));
        draw_floor();
        panel(90, 270);
        title!(110, "YOU MADE IT");
        center!(180, "Coins {} of {}", self.coins, self.all_coins);
        center!(215, "Time {}", clock(self.updates));
        if self.is_best {
            text_color(GREEN);
            center!(250, "Your best time so far");
        }
        text_color(GOLD);
        center!(310, "Press A");
    }
}

#[derive(Default)]
pub struct TryAgain {
    pub coins: i32,
}

impl Scene for TryAgain {
    fn enter(&mut self) {
        stop_music();
    }

    fn update(&mut self) {
        if just_pressed(A) {
            go(Play::default());
        }
        if just_pressed(B) {
            go(Title);
        }
    }

    fn draw(&self) {
        draw_far_away(vec2(0, 0));
        draw_floor();
        panel(90, 240);
        title!(110, "NO HEARTS LEFT");
        center!(190, "You had {} coins", self.coins);
        text_color(GOLD);
        center!(270, "A: try again    B: title");
    }
}

/// A dark box behind words, so that they are easy to read.
fn panel(top: i32, height: i32) {
    rectangle(80, top, 480, height, SHADE.fade(0.8));
}

fn draw_floor() {
    const HALF_A_SQUARE: i32 = level::SIDE / 2;
    for x in 0..20 {
        draw(GRASS, vec2(x * level::SIDE + HALF_A_SQUARE, 400));
        draw(SOIL, vec2(x * level::SIDE + HALF_A_SQUARE, 432));
        draw(SOIL, vec2(x * level::SIDE + HALF_A_SQUARE, 464));
    }
}

/// Updates as minutes, seconds and tenths: 1:05.3
pub fn clock(updates: u32) -> String {
    let seconds = updates / UPDATES_A_SECOND;
    let tenths = updates % UPDATES_A_SECOND * 10 / UPDATES_A_SECOND;
    format!("{}:{:02}.{}", seconds / 60, seconds % 60, tenths)
}
