//! The small map in the corner. It only shows where you have been.
use crate::{
    level::{Level, is_wall, square_of},
    player::Player,
};
use porpoise::prelude::*;

const SIZE: i32 = 6; // of a square, in pixels
const LEFT: i32 = 468;
const TOP: i32 = 36;
const SEEN: i32 = 1; // how many squares around you are drawn on it

pub struct Map {
    seen: Grid<bool>,
}

impl Map {
    pub fn new(level: &Level) -> Map {
        Map { seen: Grid::new(level.squares.width(), level.squares.height(), false) }
    }

    pub fn look_around(&mut self, at: Point) {
        let (x, y) = square_of(at);
        for down in -SEEN..=SEEN {
            for right in -SEEN..=SEEN {
                self.seen.set(x + right, y + down, true);
            }
        }
    }

    pub fn has(&self, x: i32, y: i32) -> bool {
        self.seen.get(x, y) == Some(&true)
    }

    pub fn draw(&self, level: &Level, player: &Player) {
        rectangle(LEFT - 4, TOP - 4, self.seen.width() * SIZE + 8, self.seen.height() * SIZE + 8, BLACK.fade(0.45));
        for (x, y, square) in level.squares.each() {
            if self.has(x, y) {
                rectangle(LEFT + x * SIZE, TOP + y * SIZE, SIZE, SIZE, colour(*square));
            }
        }
        let at = point(LEFT, TOP) + player.at * (SIZE as f32 / crate::level::SQUARE);
        line(at, at + player.ahead() * 7, 2, GOLD);
        rectangle(at.x - 2.0, at.y - 2.0, 4, 4, GOLD);
    }
}

fn colour(square: char) -> Colour {
    match square {
        'G' => ORANGE,
        'E' => WHITE,
        wall if is_wall(wall) => GREY,
        _ => NIGHT.mix(GREY, 0.3),
    }
}
