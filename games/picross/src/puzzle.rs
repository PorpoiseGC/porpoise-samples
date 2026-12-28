//! The puzzles in `assets/puzzles.txt`: a name, then the picture with `#` for a filled square, then an empty line.
use crate::*;

pub struct Puzzle {
    pub name: String,
    pub rows: Vec<Clue>,
    pub columns: Vec<Clue>,
}

/// How long the filled pieces of one line are, in order. Empty lines have none.
pub type Clue = Vec<i32>;

pub fn all() -> Vec<Puzzle> {
    PUZZLES
        .split("\n\n")
        .filter_map(|text| text.trim().split_once('\n'))
        .map(|(name, picture)| read(name, picture))
        .collect()
}

fn read(name: &str, picture: &str) -> Puzzle {
    let picture = Grid::from_text(picture);
    let filled = |x, y| picture.get(x, y) == Some(&'#');
    let (width, height) = (picture.width(), picture.height());
    Puzzle {
        name: name.to_string(),
        rows: (0..height).map(|y| pieces((0..width).map(|x| filled(x, y)))).collect(),
        columns: (0..width).map(|x| pieces((0..height).map(|y| filled(x, y)))).collect(),
    }
}

impl Puzzle {
    pub fn width(&self) -> i32 {
        self.columns.len() as i32
    }

    pub fn height(&self) -> i32 {
        self.rows.len() as i32
    }
}

/// Counts the filled pieces of a line.
pub fn pieces(line: impl Iterator<Item = bool>) -> Clue {
    let mut found = vec![];
    let mut length = 0;
    for filled in line {
        if filled {
            length += 1;
        } else if length > 0 {
            found.push(length);
            length = 0;
        }
    }
    if length > 0 {
        found.push(length);
    }
    found
}
