//! Storm Harbour: a pinball table with a lighthouse. Six ships want to come home, and each has a task for the player. The balls move with the physics package rapier2d.
use porpoise::prelude::*;

mod bridge;
mod physics;
mod play;
mod rules;
mod screens;
mod table;
#[cfg(test)]
mod tests;
mod view;

use play::Play;
use screens::{Over, Pause, Title};
use table::Table;

assets!(); // everything in assets/, by name: bumper_lit.png is BUMPER_LIT
scenes!(Title, Play, Pause, Over); // the game starts with the first one

/// The table that comes with the program.
fn own_table() -> Table {
    Table::read(LAYOUT).expect("assets/layout.txt is a whole table")
}
