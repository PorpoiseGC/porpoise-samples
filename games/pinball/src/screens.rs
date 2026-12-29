//! The title, the pause menu and the end of a game.
use crate::{BALL, Play, SHIP, rules::SHIPS, table::Table};
use porpoise::prelude::*;

pub const BEST: Saved<i32> = Saved::new("best", 0);

/// A table on the SD card is used instead of our own, so anybody can draw one.
const TABLE_ON_CARD: &str = "storm-harbour/layout.txt";

pub struct Title {
    reading: Pending,
    table: Table,
    /// What is wrong with the table on the card.
    trouble: Option<String>,
}

impl Default for Title {
    fn default() -> Title {
        Title { reading: read_file(TABLE_ON_CARD), table: crate::own_table(), trouble: None }
    }
}

impl Scene for Title {
    fn update(&mut self) {
        let Some(Ok(text)) = self.reading.take() else { return };
        match Table::read(&String::from_utf8_lossy(&text)) {
            Ok(table) => {
                self.table = table;
                log!("the table is from the card");
            }
            Err(why) => self.trouble = Some(why),
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(216);
        if menu.button("Play") {
            fade_to(Play::on(self.table.clone()));
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(44, "STORM HARBOUR");
        for number in 0..SHIPS as u32 {
            let is_lit = update_count() / 20 % SHIPS as u32 == number;
            draw(SHIP.scale(1.5).tint(if is_lit { GOLD } else { OFF_WHITE }), vec2(170 + number * 60, 160));
        }
        text_color(GRAY);
        center!(278, "L and R: flippers        START: pause");
        center!(304, "Hold A and let go: launch the ball");
        center!(330, "B, left and right: push the table, but gently");
        text_color(GOLD);
        center!(376, "Best score {}", BEST.load());
        if let Some(trouble) = &self.trouble {
            text_color(RED);
            paragraph(60, 410, 520, trouble);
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
        menu.top(290);
        if menu.button("Go on") {
            close();
        }
        if menu.button("Give up") {
            go(Title::default());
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
            go(Title::default());
        }
    }

    fn draw(&self) {
        background(NIGHT);
        title!(90, "GAME OVER");
        draw(BALL.scale(1.6), vec2(320, 175));
        center!(210, "{} points", self.score);
        center!(240, "Best score {}", BEST.load());
    }
}
