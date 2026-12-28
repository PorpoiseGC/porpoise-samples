//! Which block you look at.
use crate::world::{Spot, World, spot};
use porpoise::prelude::*;

const REACH: f32 = 5.0; // blocks
const NEVER: f32 = 1e9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Target {
    pub block: Spot,
    /// The empty spot in front of it, where a new block goes.
    pub before: Spot,
}

/// How a look moves along one axis: which way, how far it is until the next border between blocks, and from one border to the next.
struct Axis {
    step: i32,
    next: f32,
    each: f32,
}

impl Axis {
    fn new(from: f32, block: i32, direction: f32) -> Axis {
        if direction == 0.0 {
            return Axis { step: 0, next: NEVER, each: NEVER };
        }
        let border = if direction > 0.0 { block + 1 } else { block };
        let each = (1.0 / direction).abs();
        Axis { step: if direction > 0.0 { 1 } else { -1 }, next: (border as f32 - from).abs() * each, each }
    }
}

/// Follows a look from block to block until it meets one. `ahead` is one long.
pub fn target(world: &World, eye: Place, ahead: Place) -> Option<Target> {
    let mut block = Spot::of(eye);
    let mut x = Axis::new(eye.x, block.x, ahead.x);
    let mut y = Axis::new(eye.y, block.y, ahead.y);
    let mut z = Axis::new(eye.z, block.z, ahead.z);
    loop {
        let before = block;
        let far = x.next.min(y.next).min(z.next);
        if far > REACH {
            return None;
        }
        if far == x.next {
            block = block.beside(spot(x.step, 0, 0));
            x.next += x.each;
        } else if far == y.next {
            block = block.beside(spot(0, y.step, 0));
            y.next += y.each;
        } else {
            block = block.beside(spot(0, 0, z.step));
            z.next += z.each;
        }
        if world.get(block).is_some() && world.is_solid(block) {
            return Some(Target { block, before });
        }
    }
}

/// Thin bars along the twelve edges of a block. Built once, and drawn around the target.
pub fn frame() -> Solid {
    const THICK: f32 = 0.02;
    const EDGE: [f32; 2] = [-0.005, 1.005];
    let mut mesh = Mesh::new().unlit();
    for a in EDGE {
        for b in EDGE {
            let mut bar = |low: Place, high: Place| {
                let thick = place(THICK, THICK, THICK);
                mesh.block(low - thick, high + thick, rgb(30, 30, 40));
            };
            bar(place(0, a, b), place(1, a, b));
            bar(place(a, 0, b), place(a, 1, b));
            bar(place(a, b, 0), place(a, b, 1));
        }
    }
    mesh.build()
}
