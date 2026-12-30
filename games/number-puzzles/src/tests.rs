use super::*;
use board::{Line, Mark};
use play::words_for;
use porpoise::testing::*;
use puzzle::{Clue, can_still_fit, pieces};

const HEART: [&str; 5] = [".#.#.", "#####", "#####", ".###.", "..#.."];
const LONG_ENOUGH: u32 = 130; // updates until a board is saved by itself

fn board() -> &'static Board {
    &current_scene::<Play>().board
}

/// Fills the heart as a player would, from the top left corner.
fn solve_heart() {
    for line in HEART {
        for square in line.chars() {
            if square == '#' {
                press(A);
            }
            press(RIGHT);
        }
        press(DOWN);
    }
}

/// Starts on the list as somebody who has played before.
fn start_on_list() {
    start(Title::default());
    LESSON_SEEN.save(true);
}

/// Whether the numbers alone lead to one picture, one line at a time and without guessing.
fn can_be_reasoned_out(puzzle: &Puzzle) -> bool {
    let (width, height) = (puzzle.width() as usize, puzzle.height() as usize);
    let mut known = vec![vec![None; width]; height];
    loop {
        let before = known.clone();
        for (y, clue) in puzzle.rows.iter().enumerate() {
            known[y] = what_is_sure(&known[y], clue);
        }
        for (x, clue) in puzzle.columns.iter().enumerate() {
            let column: Vec<_> = known.iter().map(|row| row[x]).collect();
            for (y, square) in what_is_sure(&column, clue).into_iter().enumerate() {
                known[y][x] = square;
            }
        }
        if known.iter().flatten().all(|square| square.is_some()) {
            return true;
        }
        if known == before {
            return false;
        }
    }
}

/// Tries every way to fill one line, and keeps what is the same in all that fit.
fn what_is_sure(line: &[Option<bool>], clue: &Clue) -> Vec<Option<bool>> {
    let mut fitting = (0..1u32 << line.len())
        .map(|bits| (0..line.len()).map(|place| bits >> place & 1 == 1).collect::<Vec<bool>>())
        .filter(|way| pieces(way.iter().copied()) == *clue)
        .filter(|way| way.iter().zip(line).all(|(square, known)| known.is_none_or(|known| known == *square)));
    let mut sure: Vec<_> = fitting.next().expect("no way fits the numbers").into_iter().map(Some).collect();
    for way in fitting {
        for (square, other) in sure.iter_mut().zip(way) {
            if *square != Some(other) {
                *square = None;
            }
        }
    }
    sure
}

it!("counts the pieces of a line", {
    let count = |line: &str| pieces(line.chars().map(|square| square == '#'));
    expect(count("##.#")).to_be(vec![2, 1]);
    expect(count("....")).to_be(vec![]);
    expect(count("####")).to_be(vec![4]);
    expect(count(".#.")).to_be(vec![1]);
});

it!("has puzzles that fit on the screen", {
    let puzzles = puzzle::all();
    expect(puzzles.len()).to_be(6);
    for puzzle in &puzzles {
        expect(puzzle.width()).to_be_less_than(11);
        expect(puzzle.height()).to_be_less_than(11);
        for clue in puzzle.rows.iter().chain(&puzzle.columns) {
            expect(clue.len()).to_be_less_than(6);
        }
    }
});

it!("has only puzzles that need no guessing", {
    for puzzle in puzzle::all() {
        assert!(can_be_reasoned_out(&puzzle), "{} needs a guess", puzzle.name);
    }
});

it!("explains the game before the first puzzle, and only then", {
    start(Title::default());
    press(DOWN);
    press(A);
    see("How to play");
    press(A);
    see("Puzzle 2");
    press(START);
    press(UP);
    press(A);
    press(A);
    see("Puzzle 2");
});

it!("knows when a line cannot become right any more", {
    let fits =
        |line: &str, clue: &[i32]| can_still_fit(&line.chars().map(|square| square == '#').collect::<Vec<_>>(), clue);
    expect(fits(".....", &[1, 1])).to_be(true);
    expect(fits("..#..", &[1, 1])).to_be(true);
    expect(fits(".###.", &[1, 1])).to_be(false);
    expect(fits(".##.#", &[2])).to_be(false);
    expect(fits("#...#", &[1, 1])).to_be(true);
    expect(fits("#.#.#", &[1, 1])).to_be(false);
    expect(fits("#....", &[])).to_be(false);
    expect(fits(".....", &[])).to_be(true);
    expect(fits("..#..", &[5])).to_be(true);
});

