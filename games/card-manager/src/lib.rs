//! Card manager: shows what is on both memory cards, and copies and deletes saves.
use porpoise::{
    cards::{CardFile, CardList, Slot, copy_to_other_slot, delete, read_card},
    prelude::*,
};

mod ask;
mod browse;
mod rules;
#[cfg(test)]
mod tests;

use browse::Browse;

assets!();

// Only the list is named here. When new code arrives while a question is open, the program then starts again with the list, and never with a question about a file that it has forgotten.
scenes!(Browse);
