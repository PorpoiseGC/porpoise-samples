//! The pages that the console sends.
use crate::*;
use porpoise::net::escape_html;

pub fn main_page(panel: &Panel) -> String {
    // The message comes last, so that nothing in it is taken for a place to fill in.
    PAGE.replace("{buttons}", &lamp_buttons())
        .replace("{lamp}", LAMPS[panel.lamp].0)
        .replace("{reply}", REPLIES[panel.reply])
        .replace("{message}", &escape_html(&panel.message))
}

/// The three things that can change, one on each line.
pub fn state(panel: &Panel) -> String {
    format!("{}\n{}\n{}", LAMPS[panel.lamp].0, REPLIES[panel.reply], panel.message)
}

fn lamp_buttons() -> String {
    LAMPS.iter().map(|(name, _)| format!("<button name=\"color\" value=\"{name}\">{name}</button>\n")).collect()
}
