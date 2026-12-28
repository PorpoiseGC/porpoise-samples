//! The screen with the song that plays.
use crate::{
    fit,
    song::{BARS, Song},
    *,
};

const JUMP: i32 = 10; // seconds
const LEFT_EDGE: i32 = 80;
const WIDTH: i32 = 480;

#[derive(Default)]
pub struct Player {
    folder: String,
    songs: Vec<String>,
    number: usize,
    pub song: Song,
}

impl Player {
    pub fn new(folder: String, songs: Vec<String>, number: usize) -> Player {
        let mut new = Player { folder, songs, number, song: Song::default() };
        new.start(number);
        new
    }

    fn start(&mut self, number: usize) {
        self.number = number;
        if let Some(name) = self.songs.get(number) {
            self.song = Song::open(&format!("{}{name}", self.folder));
            log!("song {name}");
        }
    }

    fn has_next(&self) -> bool {
        self.number + 1 < self.songs.len()
    }

    /// Back to the start of this song, or to the one before when it has only just begun.
    fn go_back(&mut self) {
        const JUST_BEGUN: u32 = 3;
        let is_new = self.song.seconds_heard() < JUST_BEGUN || self.song.problem.is_some();
        self.start(if is_new { self.number.saturating_sub(1) } else { self.number });
    }

    fn listen_to_buttons(&mut self) {
        if pressed(A) {
            self.song.pause(!self.song.paused);
        }
        if menu_x() != 0 {
            self.song.jump(menu_x() * JUMP);
            log!("jump to {}", self.song.seconds_heard());
        }
        if pressed(R) && self.has_next() {
            self.start(self.number + 1);
        }
        if pressed(L) {
            self.go_back();
        }
        if pressed(B) {
            close();
        }
    }

    /// The newest bar is at the right.
    fn draw_loudness(&self) {
        const BOTTOM: f32 = 290.0;
        const HEIGHT: f32 = 130.0;
        const STEP: f32 = WIDTH as f32 / BARS as f32;
        for bar in 0..BARS {
            let loud = self.song.loudness.before(self.song.heard(), BARS - bar);
            let height = 2.0 + HEIGHT * (loud * 1.8).min(1.0);
            let colour = BLUE.mix(PINK, loud * 2.0);
            rectangle(LEFT_EDGE as f32 + bar as f32 * STEP, BOTTOM - height, STEP - 2.0, height, colour);
        }
    }

    fn draw_progress(&self) {
        const Y: i32 = 320;
        let done = self.song.share() * WIDTH as f32;
        rectangle(LEFT_EDGE, Y, WIDTH, 8, GREY.fade(0.4));
        rectangle(LEFT_EDGE, Y, done, 8, GOLD);
        draw(KNOB, point(LEFT_EDGE as f32 + done, Y + 4));
        text!(LEFT_EDGE, Y + 16, "{}", minutes(self.song.seconds_heard()));
        right!(LEFT_EDGE + WIDTH, Y + 16, "{}", minutes(self.song.seconds()));
        if self.song.paused {
            center!(Y + 16, "Paused");
        }
    }
}

impl Scene for Player {
    fn update(&mut self) {
        self.listen_to_buttons();
        self.song.update();
        if self.song.is_over() {
            log!("over");
            if self.has_next() {
                self.start(self.number + 1);
            } else {
                close();
            }
        }
    }

    fn draw(&self) {
        let name = self.songs.get(self.number).map_or("", |name| name.as_str());
        let name = name.rsplit_once('.').map_or(name, |(name, _)| name);
        ink(GREY);
        center!(34, "Song {} of {}", self.number + 1, self.songs.len());
        ink(GOLD);
        title!(62, "{}", fit(name, &BIG, 560.0));
        ink(GREY);
        center!(128, "{}", self.song.describe());
        if let Some(problem) = self.song.problem {
            ink(ORANGE);
            center!(220, "{problem}");
        } else {
            ink(WHITE);
            self.draw_loudness();
            self.draw_progress();
        }
        ink(GREY);
        center!(392, "A {}    Left and right: jump {JUMP} seconds", if self.song.paused { "play" } else { "pause" });
        center!(424, "L back    R next song    B folder");
    }
}

/// Seconds as 3:07.
pub fn minutes(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
