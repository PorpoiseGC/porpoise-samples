//! Web panel: a page from the console, with a lamp to switch and words to send to the TV. The player can answer.
use kit::{
    net::{Site, Visit},
    prelude::*,
};

mod form;
mod page;
#[cfg(test)]
mod tests;
mod words;

assets!();
scenes!(Panel);

const PORT: u16 = 80; // so that the address needs no number at its end
const LONGEST_MESSAGE: usize = 60; // letters

/// The colours of the lamp, by the names that the page uses.
const LAMPS: [(&str, Colour); 5] =
    [("off", rgb(48, 54, 80)), ("red", RED), ("gold", GOLD), ("green", GREEN), ("blue", BLUE)];

/// What the player can answer.
const REPLIES: [&str; 5] = ["Hello!", "Yes", "No", "Five more minutes", "Come and play"];

struct Panel {
    site: Site,
    lamp: usize,
    message: String,
    /// The answer that the page shows, and the one that the player looks at.
    reply: usize,
    chosen: usize,
}

impl Default for Panel {
    fn default() -> Self {
        Panel { site: Site::open(PORT), lamp: 0, message: String::new(), reply: 0, chosen: 0 }
    }
}

impl Scene for Panel {
    fn update(&mut self) {
        if let Some(visit) = self.site.visit() {
            self.answer(visit);
        }

        let step = menu_x();
        if step != 0 {
            self.chosen = (self.chosen as i32 + step).rem_euclid(REPLIES.len() as i32) as usize;
            play(STEP);
        }
        if pressed(A) {
            self.reply = self.chosen;
            play(SENT);
        }
    }

    fn draw(&self) {
        self.draw_address();
        self.draw_lamp();
        self.draw_message();
        self.draw_replies();
    }
}

impl Panel {
    /// Sends the page that was asked for. The buttons on the page ask for `/lamp` and `/message`.
    fn answer(&mut self, visit: Visit) {
        match visit.path.as_str() {
            "/" => visit.answer("text/html", page::main_page(self).as_bytes()),
            "/state" => visit.answer("text/plain", page::state(self).as_bytes()),
            "/lamp" => {
                self.switch_lamp(&visit.body);
                visit.answer("text/html", page::BACK.as_bytes());
            }
            "/message" => {
                self.take_message(&visit.body);
                visit.answer("text/html", page::BACK.as_bytes());
            }
            _ => visit.not_found(),
        }
    }

    fn switch_lamp(&mut self, form: &str) {
        let wanted = form::field(form, "colour").unwrap_or_default();
        if let Some(lamp) = LAMPS.iter().position(|(name, _)| *name == wanted) {
            self.lamp = lamp;
            log!("lamp {wanted}");
            play(ARRIVED);
        }
    }

    fn take_message(&mut self, form: &str) {
        let words = form::field(form, "words").unwrap_or_default();
        let one_line = words.replace(|letter: char| letter.is_control(), " ");
        self.message = one_line.trim().chars().take(LONGEST_MESSAGE).collect();
        log!("message {}", self.message);
        play(ARRIVED);
    }

    fn draw_address(&self) {
        title!(34, "Web panel");
        match self.site.address() {
            Ok(address) => {
                center!(104, "Open this on a phone in the same network:");
                ink(SKY);
                center!(134, "{address}");
            }
            Err(why) => {
                ink(ORANGE);
                center!(118, "{why}");
            }
        }
    }

    fn draw_lamp(&self) {
        let (_, colour) = LAMPS[self.lamp];
        draw(LAMP.tint(colour), point(100, 250));
        draw(SHINE, point(100, 250));
    }

    fn draw_message(&self) {
        rectangle(180, 190, 420, 120, rgb(24, 28, 48));
        ink(GREY);
        if self.message.is_empty() {
            text!(200, 200, "No message yet");
            return;
        }
        text!(200, 200, "Somebody says:");
        ink(WHITE);
        for (row, line) in words::in_lines(&self.message, 380.0).iter().take(3).enumerate() {
            text!(200, 228 + row * 26, "{line}");
        }
    }

    fn draw_replies(&self) {
        ink(GREY);
        center!(334, "Your answer: left and right to choose, A to send");
        ink(GOLD);
        center!(366, "<  {}  >", REPLIES[self.chosen]);
        ink(GREY);
        center!(410, "The page shows: {}", REPLIES[self.reply]);
    }
}
