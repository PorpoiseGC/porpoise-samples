//! What the player has marked so far.
use crate::{
    puzzle::{Puzzle, pieces},
    *,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Empty,
    Filled,
    /// The player is sure that nothing belongs here.
    Crossed,
}

pub struct Board {
    name: String,
    marks: Grid<Mark>,
    /// Which lines already have the right pieces.
    pub rows_done: Vec<bool>,
    pub columns_done: Vec<bool>,
}

impl Board {
    fn new(puzzle: &Puzzle) -> Board {
        let mut board = Board {
            name: puzzle.name.clone(),
            marks: Grid::new(puzzle.width(), puzzle.height(), Mark::Empty),
            rows_done: vec![],
            columns_done: vec![],
        };
        board.compare_with(puzzle);
        board
    }

    /// The board as it was left, or an empty one. It is kept under the name of the puzzle, so that puzzles can be added in between.
    pub fn load(puzzle: &Puzzle) -> Board {
        let mut board = Board::new(puzzle);
        let saved: Vec<u8> = load(&puzzle.name, vec![]);
        let squares = puzzle.width() * puzzle.height();
        if saved.len() == squares as usize {
            for (number, value) in saved.into_iter().enumerate() {
                let number = number as i32;
                board.marks.set(number % puzzle.width(), number / puzzle.width(), mark_from(value));
            }
            board.compare_with(puzzle);
        }
        board
    }

    pub fn save(&self) {
        let values: Vec<u8> = self.marks.each().map(|(_, _, mark)| *mark as u8).collect();
        save(&self.name, values);
    }

    pub fn each(&self) -> impl Iterator<Item = (i32, i32, &Mark)> {
        self.marks.each()
    }

    pub fn get(&self, x: i32, y: i32) -> Mark {
        self.marks.get(x, y).copied().unwrap_or(Mark::Empty)
    }

    /// Marks a square, and says whether that changed anything.
    pub fn set(&mut self, x: i32, y: i32, mark: Mark, puzzle: &Puzzle) -> bool {
        if self.get(x, y) == mark {
            return false;
        }
        self.marks.set(x, y, mark);
        self.compare_with(puzzle);
        true
    }

    pub fn clear(&mut self, puzzle: &Puzzle) {
        *self = Board::new(puzzle);
    }

    pub fn is_empty(&self) -> bool {
        self.each().all(|(_, _, mark)| *mark == Mark::Empty)
    }

    pub fn is_solved(&self) -> bool {
        self.rows_done.iter().chain(&self.columns_done).all(|done| *done)
    }

    fn compare_with(&mut self, puzzle: &Puzzle) {
        let filled = |x, y| self.get(x, y) == Mark::Filled;
        let (width, height) = (puzzle.width(), puzzle.height());
        let rows = (0..height).map(|y| pieces((0..width).map(|x| filled(x, y))) == puzzle.rows[y as usize]).collect();
        let columns =
            (0..width).map(|x| pieces((0..height).map(|y| filled(x, y))) == puzzle.columns[x as usize]).collect();
        self.rows_done = rows;
        self.columns_done = columns;
    }
}

/// The other way round than `mark as u8`.
fn mark_from(value: u8) -> Mark {
    match value {
        1 => Mark::Filled,
        2 => Mark::Crossed,
        _ => Mark::Empty,
    }
}
