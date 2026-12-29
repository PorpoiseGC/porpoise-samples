//! The one who walks: gravity, jumping, and bumping into blocks.
use crate::world::{Spot, World, spot, whole};
use porpoise::prelude::*;

const HALF: f32 = 0.3; // half as wide as the walker is
const TALL: f32 = 1.75;
const EYES: f32 = 1.6;
const WALK: f32 = 0.075; // blocks in one update
const FALL: f32 = 0.011; // how much faster it falls with every update
const FASTEST_FALL: f32 = 0.6; // less than a block, so nobody falls through one
const JUMP: f32 = 0.172; // high enough for one block
const TURN: f32 = 2.4; // degrees in one update
const STEEPEST: f32 = 85.0;
const TINY: f32 = 0.001;

pub struct Walker {
    pub foot: Vec3,
    /// Degrees to the right of north.
    pub look: f32,
    /// Degrees up.
    pub tilt: f32,
    falling: f32,
    pub on_ground: bool,
}

impl Walker {
    pub fn at(foot: Vec3) -> Walker {
        Walker { foot, look: 0.0, tilt: -12.0, falling: 0.0, on_ground: false }
    }

    pub fn eye(&self) -> Vec3 {
        self.foot + vec3(0, EYES, 0)
    }

    /// Where it looks, one long.
    pub fn ahead(&self) -> Vec3 {
        let flat = vec2(0, -1).rotated(self.look) * self.tilt.cos_degrees();
        vec3(flat.x, self.tilt.sin_degrees(), flat.y)
    }

    /// Says whether it landed hard enough to be heard.
    pub fn update(&mut self, world: &World) -> bool {
        self.look += c_stick().x * TURN;
        self.tilt = (self.tilt - c_stick().y * TURN).clamp(-STEEPEST, STEEPEST);

        let step = stick().rotated(self.look) * WALK;
        self.move_flat(world, vec3(step.x, 0, 0));
        self.move_flat(world, vec3(0, 0, step.y));

        self.falling = (self.falling + FALL).min(FASTEST_FALL);
        if self.on_ground && held(A) {
            self.falling = -JUMP;
        }
        self.fall(world)
    }

    fn move_flat(&mut self, world: &World, step: Vec3) {
        if !bumps(world, self.foot + step) {
            self.foot += step;
        }
    }

    fn fall(&mut self, world: &World) -> bool {
        let next = self.foot - vec3(0, self.falling, 0);
        self.on_ground = false;
        if !bumps(world, next) {
            self.foot = next;
            return false;
        }
        let was = self.falling;
        self.falling = 0.0;
        if was > 0.0 {
            self.on_ground = true;
            self.foot.y = whole(next.y) as f32 + 1.0; // exactly on top of the block
        }
        was > JUMP
    }

    /// Whether a block here would be inside the walker.
    pub fn is_in(&self, at: Spot) -> bool {
        spots_in(self.foot).any(|spot| spot == at)
    }
}

fn bumps(world: &World, foot: Vec3) -> bool {
    spots_in(foot).any(|at| world.is_solid(at))
}

/// Every spot that somebody who stands here fills a part of.
fn spots_in(foot: Vec3) -> impl Iterator<Item = Spot> {
    let across = |middle: f32| whole(middle - HALF)..=whole(middle + HALF);
    let up = whole(foot.y + TINY)..=whole(foot.y + TALL);
    up.flat_map(move |y| across(foot.z).flat_map(move |z| across(foot.x).map(move |x| spot(x, y, z))))
}
