//! Comet Courier: collect ten crystals before the time runs out, and mind the rocks.
use porpoise::{
    prelude::*,
    save::{CardStatus, card_is_busy, card_status, read_again, save_again},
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

const MUSIC_ON: Saved<bool> = Saved::new("music", true);
const SOUND_ON: Saved<bool> = Saved::new("sound", true);
const RUMBLE_ON: Saved<bool> = Saved::new("rumble", true);
const LEVEL: Saved<usize> = Saved::new("level", 1);
const BEST: Saved<i32> = Saved::new("best", 0);

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];

/// The shared test waits for these lines.
fn say_card() {
    log!(
        "COMET save {}",
        match card_status() {
            CardStatus::Ready => "ok",
            CardStatus::Missing | CardStatus::WrongDevice => "none",
            CardStatus::NoSave => "new",
            CardStatus::Full => "full",
            CardStatus::Damaged => "damaged",
            _ => "failed",
        }
    );
}
fn say_row(menu: &Menu, last: &mut usize) {
    if menu.chosen() != *last {
        *last = menu.chosen();
        log!("COMET menu {last}");
    }
}
fn set_volumes() {
    music_volume(if MUSIC_ON.load() { 0.6 } else { 0.0 });
    sound_volume(if SOUND_ON.load() { 1.0 } else { 0.0 });
}
/// The ship on the title and behind the menus.
fn show_ship() {
    camera(Camera::new(vec3(0, 1.6, 5), vec3(0, 0.4, 0)));
    draw(SHIP.rotate(update_count() as f32 * 0.6), vec3(0, 0.9, 0));
}

#[derive(Default)]
struct Boot {
    shown: u32,
}

impl Scene for Boot {
    fn enter(&mut self) {
        log!("COMET scene boot");
        say_card();
        log!("COMET best {}", BEST.load());
        set_volumes();
        play_music(MUSIC);
    }
    fn update(&mut self) {
        self.shown += 1;
        if self.shown == 60 {
            fade_to(Title::default());
        }
    }
    fn draw(&self) {
        draw(LOGO, vec2(320, 240));
    }
}

#[derive(Default)]
struct Title {
    row: usize,
    reading: bool,
}

impl Scene for Title {
    fn enter(&mut self) {
        log!("COMET scene title");
    }

    fn update(&mut self) {
        if self.reading && !card_is_busy() {
            self.reading = false;
            say_card();
            log!("COMET best {}", BEST.load());
            set_volumes();
        }
    }
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(300);
        menu.sounds(SELECT, SELECT);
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
        draw(LOGO, vec2(320, 90));
        show_ship();
        center!(436, "Best score {}", BEST.load());
    }
}

#[derive(Default)]
struct Options {
    row: usize,
    leaving: bool,
}

impl Scene for Options {
    fn enter(&mut self) {
        log!("COMET scene options");
    }

    fn update(&mut self) {
        if just_pressed(B) {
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
        if menu.toggle("Music", MUSIC_ON) {
            set_volumes();
            log!("COMET option music {}", MUSIC_ON.load() as i32);
        }
        if menu.toggle("Sound", SOUND_ON) {
            set_volumes();
            log!("COMET option sound {}", SOUND_ON.load() as i32);
        }
        if menu.toggle("Rumble", RUMBLE_ON) {
            log!("COMET option rumble {}", RUMBLE_ON.load() as i32);
        }
        if menu.select("Difficulty", LEVEL, &LEVELS) {
            log!("COMET option difficulty {}", LEVEL.load());
        }
        say_row(menu, &mut self.row);
    }
    fn draw(&self) {
        title!(120, "Options");
        center!(420, "B goes back");
    }
}
