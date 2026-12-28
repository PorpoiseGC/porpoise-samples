//! The hero: running, jumping and falling. Nothing here draws, so a test can call all of it.
use crate::level::Level;
use porpoise::prelude::*;

/// Half as wide and half as high as the box that touches walls. The picture is a little larger.
pub const HALF: Point = Point { x: 9.0, y: 18.0 };

const TOP_SPEED: f32 = 3.6; // pixels for each update
const SPEEDING_UP: f32 = 0.4;
const GRAVITY: f32 = 0.6;
const JUMP: f32 = -11.5; // up is negative
const CUT_JUMP: f32 = -4.0; // what is left of a jump when A is let go early
const FASTEST_FALL: f32 = 12.0;

/// How long after leaving a ledge a jump still works. Players press a little late, and it feels unfair without this. It is called coyote time.
const COYOTE_TIME: u32 = 6;
/// How long a press waits for the ground, for players who press a little early.
const EARLY_PRESS: u32 = 6;

/// What the player wants.
#[derive(Clone, Copy, Default)]
pub struct Wish {
    /// From -1, left, to 1, right.
    pub run: f32,
    pub jump_now: bool,
    pub jump_held: bool,
}

#[derive(Clone)]
pub struct Hero {
    pub at: Point,
    pub speed: Point,
    pub on_ground: bool,
    pub looks_left: bool,
    coyote: u32,
    early: u32,
    steps: f32,
}

impl Hero {
    pub fn new(at: Point) -> Hero {
        Hero { at, speed: point(0, 0), on_ground: false, looks_left: false, coyote: 0, early: 0, steps: 0.0 }
    }

    /// One update. Says whether a jump began.
    pub fn step(&mut self, wish: Wish, level: &Level) -> bool {
        self.run(wish.run);
        let jumped = self.jump(wish);
        self.fall(wish.jump_held);
        let touch = level.slide(&mut self.at, &mut self.speed, HALF);
        self.on_ground = touch.ground;
        jumped
    }

    fn run(&mut self, wish: f32) {
        self.speed.x = self.speed.x.towards(wish * TOP_SPEED, SPEEDING_UP);
        if wish != 0.0 {
            self.looks_left = wish < 0.0;
        }
        self.steps += self.speed.x.abs();
    }

    fn jump(&mut self, wish: Wish) -> bool {
        self.coyote = if self.on_ground { COYOTE_TIME } else { self.coyote.saturating_sub(1) };
        self.early = if wish.jump_now { EARLY_PRESS } else { self.early.saturating_sub(1) };
        if self.coyote == 0 || self.early == 0 {
            return false;
        }
        self.coyote = 0;
        self.early = 0;
        self.speed.y = JUMP;
        true
    }

    fn fall(&mut self, jump_held: bool) {
        if !jump_held {
            self.speed.y = self.speed.y.max(CUT_JUMP);
        }
        self.speed.y = (self.speed.y + GRAVITY).min(FASTEST_FALL);
    }

    /// Which picture of the sheet: 0 with the feet together, 1 with the feet apart.
    pub fn frame(&self) -> i32 {
        const STEP: f32 = 24.0; // pixels between two pictures
        if !self.on_ground {
            1
        } else if self.speed.x == 0.0 {
            0
        } else {
            (self.steps / STEP) as i32 % 2
        }
    }
}
