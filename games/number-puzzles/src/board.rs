//! What the player has marked so far.
use crate::{
    puzzle::{Clue, Puzzle, can_still_fit, pieces},
    *,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Empty,
    Filled,
    /// The player is sure that nothing belongs here.
    Crossed,
}

/// How one row or column stands, compared with its numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Line {
    Open,
    Done,
    /// However the player goes on, a square here has to become empty again.
    Wrong,
}

pub struct Board {
    name: String,
    marks: Grid<Mark>,
    pub rows: Vec<Line>,
    pub columns: Vec<Line>,
}

impl Board {
    fn new(puzzle: &Puzzle) -> Board {
        let mut board = Board {
            name: puzzle.name.clone(),
            marks: Grid::new(puzzle.width(), puzzle.height(), Mark::Empty),
            rows: vec![],
            columns: vec![],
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
        self.rows.iter().chain(&self.columns).all(|line| *line == Line::Done)
    }

    fn compare_with(&mut self, puzzle: &Puzzle) {
        let filled = |x, y| self.get(x, y) == Mark::Filled;
        let (width, height) = (puzzle.width(), puzzle.height());
        let row = |y| compare((0..width).map(|x| filled(x, y)).collect(), &puzzle.rows[y as usize]);
        let column = |x| compare((0..height).map(|y| filled(x, y)).collect(), &puzzle.columns[x as usize]);
        let (rows, columns) = ((0..height).map(row).collect(), (0..width).map(column).collect());
        self.rows = rows;
        self.columns = columns;
    }
}

fn compare(filled: Vec<bool>, clue: &Clue) -> Line {
    if pieces(filled.iter().copied()) == *clue {
        Line::Done
    } else if can_still_fit(&filled, clue) {
        Line::Open
    } else {
        Line::Wrong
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
