//! Comet Courier: collect ten crystals before the time runs out, and mind the rocks.
use kit::{
    prelude::*,
    save::{Card, card, card_is_busy, read_again, save_again},
};

mod play;
mod rules;
mod stress;
#[cfg(test)]
mod tests;

pub use play::{Loading, Pause, Play, Results};
pub use stress::Stress;

assets!();
scenes!(Boot, Title, Options, Loading, Play, Pause, Results, Stress);

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];

/// The shared test waits for these lines.
fn say_card() {
    log!(
        "TRIAL save {}",
        match card() {
            Card::Fine => "ok",
            Card::Missing | Card::NotACard => "none",
            Card::NoSave => "new",
            Card::Full => "full",
            Card::Damaged => "damaged",
            _ => "failed",
        }
    );
}
fn say_row(menu: &Menu, last: &mut usize) {
    if menu.chosen() != *last {
        *last = menu.chosen();
        log!("TRIAL menu {last}");
    }
}
fn set_volumes() {
    music_volume(if load("music", true) { 0.6 } else { 0.0 });
    sound_volume(if load("sound", true) { 1.0 } else { 0.0 });
}
/// The ship on the title and behind the menus.
fn show_ship() {
    camera(Camera::new(place(0, 1.6, 5), place(0, 0.4, 0)));
    draw(SHIP.turn(time() as f32 * 0.6), place(0, 0.9, 0));
}

#[derive(Default)]
struct Boot {
    shown: u32,
}

impl Scene for Boot {
    fn enter(&mut self) {
        log!("TRIAL scene boot");
        say_card();
        log!("TRIAL best {}", load("best", 0));
        set_volumes();
        music(MUSIC);
    }
    fn update(&mut self) {
        self.shown += 1;
        if self.shown == 60 {
            fade_to(Title::default());
        }
    }
    fn draw(&self) {
        draw(LOGO, point(320, 240));
    }
}

#[derive(Default)]
struct Title {
    row: usize,
    reading: bool,
}

impl Scene for Title {
    fn enter(&mut self) {
        log!("TRIAL scene title");
    }

    fn update(&mut self) {
        if self.reading && !card_is_busy() {
            self.reading = false;
            say_card();
            log!("TRIAL best {}", load("best", 0));
            set_volumes();
        }
    }
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(300);
        menu.sounds(SELECT, SELECT);
        menu.start_at(load("row", 0));
        if menu.button("Play") {
            fade_to(Loading::default());
        }
        if menu.button("Options") {
            fade_to(Options::default());
        }
        if menu.button("Stress") {
            fade_to(Stress::default());
        }
        if menu.button("Reload save") {
            self.reading = true;
            read_again();
        }
        say_row(menu, &mut self.row);
    }
    fn draw(&self) {
        draw(LOGO, point(320, 90));
        show_ship();
        center!(436, "Best score {}", load("best", 0));
    }
}

struct Options {
    music: bool,
    sound: bool,
    rumble: bool,
    level: usize,
    row: usize,
    leaving: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            music: load("music", true),
            sound: load("sound", true),
            rumble: load("rumble", true),
            level: load("level", 1),
            row: 0,
            leaving: false,
        }
    }
}
impl Scene for Options {
    fn enter(&mut self) {
        log!("TRIAL scene options");
    }

    fn update(&mut self) {
        if pressed(B) {
            self.leaving = true;
            save_again();
        }
        if self.leaving && !card_is_busy() {
            self.leaving = false;
            say_card();
            fade_to(Title::default());
        }
    }
    fn menu(&mut self, menu: &mut Menu) {
        menu.sounds(SELECT, SELECT);
        if menu.toggle("Music", &mut self.music) {
            save("music", self.music);
            set_volumes();
            log!("TRIAL option music {}", self.music as i32);
        }
        if menu.toggle("Sound", &mut self.sound) {
            save("sound", self.sound);
            set_volumes();
            log!("TRIAL option sound {}", self.sound as i32);
        }
        if menu.toggle("Rumble", &mut self.rumble) {
            save("rumble", self.rumble);
            log!("TRIAL option rumble {}", self.rumble as i32);
        }
        if menu.pick("Difficulty", &mut self.level, &LEVELS) {
            save("level", self.level);
            log!("TRIAL option difficulty {}", self.level);
        }
        say_row(menu, &mut self.row);
    }
    fn draw(&self) {
        title!(120, "Options");
        center!(420, "B goes back");
    }
}
