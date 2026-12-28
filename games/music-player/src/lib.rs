//! Plays WAV files from an SD card.
use porpoise::prelude::*;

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
