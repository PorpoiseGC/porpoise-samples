//! Console Explorer: turn a GameCube, open it, see through it and take it apart. The first explorer was written in C, in the folder `console-explorer` beside Porpoise's. This one looks and behaves the same.
use porpoise::prelude::*;

mod behaviour;
mod explorer;
mod machine;
mod parts;
mod picture;
mod scenes;
mod sound;
#[cfg(test)]
mod tests;

pub use explorer::Explorer;

assets!();
scenes!(Explorer);

/// Every update is this long, in seconds.
const STEP: f32 = 1.0 / 60.0;
