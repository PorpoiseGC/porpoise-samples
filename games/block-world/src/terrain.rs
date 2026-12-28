//! Hills, beaches and trees, made from a number. The same number always gives the same world.
use crate::{
    blocks::Block,
    world::{HIGH, WIDE, World, spot, whole},
};

const LOWEST: f32 = 5.0;
const HILLS: f32 = 20.0; // how much higher the highest hill can be
const BEACH: i32 = 9; // up to here the ground is sand
const EARTH: i32 = 3; // how deep it is over the stone
const TREE_EVERY: u32 = 90; // columns
const LEAST_TRUNK: i32 = 4;

/// Mixes the bits of a place and the number of the world, so that neighbours have nothing in common.
fn scrambled(x: i32, z: i32, seed: u32) -> u32 {
    let mut bits = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77) ^ seed;
    bits = (bits ^ bits >> 15).wrapping_mul(0xC2B2_AE3D);
    bits = (bits ^ bits >> 13).wrapping_mul(0x27D4_EB2F);
    bits ^ bits >> 16
}

/// Smooth chance from 0 to 1: every whole number has a height of its own, and between them it goes softly up and down.
pub fn noise(x: f32, z: f32, seed: u32) -> f32 {
    let (left, back) = (whole(x), whole(z));
    let soft = |part: f32| part * part * (3.0 - 2.0 * part);
    let (across, along) = (soft(x - left as f32), soft(z - back as f32));
    let height = |right: i32, front: i32| (scrambled(left + right, back + front, seed) >> 16) as f32 / 65535.0;
    let mix = |a: f32, b: f32, part: f32| a + (b - a) * part;
    mix(mix(height(0, 0), height(1, 0), across), mix(height(0, 1), height(1, 1), across), along)
}

/// How high the ground is: large hills, with smaller ones on them.
pub fn height(x: i32, z: i32, seed: u32) -> i32 {
    let at = |size: f32, seed: u32| noise(x as f32 / size, z as f32 / size, seed);
    let hills = at(28.0, seed) * 0.7 + at(11.0, seed ^ 1) * 0.22 + at(5.0, seed ^ 2) * 0.08;
    (LOWEST + hills * hills * HILLS * 1.4) as i32
}

/// Fills one row of columns.
pub fn make_ground(world: &mut World, z: i32, seed: u32) {
    for x in 0..WIDE {
        let top = height(x, z, seed).min(HIGH - 1);
        for y in 0..=top {
            let block = match top - y {
                0 if top <= BEACH => Block::Sand,
                0 => Block::Grass,
                deep if deep > EARTH => Block::Stone,
                _ if top <= BEACH => Block::Sand,
                _ => Block::Dirt,
            };
            world.set(spot(x, y, z), block);
        }
    }
}

/// Plants the trees of one row. The ground around it must be there already.
pub fn plant_trees(world: &mut World, z: i32, seed: u32) {
    for x in 3..WIDE - 3 {
        let dice = scrambled(x, z, seed ^ 3);
        let ground = world.ground(x, z);
        let has_room = (3..WIDE - 3).contains(&z) && ground < HIGH - 10;
        if has_room && dice.is_multiple_of(TREE_EVERY) && world.get(spot(x, ground, z)) == Some(Block::Grass) {
            plant_tree(world, x, ground + 1, z, LEAST_TRUNK + (dice >> 8) as i32 % 2);
        }
    }
}

fn plant_tree(world: &mut World, x: i32, foot: i32, z: i32, trunk: i32) {
    let top = foot + trunk;
    for y in top - 2..=top + 1 {
        let reach: i32 = if y < top { 2 } else { 1 };
        for right in -reach..=reach {
            for front in -reach..=reach {
                let is_corner = right.abs() == reach && front.abs() == reach;
                let at = spot(x + right, y, z + front);
                if !is_corner && world.get(at) == Some(Block::Air) {
                    world.set(at, Block::Leaves);
                }
            }
        }
    }
    for y in foot..top {
        world.set(spot(x, y, z), Block::Wood);
    }
}
