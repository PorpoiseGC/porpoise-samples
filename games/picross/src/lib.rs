//! Picross: numbers say how many squares in a row are filled, and together the squares make a picture.
use kit::prelude::*;

mod board;
mod pause;
mod play;
mod puzzle;
#[cfg(test)]
mod tests;

use board::Board;
use play::Play;
use puzzle::Puzzle;

assets!();
scenes!(Title, Play);

struct Title {
    puzzles: Vec<Puzzle>,
    /// What the list says about each puzzle.
    states: Vec<String>,
    first: usize,
}

impl Default for Title {
    fn default() -> Title {
        Title::at(0)
    }
}

impl Title {
    /// The list, with this puzzle chosen.
    fn at(first: usize) -> Title {
        let puzzles = puzzle::all();
        let states = puzzles.iter().map(state_of).collect();
        Title { puzzles, states, first }
    }
}

impl Scene for Title {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(176);
        menu.sounds(STEP, FILL);
        menu.start_at(self.first);
        for (number, puzzle) in self.puzzles.iter().enumerate() {
            let label = format!("{}.  {} x {}", number + 1, puzzle.width(), puzzle.height());
            if menu.button(format!("{label}   {}", self.states[number])) {
                go(Play::new(number));
            }
        }
    }

    fn draw(&self) {
        title!(40, "PICROSS");
        ink(GREY);
        center!(112, "Fill the squares that the numbers ask for");
        center!(410, "Up and down to choose, A to play");
    }
}

/// The name is a secret until the puzzle is solved.
fn state_of(puzzle: &Puzzle) -> String {
    let board = Board::load(puzzle);
    if board.is_solved() {
        puzzle.name.clone()
    } else if board.is_empty() {
        "new".to_string()
    } else {
        "started".to_string()
    }
}
