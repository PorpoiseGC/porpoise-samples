//! The title, the pause menu and the end of a game.
use crate::{BALL, BUMPER, BUMPER_LIT, Play};
use kit::prelude::*;

pub const BEST: Saved<i32> = Saved::new("best", 0);

#[derive(Default)]
pub struct Title;

impl Scene for Title {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(230);
        if menu.button("Play") {
            fade_to(Play::default());
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(60, "PINBALL");
        for i in 0..3 {
            let is_lit = time() / 20 % 3 == i;
            draw(if is_lit { BUMPER_LIT } else { BUMPER }, point(240 + i * 80, 160));
        }
        ink(GREY);
        center!(300, "L and R: flippers        START: pause");
        center!(328, "Hold A and let go: launch the ball");
        ink(GOLD);
        center!(390, "Best score {}", BEST.load());
    }
}

#[derive(Default)]
pub struct Pause;

impl Scene for Pause {
    fn see_through(&self) -> bool {
        true
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(290);
        if menu.button("Go on") {
            close();
        }
        if menu.button("Give up") {
            go(Title);
        }
    }

    fn draw(&self) {
        dim(0.7);
        title!(120, "Paused");
    }
}

#[derive(Default)]
pub struct Over {
    pub score: i32,
}

impl Scene for Over {
    fn enter(&mut self) {
        log!("game over with {} points", self.score);
        if self.score > BEST.load() {
            BEST.save(self.score);
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(300);
        if menu.button("Play again") {
            fade_to(Play::default());
        }
        if menu.button("Back to the title") {
            go(Title);
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(90, "GAME OVER");
        draw(BALL.scale(1.6), point(320, 175));
        center!(210, "{} points", self.score);
        center!(240, "Best score {}", BEST.load());
    }
}
