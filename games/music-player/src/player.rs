//! The screen with the song that plays.
use crate::{
    song::{BARS, Song},
    *,
};

const JUMP: i32 = 10; // seconds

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
        if just_pressed(A) {
            self.song.pause(!self.song.paused);
        }
        if menu_x() != 0 {
            self.song.jump(menu_x() * JUMP);
            log!("jump to {}", self.song.seconds_heard());
        }
        if just_pressed(R) && self.has_next() {
            self.start(self.number + 1);
        }
        if just_pressed(L) {
            self.go_back();
        }
        if just_pressed(B) {
            close();
        }
    }

    /// The newest bar is at the right.
    fn draw_loudness(&self, area: Rect) {
        let step = area.width / BARS as f32;
        for bar in 0..BARS {
            let loud = self.song.loudness.before(self.song.heard(), BARS - bar);
            let height = 2.0 + (area.height - 2.0) * (loud * 1.8).min(1.0);
            let color = BLUE.mix(PINK, loud * 2.0);
            rectangle(area.x + bar as f32 * step, area.y + area.height - height, step - 2.0, height, color);
        }
    }

    fn draw_progress(&self, area: Rect) {
        let done = self.song.share() * area.width;
        rectangle(area.x, area.y, done, area.height, ACCENT);
        draw(KNOB, vec2(area.x + done, area.y + area.height / 2.0));
    }

    fn name(&self) -> &str {
        let name = self.songs.get(self.number).map_or("", |name| name.as_str());
        name.rsplit_once('.').map_or(name, |(name, _)| name)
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

    fn view(&mut self, ui: &mut Ui) {
        let song = &self.song;
        let button_a = if song.paused { "play" } else { "pause" };
        view!(ui, <column class="px-20 py-8 text-center text-gray">
            "Song {self.number + 1} of {self.songs.len()}"
            <title class="truncate">"{self.name()}"</title>
            "{song.describe()}"
            if let Some(problem) = song.problem {
                <text class="pt-16 text-orange">"{problem}"</text>
            } else {
                <space name="loudness" class="h-32" />
                <space class="h-8" />
                <space name="progress" class="h-2 bg-gray/40" />
                <row class="pt-2 text-white">
                    <text class="flex-1 text-left">"{minutes(song.seconds_heard())}"</text>
                    if song.paused { "Paused" }
                    <text class="flex-1 text-right">"{minutes(song.seconds())}"</text>
                </row>
            }
            <space class="flex-1" />
            "A {button_a}    Left and right: jump {JUMP} seconds"
            "L back    R next song    B folder"
        </column>);
    }

    fn draw(&self) {
        if self.song.problem.is_none() {
            self.draw_loudness(element_rect("loudness"));
            self.draw_progress(element_rect("progress"));
        }
    }
}

/// Seconds as 3:07.
pub fn minutes(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
