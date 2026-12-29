//! One puzzle: moving, marking and drawing.
use crate::{
    board::{Line, Mark},
    pause::Pause,
    puzzle::{Clue, numbers_of},
    *,
};

const BOARD_SIZE: f32 = 280.0; // every board is this wide, so small ones have large squares
const BOARD: Vec2 = Vec2 { x: 146.0, y: 150.0 }; // its top left corner, with room for the numbers
const NUMBER_HEIGHT: f32 = 23.0;
const SIDE: i32 = 446; // where the words beside the board start
const SIDE_WIDTH: i32 = 176;
const SAVE_AFTER: u32 = 120; // updates without a change, so that not every square goes to the card

const PAPER: Color = rgb(38, 44, 72);
const STRIPE: Color = rgb(24, 28, 48);
const LINES: Color = rgb(84, 92, 128);

pub struct Play {
    number: usize,
    puzzle: Puzzle,
    pub board: Board,
    pub x: i32,
    pub y: i32,
    /// What the held button does to every square on its way. Nothing for a button that went down before this scene opened.
    brush: Option<Mark>,
    /// Updates until the board is saved, or 0 when it is saved already.
    save_in: u32,
    pub solved: bool,
}

impl Default for Play {
    fn default() -> Play {
        Play::new(0)
    }
}

impl Play {
    pub fn new(number: usize) -> Play {
        let puzzle = puzzle::all().swap_remove(number);
        let board = Board::load(&puzzle);
        let solved = board.is_solved();
        Play { number, puzzle, board, x: 0, y: 0, brush: None, save_in: 0, solved }
    }

    /// The same puzzle with an empty board, also on the card.
    pub fn from_the_start(number: usize) -> Play {
        let mut play = Play::new(number);
        play.board.clear(&play.puzzle);
        play.board.save();
        play.solved = false;
        play
    }

    fn move_cursor(&mut self) {
        let (across, down) = (menu_x(), menu_y());
        if across != 0 || down != 0 {
            self.x = (self.x + across).rem_euclid(self.puzzle.width());
            self.y = (self.y + down).rem_euclid(self.puzzle.height());
            play(STEP);
        }
    }

    /// The first square decides what a button does: on a filled one, A makes squares empty.
    fn choose_brush(&mut self) {
        if !held(A) && !held(B) {
            self.brush = None;
        }
        for (button, mark) in [(A, Mark::Filled), (B, Mark::Crossed)] {
            if just_pressed(button) {
                let is_there = self.board.get(self.x, self.y) == mark;
                self.brush = Some(if is_there { Mark::Empty } else { mark });
            }
        }
    }

    fn paint(&mut self) {
        let Some(mark) = self.brush else { return };
        if self.board.set(self.x, self.y, mark, &self.puzzle) {
            play(if held(A) { FILL } else { CROSS });
            self.save_in = SAVE_AFTER;
            self.solved = self.board.is_solved();
        }
    }

    fn save_when_quiet(&mut self) {
        if self.save_in > 0 {
            self.save_in -= 1;
            if self.save_in == 0 {
                self.board.save();
            }
        }
    }

    fn save_now(&mut self) {
        self.save_in = 0;
        self.board.save();
    }
}

impl Scene for Play {
    fn update(&mut self) {
        if self.solved {
            if just_pressed(A) || just_pressed(START) {
                go(Title::at(self.number));
            } else if just_pressed(X) {
                go(Play::from_the_start(self.number));
            }
            return;
        }

        // In this order, a move in the same moment as a press still marks the square where the player was.
        self.choose_brush();
        self.paint();
        self.move_cursor();
        self.paint();
        if self.solved {
            self.save_now();
            log!("solved {}", self.puzzle.name);
            play(SOLVED);
        } else if just_pressed(START) {
            self.save_now();
            open(Pause { number: self.number });
        }
        self.save_when_quiet();
    }

    fn draw(&self) {
        if self.solved {
            self.draw_picture();
            return;
        }
        self.draw_stripes();
        self.draw_squares();
        self.draw_lines();
        self.draw_cursor();
        self.draw_numbers();
        self.draw_help();
    }
}

impl Play {
    /// How wide a square is.
    fn square(&self) -> f32 {
        BOARD_SIZE / self.puzzle.width() as f32
    }

    fn size(&self) -> Vec2 {
        vec2(self.puzzle.width(), self.puzzle.height()) * self.square()
    }

    /// The top left corner of a square.
    fn corner(&self, x: i32, y: i32) -> Vec2 {
        BOARD + vec2(x, y) * self.square()
    }

    /// Lighter bands lead from the cursor to its numbers.
    fn draw_stripes(&self) {
        let square = self.square();
        let at = self.corner(self.x, self.y);
        rectangle(30, at.y, BOARD.x - 30.0, square, STRIPE);
        rectangle(at.x, 24, square, BOARD.y - 24.0, STRIPE);
    }

