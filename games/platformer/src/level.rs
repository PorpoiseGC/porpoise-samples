//! The level, read from `assets/level.txt`. Each letter is a square of 32 by 32 pixels.
use crate::*;

pub const SIDE: i32 = 32;

const EARTH: char = '#';
const BRICKS: char = '=';
const COIN: char = 'o';
const SPIKE: char = '^';
const FLAG: char = 'F';
const GOAL_FLAG: char = 'G';
const START: char = '@';
const NOTHING: char = ' ';

const SPIKE_HEIGHT: f32 = 20.0; // spikes fill only the lower part of their square
const SPIKE_MARGIN: f32 = 5.0; // and not the sides

/// What the hero found in the squares they touch.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub coins: i32,
    pub hurt: bool,
    pub flag: Option<Point>,
    pub goal: bool,
}

pub struct Level {
    squares: Grid<char>,
    pub start: Point,
}

impl Level {
    pub fn from_text(text: &str) -> Level {
        let mut squares = Grid::from_text(text);
        let start = squares.each().find(|(_, _, square)| **square == START).map(|(x, y, _)| (x, y));
        let (x, y) = start.expect("the level needs an @ where the hero starts");
        squares.set(x, y, NOTHING);
        Level { squares, start: feet_on(x, y) }
    }

    pub fn width(&self) -> i32 {
        self.squares.width() * SIDE
    }

    pub fn height(&self) -> i32 {
        self.squares.height() * SIDE
    }

    pub fn coins(&self) -> i32 {
        self.squares.each().filter(|(_, _, square)| **square == COIN).count() as i32
    }

    /// Moves a box and stops it at walls.
    pub fn slide(&self, at: &mut Point, speed: &mut Point, half: Point) -> Touch {
        self.squares.slide(at, speed, half, SIDE, |square| is_wall(*square))
    }

    /// Looks at every square that the box touches, and takes the coins out.
    pub fn find(&mut self, at: Point, half: Point) -> Found {
        let mut found = Found::default();
        let (low, high) = (at - half, at + half);
        for y in square_of(low.y)..=square_of(high.y - 0.01) {
            for x in square_of(low.x)..=square_of(high.x - 0.01) {
                match self.squares.get(x, y) {
                    Some(&COIN) => {
                        self.squares.set(x, y, NOTHING);
                        found.coins += 1;
                    }
                    Some(&SPIKE) => found.hurt |= touches_spikes(low, high, x, y),
                    Some(&FLAG) => found.flag = Some(feet_on(x, y)),
                    Some(&GOAL_FLAG) => found.goal = true,
                    _ => {}
                }
            }
        }
        found
    }

    /// `home` is where the hero comes back; the flag there is green.
    pub fn draw(&self, view: Point, home: Point) {
        for (x, y, square) in self.squares.on_screen(view, SIDE) {
            let corner = point(x * SIDE, y * SIDE);
            let middle = corner + point(SIDE / 2, SIDE / 2);
            match *square {
                EARTH if self.is_open_above(x, y) => draw(GRASS.corner(), corner),
                EARTH => draw(SOIL.corner(), corner),
                BRICKS => draw(BRICK.corner(), corner),
                COIN => draw_coin(middle),
                SPIKE => draw(SPIKES.corner(), corner),
                FLAG if feet_on(x, y) == home => draw(FLAG_UP, corner + point(16, 0)),
                FLAG => draw(FLAG_DOWN, corner + point(16, 0)),
                GOAL_FLAG => draw(GOAL, corner + point(16, 0)),
                _ => {}
            }
        }
    }

    fn is_open_above(&self, x: i32, y: i32) -> bool {
        self.squares.get(x, y - 1) != Some(&EARTH)
    }
}

fn is_wall(square: char) -> bool {
    square == EARTH || square == BRICKS
}

fn square_of(place: f32) -> i32 {
    if place < 0.0 { -1 } else { place as i32 / SIDE }
}

/// Where the middle of the hero is when they stand in this square.
fn feet_on(x: i32, y: i32) -> Point {
    point(x * SIDE + SIDE / 2, (y + 1) * SIDE) - point(0, hero::HALF.y)
}

fn touches_spikes(low: Point, high: Point, x: i32, y: i32) -> bool {
    let (left, right) = ((x * SIDE) as f32 + SPIKE_MARGIN, ((x + 1) * SIDE) as f32 - SPIKE_MARGIN);
    let top = ((y + 1) * SIDE) as f32 - SPIKE_HEIGHT;
    high.x > left && low.x < right && high.y > top
}

/// A coin turns: it gets narrow and wide again.
fn draw_coin(at: Point) {
    const DEGREES_A_STEP: f32 = 4.0;
    let turn = (time() as f32 * DEGREES_A_STEP).cosine().abs();
    draw(COIN_DISC.size(4.0 + 20.0 * turn, 24.0), at);
}
