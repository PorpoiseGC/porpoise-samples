//! Slimes and bats: they wait until they see you, and then come closer.
use crate::{BAT, SLIME, level::Level};
use porpoise::prelude::*;

const CLOSE: f32 = 1.9; // near enough to bite
const HALF: f32 = 0.9; // half as wide as it is for walls
const WIDE: f32 = 1.1; // half as wide as it is for a shot
const AIM_HELP: f32 = 0.09; // how much wider for each step that it is further away
const PUSH: f32 = 0.8; // how far a shot throws it back
const FAR: f32 = 36.0; // further away nothing wakes up

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Slime,
    Bat,
}

pub struct Creature {
    pub kind: Kind,
    pub at: Vec2,
    pub lives: i32,
    pub awake: bool,
    /// Counts down after a hit, and it is red as long.
    pub sore: u32,
}

impl Creature {
    pub fn new(kind: Kind, at: Vec2) -> Creature {
        let lives = match kind {
            Kind::Slime => 3,
            Kind::Bat => 1,
        };
        Creature { kind, at, lives, awake: false, sore: 0 }
    }

    /// Everything that the letters `s` and `b` stand for.
    pub fn all_in(level: &Level) -> Vec<Creature> {
        let slimes = level.find('s').into_iter().map(|at| Creature::new(Kind::Slime, at));
        let bats = level.find('b').into_iter().map(|at| Creature::new(Kind::Bat, at));
        slimes.chain(bats).collect()
    }

    /// Comes closer to the player. True on the update in which it wakes up.
    pub fn update(&mut self, level: &Level, player: Vec2) -> bool {
        self.sore = self.sore.saturating_sub(1);
        if !self.awake {
            self.awake = self.at.near(player, FAR) && level.can_see(self.at, player);
            return self.awake;
        }
        if self.sore == 0 && !self.can_bite(player) {
            let step = (player - self.at).direction() * self.speed();
            level.walk(&mut self.at, step, HALF);
        }
        false
    }

    fn speed(&self) -> f32 {
        match self.kind {
            Kind::Slime => 0.045,
            // A bat comes in rushes.
            Kind::Bat => 0.05 + 0.05 * (update_count() as f32 * 6.0).sin_degrees(),
        }
    }

    pub fn can_bite(&self, player: Vec2) -> bool {
        self.at.near(player, CLOSE)
    }

    /// Takes one life and throws it back.
    pub fn hit(&mut self, level: &Level, direction: Vec2) {
        self.lives -= 1;
        self.sore = 14;
        self.awake = true;
        level.walk(&mut self.at, direction * PUSH, HALF);
    }

    pub fn foot(&self) -> Vec3 {
        let height = match self.kind {
            Kind::Slime => 0.0,
            Kind::Bat => 1.2 + 0.25 * (update_count() as f32 * 5.0).sin_degrees(),
        };
        vec3(self.at.x, height, self.at.y)
    }

    pub fn draw(&self) {
        let picture = match self.kind {
            Kind::Slime => SLIME.frame(update_count() / 16 % 2, 2, 1),
            Kind::Bat => BAT.frame(update_count() / 7 % 2, 2, 1),
        };
        let color = if self.sore > 0 { RED } else { OFF_WHITE };
        draw(picture.tint(color).billboard(2.0), self.foot());
    }
}

/// The first creature that a shot meets, unless a wall comes before it.
pub fn in_front(creatures: &[Creature], level: &Level, from: Vec2, direction: Vec2) -> Option<usize> {
    let mut nearest = level.distance_to_wall(from, direction);
    let mut found = None;
    for (number, creature) in creatures.iter().enumerate() {
        let gap = creature.at - from;
        let ahead = gap.x * direction.x + gap.y * direction.y;
        let aside = (gap.x * direction.y - gap.y * direction.x).abs();
        if ahead > 0.0 && ahead < nearest && aside < WIDE + ahead * AIM_HELP {
            nearest = ahead;
            found = Some(number);
        }
    }
    found
}
