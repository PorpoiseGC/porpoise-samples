//! The puzzles in `assets/puzzles.txt`: a name, then the picture with `#` for a filled square, then an empty line.
use crate::*;

pub struct Puzzle {
    pub name: String,
    pub rows: Vec<Clue>,
    pub columns: Vec<Clue>,
    /// The numbers beside each row. They are made once, because every picture shows them.
    pub row_words: Vec<String>,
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
    let rows: Vec<Clue> = (0..height).map(|y| pieces((0..width).map(|x| filled(x, y)))).collect();
    Puzzle {
        name: name.to_string(),
        row_words: rows.iter().map(words_of).collect(),
        rows,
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

/// An empty line has the number 0.
pub fn numbers_of(clue: &Clue) -> &[i32] {
    if clue.is_empty() { &[0] } else { clue }
}

fn words_of(clue: &Clue) -> String {
    let words: Vec<String> = numbers_of(clue).iter().map(|number| number.to_string()).collect();
    words.join(" ")
}

/// Whether the filled squares of a line can still become what its numbers ask for, when more are filled.
pub fn can_still_fit(filled: &[bool], clue: &[i32]) -> bool {
    let Some((first, others)) = clue.split_first() else {
        return !filled.contains(&true);
    };
    let first = *first as usize;
    // The first piece starts at `start`. Nothing filled may be left behind it, and there must be a gap after it.
    for start in 0..=filled.len().saturating_sub(first) {
        let end = start + first;
        let fits_here = end <= filled.len() && filled.get(end) != Some(&true);
        if fits_here && can_still_fit(filled.get(end + 1..).unwrap_or(&[]), others) {
            return true;
        }
        if filled.get(start) == Some(&true) {
            return false;
        }
    }
    false
}
