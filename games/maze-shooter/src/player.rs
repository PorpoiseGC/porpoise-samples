//! The one who walks: where they are, where they look, and what they carry.
use crate::level::Level;
use porpoise::prelude::*;

const EYE: f32 = 2.1; // how high the eyes are
const SHOULDERS: f32 = 1.1; // how close to a wall the middle can get
const WALK: f32 = 0.125; // in one update
const TURN: f32 = 2.6; // degrees in one update
const QUARTER: f32 = 90.0;
const QUARTER_TURN: f32 = 7.5; // degrees in one update, after a tap on the D-pad
pub const MOST_LIVES: i32 = 5;
const SAFE: u32 = 70; // updates after a hit in which nothing else hurts

pub struct Player {
    pub at: Vec2,
    /// Degrees to the right of straight up on the map.
    pub look: f32,
    /// What is left of a quarter turn, in degrees.
    turning: f32,
    pub lives: i32,
    pub crystals: i32,
    pub has_key: bool,
    pub safe: u32,
    /// Grows with every step, so that the wand swings.
    pub walked: f32,
}

impl Player {
    pub fn new(at: Vec2) -> Player {
        Player { at, look: 0.0, turning: 0.0, lives: 3, crystals: 12, has_key: false, safe: 0, walked: 0.0 }
    }

    /// Straight ahead, one long.
    pub fn ahead(&self) -> Vec2 {
        vec2(0, -1).rotated(self.look)
    }

    pub fn update(&mut self, level: &Level) {
        self.safe = self.safe.saturating_sub(1);
        self.turn();
        let before = self.at;
        level.walk(&mut self.at, stick().rotated(self.look) * WALK, SHOULDERS);
        self.walked += (self.at - before).length();
    }

    /// The C-stick turns freely, and the D-pad by a quarter.
    fn turn(&mut self) {
        if self.turning == 0.0 {
            self.turning = QUARTER * (just_pressed(RIGHT) as i32 - just_pressed(LEFT) as i32) as f32;
        }
        let left = self.turning.move_towards(0, QUARTER_TURN);
        self.look += self.turning - left + c_stick().x * TURN;
        self.turning = left;
    }

    /// Loses a life, unless the last one was only just lost. Says whether it hurt.
    pub fn hurt(&mut self) -> bool {
        let hurts = self.safe == 0;
        if hurts {
            self.lives -= 1;
            self.safe = SAFE;
        }
        hurts
    }

    /// 1 just after a hit, and 0 a little later.
    pub fn pain(&self) -> f32 {
        (self.safe as f32 / SAFE as f32 * 2.0 - 1.0).max(0.0)
    }

    pub fn camera(&self) -> Camera {
        let eye = vec3(self.at.x, EYE, self.at.y);
        let ahead = self.ahead();
        Camera::new(eye, eye + vec3(ahead.x, 0, ahead.y)).fov(58.0)
    }
}
