//! Block World: a world made of blocks, to walk through, dig in and build on.
use kit::prelude::*;

mod blocks;
mod chunks;
mod memory;
mod play;
mod screens;
mod target;
mod terrain;
#[cfg(test)]
mod tests;
mod walker;
mod world;

use play::Play;
use screens::{Pause, Title};

assets!(); // everything in assets/, by name: grass_top.png is GRASS_TOP
scenes!(Title, Play, Pause); // the game starts with the first one
