//! Runs programs for CHIP-8, a small imaginary computer from the 1970s.
use porpoise::prelude::*;

mod chip;
mod keys;
mod picker;
mod runner;
mod screen;
#[cfg(test)]
mod tests;

use picker::Picker;
use runner::{Pause, Runner};

assets!(); // the programs are here too: catch.ch8 is CATCH, a list of bytes
scenes!(Picker, Runner, Pause);
