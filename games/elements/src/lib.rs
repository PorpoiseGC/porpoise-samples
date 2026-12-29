//! Elements: everything that can stand in a view, to look at and to copy from. The screens are in `views`.
use porpoise::prelude::*;

#[cfg(test)]
mod tests;

assets!();
scenes!(Elements);

const LEVELS: [&str; 3] = ["Easy", "Normal", "Hard"];
const MUSIC_ON: Saved<bool> = Saved::new("music", true);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Page {
    #[default]
    Buttons,
    Values,
    Layout,
    Lists,
}
const PAGES: [Page; 4] = [Page::Buttons, Page::Values, Page::Layout, Page::Lists];

#[derive(Default)]
struct Elements {
    page: Page,
    pressed: Option<&'static str>,
    has_key: bool,
    volume: i32,
    level: usize,
    names: Vec<String>,
}

impl Elements {
    fn press(&mut self, name: &'static str) {
        log!("pressed {name}");
        self.pressed = Some(name);
    }

    fn add_name(&mut self) {
        self.names.push(format!("Row {}", self.names.len() + 1));
    }

    fn turn_page(&mut self, step: i32) {
        self.page = PAGES[(self.page as i32 + step).rem_euclid(PAGES.len() as i32) as usize];
        play(STEP);
    }
}

impl Scene for Elements {
    fn enter(&mut self) {
        accent(PURPLE);
    }

    fn update(&mut self) {
        if just_pressed(L) {
            self.turn_page(-1);
        }
        if just_pressed(R) {
            self.turn_page(1);
        }
    }

    fn view(&mut self, ui: &mut Ui) {
        ui.sounds(STEP, STEP);
        ui.key(self.page as usize);
        view_file!(ui, "elements");
    }

    /// The view keeps a place free, and this draws in it.
    fn draw(&self) {
        if self.page == Page::Layout {
            let place = element_rect("own drawing");
            for (number, color) in [RED, GOLD, GREEN, SKY].into_iter().enumerate() {
                let height = place.height * (0.4 + 0.2 * number as f32);
                rectangle(place.x + number as f32 * 36.0, place.y + place.height - height, 30, height, color);
            }
        }
    }
}

/// The name of a page at the top. It is so small that its view stands right here.
struct Tab {
    page: Page,
    shown: bool,
}
impl Tab {
    fn view(self, ui: &mut Ui) {
        view!(ui, <text class="pb-1 text-gray border-accent" @class(["text-accent border-b-3" => self.shown])>
            "{self.page:?}"
        </text>);
    }
}

/// A box with a title. What stands inside `<x-card>` comes where its view says `<slot />`.
struct Card {
    title: &'static str,
}
impl Card {
    fn view(self, ui: &mut Ui, slot: impl FnOnce(&mut Ui)) {
        view_file!(ui, "card");
    }
}