    fn draw_squares(&self) {
        let square = self.square();
        let size = self.size();
        rectangle(BOARD.x, BOARD.y, size.x, size.y, PAPER);
        for (x, y, mark) in self.board.each() {
            let at = self.corner(x, y);
            match mark {
                Mark::Empty => {}
                Mark::Filled => rectangle(at.x + 2.0, at.y + 2.0, square - 3.0, square - 3.0, GOLD),
                Mark::Crossed => draw_cross(at, square),
            }
        }
    }

    /// Every fifth line is thicker, which makes counting easier.
    fn draw_lines(&self) {
        let square = self.square();
        let size = self.size();
        for x in 0..=self.puzzle.width() {
            rectangle(BOARD.x + x as f32 * square, BOARD.y, thickness(x), size.y, LINES);
        }
        for y in 0..=self.puzzle.height() {
            rectangle(BOARD.x, BOARD.y + y as f32 * square, size.x, thickness(y), LINES);
        }
    }

    fn draw_cursor(&self) {
        let square = self.square();
        let at = self.corner(self.x, self.y);
        for (x, y, width, height) in [
            (0.0, 0.0, square, 3.0),
            (0.0, square - 2.0, square, 3.0),
            (0.0, 0.0, 3.0, square),
            (square - 2.0, 0.0, 3.0, square),
        ] {
            rectangle(at.x + x, at.y + y, width, height, SKY);
        }
    }

    fn draw_numbers(&self) {
        let square = self.square();
        for (y, words) in self.puzzle.row_words.iter().enumerate() {
            text_color(color_of(self.board.rows[y]));
            right!(BOARD.x - 10.0, BOARD.y + (y as f32 + 0.5) * square - 14.0, "{words}");
        }
        for (x, clue) in self.puzzle.columns.iter().enumerate() {
            text_color(color_of(self.board.columns[x]));
            for (above, number) in numbers_of(clue).iter().rev().enumerate() {
                let middle = BOARD.x + (x as f32 + 0.5) * square;
                center_at!(middle, BOARD.y - 28.0 - above as f32 * NUMBER_HEIGHT, "{number}");
            }
        }
    }

    /// The buttons, and in words what the row and the column of the cursor ask for.
    fn draw_help(&self) {
        text!(SIDE, 24, "Puzzle {}", self.number + 1);
        text_color(GRAY);
        text!(SIDE, 60, "A  fill");
        text!(SIDE, 86, "B  cross: empty");
        text!(SIDE, 112, "START  menu");
        let (row, column) = (self.y as usize, self.x as usize);
        self.explain(150, "This row", &self.puzzle.rows[row], self.puzzle.width(), self.board.rows[row]);
        self.explain(
            250,
            "This column",
            &self.puzzle.columns[column],
            self.puzzle.height(),
            self.board.columns[column],
        );
        text_color(GRAY);
        paragraph(SIDE, 350, SIDE_WIDTH, "Make all numbers green, and you see the picture.");
    }

    fn explain(&self, y: i32, which: &str, clue: &Clue, squares: i32, line: Line) {
        text_color(GRAY);
        text!(SIDE, y, "{which}");
        text_color(color_of(line));
        paragraph(SIDE, y + 26, SIDE_WIDTH, &words_for(clue, squares, line));
    }

    fn draw_picture(&self) {
        let square = self.square();
        title!(34, "{}", self.puzzle.name);
        let start = vec2(320, 260) - self.size() * 0.5;
        for (x, y, mark) in self.board.each() {
            if *mark == Mark::Filled {
                let at = start + vec2(x, y) * square;
                rectangle(at.x, at.y, square, square, GOLD);
            }
        }
        text_color(GRAY);
        center!(420, "Solved!  A  other puzzles    X  play again");
    }
}

fn draw_cross(at: Vec2, square: f32) {
    let (near, far) = (square * 0.3, square * 0.75);
    line(at + vec2(near, near), at + vec2(far, far), 2, GRAY);
    line(at + vec2(far, near), at + vec2(near, far), 2, GRAY);
}

fn thickness(line: i32) -> f32 {
    if line % 5 == 0 { 2.0 } else { 1.0 }
}

fn color_of(line: Line) -> Color {
    match line {
        Line::Open => OFF_WHITE,
        Line::Done => GREEN,
        Line::Wrong => RED,
    }
}

/// What the numbers of a line mean, such as "2, a gap, then 1".
pub fn words_for(clue: &Clue, squares: i32, line: Line) -> String {
    match (line, clue.as_slice()) {
        (Line::Done, _) => "Right!".to_string(),
        (Line::Wrong, _) => "Not right. Take a square away".to_string(),
        (_, []) => "None are filled".to_string(),
        (_, [all]) if *all == squares => "All of them are filled".to_string(),
        (_, [1]) => "1 is filled".to_string(),
        (_, [together]) => format!("{together} side by side are filled"),
        (_, [first, second]) => format!("{first}, a gap, then {second}"),
        (_, pieces) => {
            let words: Vec<String> = pieces.iter().map(|piece| piece.to_string()).collect();
            format!("{}, with gaps", words.join(", "))
        }
    }
}
