//! Maze Shooter: find the key in a cellar full of slimes and bats, and get out.
use porpoise::prelude::*;

mod creature;
mod level;
mod map;
mod play;
mod player;
mod screens;
#[cfg(test)]
mod tests;

use play::Play;
use screens::{Lost, Pause, Title, Won};

assets!(); // everything in assets/, by name: bricks.png is BRICKS
scenes!(Title, Play, Pause, Won, Lost); // the game starts with the first one
