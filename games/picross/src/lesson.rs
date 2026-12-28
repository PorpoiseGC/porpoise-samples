//! How the game works, with one row as an example. It comes by itself before the very first puzzle.
use crate::{play::Play, *};

pub const LESSON_SEEN: Saved<bool> = Saved::new("lesson seen", false);

const EXAMPLE: &str = "##.#.";
const SQUARE: i32 = 44;
const TOP: i32 = 168;
const LEFT: i32 = 250;

/// The numbers under the example point at its pieces.
const POINTERS: [(i32, i32, &str); 2] = [(0, 2, "2"), (3, 1, "1")];

#[derive(Default)]
pub struct Lesson {
    /// The puzzle that starts afterwards.
    pub then: usize,
}

impl Scene for Lesson {
    fn update(&mut self) {
        if pressed(A) || pressed(START) {
            LESSON_SEEN.save(true);
            go(Play::new(self.then));
        } else if pressed(B) {
            go(Title::at(self.then));
        }
    }

    fn draw(&self) {
        title!(30, "How to play");
        center!(106, "Numbers say how many squares in a line are filled.");
        self.draw_example();
        ink(WHITE);
        center!(270, "2 1 means: 2 side by side, a gap, then 1.");
        center!(298, "Where they start is for you to find out.");
        center!(324, "The numbers above the board do the same for columns.");
        ink(GREEN);
        center!(362, "Green: this line is right");
        ink(RED);
        center!(388, "Red: this line cannot be right");
        ink(GREY);
        center!(430, "A  play        B  back");
    }
}

impl Lesson {
    fn draw_example(&self) {
        ink(WHITE);
        right!(LEFT - 14, TOP + 8, "2 1");
        for (number, square) in EXAMPLE.chars().enumerate() {
            let colour = if square == '#' { GOLD } else { rgb(38, 44, 72) };
            rectangle(LEFT + number as i32 * SQUARE, TOP, SQUARE - 3, SQUARE - 3, colour);
        }
        ink(GOLD);
        for (first, long, words) in POINTERS {
            rectangle(LEFT + first * SQUARE, TOP + SQUARE + 4, long * SQUARE - 3, 3, GOLD);
            center_at!(LEFT + first * SQUARE + long * SQUARE / 2, TOP + SQUARE + 14, "{words}");
        }
    }
}
