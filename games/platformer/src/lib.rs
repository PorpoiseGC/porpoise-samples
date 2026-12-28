//! Coin Run: run and jump through one level to the golden flag.
use porpoise::prelude::*;

mod hero;
mod level;
mod play;
mod screens;
#[cfg(test)]
mod tests;

use play::Play;
use screens::{Pause, Title, TryAgain, Won};

assets!();
scenes!(Title, Play, Pause, Won, TryAgain);
