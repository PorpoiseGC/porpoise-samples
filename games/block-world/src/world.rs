//! All blocks, one byte for each.
use crate::blocks::Block;
use porpoise::prelude::*;

pub const WIDE: i32 = 96; // along x, and along z
pub const HIGH: i32 = 32;

/// Where a block is, counted from the lowest corner of the world. The block fills the space from there to one further.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

pub fn spot(x: i32, y: i32, z: i32) -> Spot {
    Spot { x, y, z }
}

impl Spot {
    /// The spot that a place in the world is in.
    pub fn of(at: Place) -> Spot {
        spot(whole(at.x), whole(at.y), whole(at.z))
    }

    pub fn beside(self, side: Spot) -> Spot {
        spot(self.x + side.x, self.y + side.y, self.z + side.z)
    }

    pub fn corner(self) -> Place {
        place(self.x, self.y, self.z)
    }

    pub fn times(self, by: i32) -> Spot {
        spot(self.x * by, self.y * by, self.z * by)
    }

    /// The place of this block in the list of all blocks, or nothing outside the world.
    pub fn number(self) -> Option<usize> {
        let inside = |v: i32, most: i32| (0..most).contains(&v);
        let known = inside(self.x, WIDE) && inside(self.y, HIGH) && inside(self.z, WIDE);
        known.then(|| ((self.y * WIDE + self.z) * WIDE + self.x) as usize)
    }
}

/// Rounds down, also below zero, where `as i32` would round up.
pub fn whole(v: f32) -> i32 {
    let cut = v as i32;
    if v < cut as f32 { cut - 1 } else { cut }
}

pub struct World {
    blocks: Vec<Block>,
    /// What the player changed: the number of the block, and what is there now.
    pub changes: BTreeMap<u32, u8>,
}

impl World {
    pub fn empty() -> World {
        World { blocks: vec![Block::Air; (WIDE * HIGH * WIDE) as usize], changes: BTreeMap::new() }
    }

    pub fn get(&self, at: Spot) -> Option<Block> {
        at.number().map(|number| self.blocks[number])
    }

    /// For making the world. What the player does goes through `change`.
    pub fn set(&mut self, at: Spot, block: Block) {
        if let Some(number) = at.number() {
            self.blocks[number] = block;
        }
    }

    pub fn change(&mut self, at: Spot, block: Block) {
        self.set(at, block);
        if let Some(number) = at.number() {
            self.changes.insert(number as u32, block as u8);
        }
    }

    /// The changes for a save, each packed into one number: which block in the upper 24 bits, and what is there in the lower 8.
    pub fn packed_changes(&self) -> Vec<u32> {
        self.changes.iter().map(|(number, block)| number << 8 | *block as u32).collect()
    }

    /// Puts back what was changed in an earlier game.
    pub fn repeat(&mut self, packed: &[u32]) {
        for change in packed {
            let (number, block) = (change >> 8, (change & 255) as u8);
            if let Some(there) = self.blocks.get_mut(number as usize) {
                *there = Block::from_number(block);
                self.changes.insert(number, block);
            }
        }
    }

    /// Whether something can bump into it. The sides and the floor of the world stop everybody, and the sky nobody.
    pub fn is_solid(&self, at: Spot) -> bool {
        match self.get(at) {
            Some(block) => block != Block::Air,
            None => at.y < HIGH,
        }
    }

    /// A place to begin: on open ground, as near to the middle as there is some.
    pub fn start(&self) -> Place {
        let middle = WIDE / 2;
        let steps = (0..WIDE * WIDE).map(|step| (middle + step % 9 - 4, (middle + step / 9) % WIDE));
        let open = |(x, z): &(i32, i32)| {
            matches!(self.get(spot(*x, self.ground(*x, *z), *z)), Some(Block::Grass | Block::Sand))
        };
        let (x, z) = steps.into_iter().find(open).unwrap_or((middle, middle));
        place(x, self.ground(x, z) + 1, z) + place(0.5, 0, 0.5)
    }

    /// The height of the highest block in a column, or -1.
    pub fn ground(&self, x: i32, z: i32) -> i32 {
        (0..HIGH).rev().find(|y| self.is_solid(spot(x, *y, z))).unwrap_or(-1)
    }
}
