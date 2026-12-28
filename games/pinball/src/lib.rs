//! Pinball: one table, two flippers, three balls. The ball moves with the physics package rapier2d.
use kit::prelude::*;

mod physics;
mod play;
mod screens;
mod table;
#[cfg(test)]
mod tests;

use play::Play;
use screens::{Over, Pause, Title};

assets!(); // everything in assets/, by name: bumper_lit.png is BUMPER_LIT
scenes!(Title, Play, Pause, Over); // the game starts with the first one
