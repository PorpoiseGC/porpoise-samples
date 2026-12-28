//! Plays WAV files from an SD card.
use kit::prelude::*;

mod folder;
mod loudness;
mod player;
mod song;
#[cfg(test)]
mod tests;
mod wav;

use folder::Folder;
use player::Player;

assets!();
scenes!(Folder, Player); // each open folder is a scene, and the player lies on top of them

/// Cuts words off, so that they fit into a number of pixels.
fn fit(words: &str, font: &Font, width: f32) -> String {
    if font.width(format_args!("{words}")) <= width {
        return words.to_owned();
    }
    let mut short = words.to_owned();
    while !short.is_empty() && font.width(format_args!("{short}...")) > width {
        short.pop();
    }
    short + "..."
}
