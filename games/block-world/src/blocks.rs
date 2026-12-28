//! The kinds of blocks, and what they look like.
use crate::{BRICKS, DIRT, GRASS_SIDE, GRASS_TOP, LEAVES, PLANKS, SAND, STONE, WOOD_SIDE, WOOD_TOP};
use porpoise::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Block {
    Air,
    Grass,
    Dirt,
    Stone,
    Sand,
    Wood,
    Leaves,
    Planks,
    Bricks,
}

use Block::*;

/// What the player can build with, in the order of the bar on the screen.
pub const FOR_BUILDING: [Block; 8] = [Grass, Dirt, Stone, Sand, Wood, Leaves, Planks, Bricks];

impl Block {
    /// The block with a number from a save. A number that no block has is air.
    pub fn from_number(number: u8) -> Block {
        FOR_BUILDING.into_iter().find(|block| *block as u8 == number).unwrap_or(Air)
    }

    pub fn top(self) -> Image {
        match self {
            Grass => GRASS_TOP,
            Wood => WOOD_TOP,
            other => other.side(),
        }
    }

    pub fn side(self) -> Image {
        match self {
            Air | Dirt => DIRT,
            Grass => GRASS_SIDE,
            Stone => STONE,
            Sand => SAND,
            Wood => WOOD_SIDE,
            Leaves => LEAVES,
            Planks => PLANKS,
            Bricks => BRICKS,
        }
    }

    pub fn bottom(self) -> Image {
        if self == Grass { DIRT } else { self.top() }
    }
}
