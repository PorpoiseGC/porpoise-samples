//! The pages that the console sends.
use crate::*;

/// After a button on the page: goes back to the main page at once. Loading that again does not send the form a second time.
pub const BACK: &str = "<!DOCTYPE html><meta http-equiv=\"refresh\" content=\"0;url=/\"><a href=\"/\">Back</a>";

pub fn main_page(panel: &Panel) -> String {
    // The message comes last, so that nothing in it is taken for a place to fill in.
    PAGE.replace("{buttons}", &lamp_buttons())
        .replace("{lamp}", LAMPS[panel.lamp].0)
        .replace("{reply}", REPLIES[panel.reply])
        .replace("{message}", &escape(&panel.message))
}

/// The three things that can change, one on each line.
pub fn state(panel: &Panel) -> String {
    format!("{}\n{}\n{}", LAMPS[panel.lamp].0, REPLIES[panel.reply], panel.message)
}

fn lamp_buttons() -> String {
    LAMPS.iter().map(|(name, _)| format!("<button name=\"colour\" value=\"{name}\">{name}</button>\n")).collect()
}

/// Words from a stranger must stay words, and never become a part of the page.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
