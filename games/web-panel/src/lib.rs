//! Web panel: a page from the console, with a lamp to switch and words to send to the TV. The player can answer.
use porpoise::{
    net::{Request, WebServer},
    prelude::*,
};

mod page;
#[cfg(test)]
mod tests;

assets!();
scenes!(Panel);

const PORT: u16 = 8080; // also in Cargo.toml, for Dolphin. With 80 the address would need no number, but a Mac often uses that itself
const LONGEST_MESSAGE: usize = 60; // letters

/// The colors of the lamp, by the names that the page uses.
const LAMPS: [(&str, Color); 5] =
    [("off", rgb(48, 54, 80)), ("red", RED), ("gold", GOLD), ("green", GREEN), ("blue", BLUE)];

/// What the player can answer.
const REPLIES: [&str; 5] = ["Hello!", "Yes", "No", "Five more minutes", "Come and play"];

struct Panel {
    site: WebServer,
    lamp: usize,
    message: String,
    /// The answer that the page shows, and the one that the player looks at.
    reply: usize,
    chosen: usize,
}

impl Default for Panel {
    fn default() -> Self {
        Panel { site: WebServer::open(PORT), lamp: 0, message: String::new(), reply: 0, chosen: 0 }
    }
}

impl Scene for Panel {
    fn enter(&mut self) {
        accent(GREEN);
    }

    fn update(&mut self) {
        if let Some(request) = self.site.next_request() {
            self.answer(request);
        }

        let step = menu_x();
        if step != 0 {
            self.chosen = (self.chosen as i32 + step).rem_euclid(REPLIES.len() as i32) as usize;
            play(STEP);
        }
        if just_pressed(A) {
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
    fn answer(&mut self, request: Request) {
        match request.path.as_str() {
            "/" => request.send_html(&page::main_page(self)),
            "/state" => request.respond("text/plain", page::state(self).as_bytes()),
            "/lamp" => {
                self.switch_lamp(&request.field("color").unwrap_or_default());
                request.redirect("/");
            }
            "/message" => {
                self.take_message(&request.field("words").unwrap_or_default());
                request.redirect("/");
            }
            _ => request.not_found(),
        }
    }

    fn switch_lamp(&mut self, wanted: &str) {
        if let Some(lamp) = LAMPS.iter().position(|(name, _)| *name == wanted) {
            self.lamp = lamp;
            log!("lamp {wanted}");
            play(ARRIVED);
        }
    }

    fn take_message(&mut self, words: &str) {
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
                text_color(SKY);
                center!(134, "{address}");
            }
            Err(why) => {
                text_color(ORANGE);
                center!(118, "{why}");
            }
        }
    }

    fn draw_lamp(&self) {
        let (_, color) = LAMPS[self.lamp];
        draw(LAMP.tint(color), vec2(100, 250));
        draw(SHINE, vec2(100, 250));
    }

    fn draw_message(&self) {
        rectangle(180, 190, 420, 120, rgb(24, 28, 48));
        text_color(GRAY);
        if self.message.is_empty() {
            text!(200, 200, "No message yet");
            return;
        }
        text!(200, 200, "Somebody says:");
        text_color(OFF_WHITE);
        if SMALL.lines(&self.message, 380.0).count() > 3 {
            font(&TINY); // so that a long message stays inside the box
        }
        paragraph(200, 228, 380, &self.message);
    }

    fn draw_replies(&self) {
        text_color(GRAY);
        center!(334, "Your answer: left and right to choose, A to send");
        text_color(ACCENT);
        center!(366, "<  {}  >", REPLIES[self.chosen]);
        text_color(GRAY);
        center!(410, "The page shows: {}", REPLIES[self.reply]);
    }
}