it!("says what is wrong as soon as it is", {
    start(Play::new(0));
    see("1, a gap, then 1");
    press(RIGHT);
    hold(A);
    press(RIGHT);
    press(RIGHT);
    release(A);
    expect(board().rows[0]).to_be(Line::Wrong);
    see("Not right.");
});

it!("puts every kind of clue into words", {
    let words = |clue: &[i32]| words_for(&clue.to_vec(), 5, Line::Open);
    expect(words(&[5])).to_be("All of them are filled".to_string());
    expect(words(&[3])).to_be("3 side by side are filled".to_string());
    expect(words(&[1, 2, 1])).to_be("1, 2, 1, with gaps".to_string());
    expect(words(&[])).to_be("None are filled".to_string());
});

it!("starts on the list and opens the chosen puzzle", {
    start_on_list();
    see("NUMBER PUZZLES");
    see("1.  5 x 5   new");
    press(DOWN);
    press(A);
    see("Puzzle 2");
});

it!("keeps the name of a puzzle secret until it is solved", {
    start_on_list();
    see("1.  5 x 5   new");
    dont_see("Heart");

    press(A);
    solve_heart();
    press(A);
    see("1.  5 x 5   Heart");
});

it!("fills a square with A, and empties it again", {
    start(Play::new(0));
    press(A);
    expect(board().get(0, 0)).to_be(Mark::Filled);
    hear(FILL);
    press(A);
    expect(board().get(0, 0)).to_be(Mark::Empty);
});

it!("crosses a square with B, and A fills it all the same", {
    start(Play::new(0));
    press(B);
    expect(board().get(0, 0)).to_be(Mark::Crossed);
    press(A);
    expect(board().get(0, 0)).to_be(Mark::Filled);
});

it!("marks every square on the way while a button is held", {
    start(Play::new(0));
    hold(A);
    press(RIGHT);
    press(RIGHT);
    release(A);
    press(RIGHT);
    for x in 0..3 {
        expect(board().get(x, 0)).to_be(Mark::Filled);
    }
    expect(board().get(3, 0)).to_be(Mark::Empty);
});

it!("goes round at the edges", {
    start(Play::new(0));

    press(LEFT);
    press(UP);
    press(A);
    expect(board().get(4, 4)).to_be(Mark::Filled);

    press(RIGHT);
    press(DOWN);
    press(A);
    expect(board().get(0, 0)).to_be(Mark::Filled);
});

it!("knows which lines are done", {
    start(Play::new(0));
    press(DOWN);
    hold(A);
    for _ in 0..4 {
        press(RIGHT);
    }
    release(A);
    expect(board().rows[1]).to_be(Line::Done);
    expect(board().rows[0]).to_be(Line::Open);
    see("Right!");
});

it!("shows the picture and its name when it is solved", {
    start(Play::new(0));
    solve_heart();
    see("Heart");
    see("Solved!");
    hear(SOLVED);
    press(A);
    see("1.  5 x 5   Heart");
});

it!("keeps a board that was started, also when the console goes off", {
    start(Play::new(1));
    press(A);
    LESSON_SEEN.save(true);
    wait(LONG_ENOUGH);
    restart(Title::default);
    see("2.  5 x 5   started");
    press(DOWN);
    press(A);
    expect(board().get(0, 0)).to_be(Mark::Filled);
});

it!("does nothing with the press that opened the puzzle", {
    start_on_list();
    hold(A);
    wait(10);
    expect(scene_name()).to_be("Play");
    expect(board().is_empty()).to_be(true);
});

it!("saves at once when the menu opens", {
    start(Play::new(1));
    press(B);
    press(START);
    see("Paused");
    restart(Title::default);
    see("2.  5 x 5   started");
});

it!("empties the board when asked", {
    start(Play::new(0));
    press(A);
    press(START);
    press(DOWN);
    press(A);
    expect(scene_name()).to_be("Play");
    expect(board().is_empty()).to_be(true);
    wait(5);
    restart(Title::default);
    see("1.  5 x 5   new");
});

it!("can be played without a memory card", {
    start(Play::new(0));
    with_card(CardStatus::Missing);
    solve_heart();
    see("Solved!");
    see("No memory card");
});
