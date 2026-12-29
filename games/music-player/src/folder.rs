//! What is in one folder of the card. A folder in it opens as another scene on top, so B goes back to the same row.
use crate::{player::Player, song::explain, *};

const ROWS: usize = 10; // that fit on the screen
const ROW_HEIGHT: i32 = 30;
const FIRST_ROW: i32 = 96;
const PAGE: i32 = 5;

pub struct Folder {
    /// Empty for the card itself; otherwise it ends in `/`.
    path: String,
    reading: Pending<Vec<String>>,
    names: Vec<String>,
    chosen: usize,
    problem: Option<&'static str>,
}

/// The card itself.
impl Default for Folder {
    fn default() -> Folder {
        Folder::at(String::new())
    }
}

impl Folder {
    /// Asks for the names at once and not in `enter`, because Porpoise shows a new scene before it calls that.
    pub fn at(path: String) -> Folder {
        let reading = read_folder(&path);
        Folder { path, reading, names: Vec::new(), chosen: 0, problem: None }
    }

    fn read(&mut self) {
        self.problem = None;
        self.names.clear();
        self.reading = read_folder(&self.path);
    }

    fn receive(&mut self, names: Vec<String>) {
        self.names = songs_and_folders(names);
        self.chosen = 0;
        log!("folder /{} has {} rows", self.path, self.names.len());
    }

    fn move_by(&mut self, step: i32) {
        let last = self.names.len() as i32 - 1;
        self.chosen = (self.chosen as i32 + step).clamp(0, last.max(0)) as usize;
    }

    fn open_chosen(&self) {
        let Some(name) = self.names.get(self.chosen) else { return };
        if is_folder(name) {
            open(Folder::at(format!("{}{name}", self.path)));
            return;
        }
        let songs: Vec<String> = self.names.iter().filter(|name| !is_folder(name)).cloned().collect();
        let number = songs.iter().position(|song| song == name).unwrap_or(0);
        open(Player::new(self.path.clone(), songs, number));
    }

    /// The first row on the screen. The chosen one stays near the middle.
    fn first_shown(&self) -> usize {
        let furthest = self.names.len().saturating_sub(ROWS);
        self.chosen.saturating_sub(ROWS / 2).min(furthest)
    }

    /// All pictures first and then all words: the chip gets each group in one piece, and not one piece for each row.
    fn draw_rows(&self) {
        let first = self.first_shown();
        let chosen_y = FIRST_ROW + (self.chosen - first) as i32 * ROW_HEIGHT;
        let rows = || (0..ROWS as i32).map(|row| FIRST_ROW + row * ROW_HEIGHT).zip(&self.names[first..]);
        if !self.names.is_empty() {
            rectangle(40, chosen_y - 2, 560, ROW_HEIGHT - 2, OFF_WHITE.fade(0.12));
        }
        for (y, name) in rows() {
            draw(if is_folder(name) { FOLDER } else { NOTE }, vec2(60, y + 12));
        }
        self.draw_more_marks(first);
        for (y, name) in rows() {
            text_color(if y == chosen_y { ACCENT } else { OFF_WHITE });
            text!(82, y, "{}", truncate(name.trim_end_matches('/'), 500));
        }
    }

    /// Small marks say that the list goes on.
    fn draw_more_marks(&self, first: usize) {
        if first > 0 {
            draw(MORE.rotate(180.0), vec2(320, FIRST_ROW - 12));
        }
        if first + ROWS < self.names.len() {
            draw(MORE, vec2(320, FIRST_ROW + ROWS as i32 * ROW_HEIGHT + 6));
        }
    }
}

impl Scene for Folder {
    fn enter(&mut self) {
        accent(PINK);
    }

    fn update(&mut self) {
        match self.reading.take() {
            Some(Ok(names)) => self.receive(names),
            Some(Err(why)) => self.problem = Some(explain(why)),
            None => {}
        }
        self.move_by(menu_y() + menu_x() * PAGE);
        if just_pressed(A) {
            self.open_chosen();
        }
        if just_pressed(B) && !self.path.is_empty() {
            close();
        }
        if just_pressed(Y) {
            self.read();
        }
    }

    fn draw(&self) {
        text_color(SKY);
        text!(40, 34, "{}", truncate(&format!("SD card / {}", self.path.replace('/', " / ")), 560));
        rectangle(40, 66, 560, 2, GRAY.fade(0.5));
        text_color(OFF_WHITE);
        if let Some(problem) = self.problem {
            center!(200, "{problem}");
            center!(240, "Press Y to look again");
        } else if self.reading.is_busy() {
            center!(200, "Reading...");
        } else if self.names.is_empty() {
            center!(200, "There are no WAV files here");
        }
        self.draw_rows();
        text_color(GRAY);
        text!(40, 424, "A open    B back    Y read again");
    }
}

fn is_folder(name: &str) -> bool {
    name.ends_with('/')
}

/// Folders first, then WAV files, each by name. Other files are left out.
pub fn songs_and_folders(mut names: Vec<String>) -> Vec<String> {
    names.retain(|name| is_folder(name) || name.to_ascii_lowercase().ends_with(".wav"));
    names.sort_by_key(|name| (!is_folder(name), name.to_ascii_lowercase()));
    names
}
