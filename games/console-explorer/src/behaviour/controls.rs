//! The controller, with this program's own feel: slow near the middle of the sticks, and fast at their edges.
use crate::STEP;
use porpoise::{input::player, prelude::*};

const DEAD: f32 = 14.0; // the rubber of a stick never rests exactly in the middle
const REACH: f32 = 62.0; // and few sticks go all the way
const RESTING: f32 = 40.0; // a trigger that nobody touches can show 30
const SQUEEZE: f32 = 160.0;

/// Here up is positive.
#[derive(Default)]
pub struct Controls {
    pub stick: Point,
    pub c_stick: Point,
    pub left: f32,
    pub right: f32,
}

impl Controls {
    pub fn read() -> Controls {
        let raw = &player(1).raw;
        Controls {
            stick: point(curve(raw.x), curve(raw.y)),
            c_stick: point(curve(raw.cx), curve(raw.cy)),
            left: squeeze(raw.l),
            right: squeeze(raw.r),
        }
    }

    pub fn is_busy(&self) -> bool {
        let resting = point(0, 0);
        player(1).held != 0 || self.stick != resting || self.c_stick != resting || self.left + self.right > 0.0
    }

    /// For the controllers in the picture: ten buttons and triggers, then the control pad and both sticks.
    pub fn for_hands(&self) -> [f32; 14] {
        let down = |button| held(button) as u8 as f32;
        let (across, up) = (down(RIGHT) - down(LEFT), down(UP) - down(DOWN));
        let [a, b, x, y, start, z] = [A, B, X, Y, START, Z].map(down);
        let (stick, c_stick) = (self.stick, self.c_stick);
        [a, b, x, y, start, z, self.left, self.right, across, up, stick.x, stick.y, c_stick.x, c_stick.y]
    }
}

fn curve(raw: i8) -> f32 {
    let raw = raw as f32;
    let far = ((raw.abs() - DEAD) / REACH).clamp(0.0, 1.0);
    if raw < 0.0 { -far * far } else { far * far }
}

fn squeeze(raw: u8) -> f32 {
    ((raw as f32 - RESTING) / SQUEEZE).clamp(0.0, 1.0)
}

/// Turns a held direction into steps: one at once, a pause, then a steady run.
#[derive(Default)]
pub struct Repeat {
    pub way: i32,
    pub wait: f32,
}

impl Repeat {
    pub const PAUSE: f32 = 0.38; // seconds
    const RUN: f32 = 0.11;

    pub fn step(&mut self, back: Button, on: Button) -> i32 {
        let way = held(on) as i32 - held(back) as i32;
        if way != self.way {
            *self = Repeat { way, wait: Repeat::PAUSE };
            return way;
        }
        self.wait -= STEP;
        if way == 0 || self.wait > 0.0 {
            return 0;
        }
        self.wait = Repeat::RUN;
        way
    }
}
