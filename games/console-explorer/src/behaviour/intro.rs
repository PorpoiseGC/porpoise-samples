//! The intro: a cube rolls around a square and lights the tiles it lands on, then a big one grows out of the middle.
use crate::{STEP, explorer::*, sound::Effect};
use porpoise::{input::player, prelude::*};

/// How often the cube rolls over, once around the square, and how many seconds that takes each time.
pub const ROLLS: usize = 8;
pub const ROLL: f32 = 0.3;
const REVEAL: f32 = 0.56; // from the chord until the picture starts to show
const LIFT: f32 = 0.45; // and how long it then takes

#[derive(Default)]
pub struct Intro {
    /// Seconds since it began, and since its end began.
    pub time: f32,
    pub ending: f32,
    /// How much of it still covers the picture.
    pub veil: f32,
}

impl Explorer {
    pub fn start_intro(&mut self) {
        self.mode = Mode::Intro;
        self.intro = Intro { time: 0.0, ending: 0.0, veil: 1.0 };
    }

    /// A knock for every time the cube lands, then a chord while the big cube grows. Any button skips it.
    pub fn step_intro(&mut self) {
        if self.still {
            return;
        }
        let rolls = |time: f32| (time / ROLL) as usize;
        let intro = &mut self.intro;
        let before = rolls(intro.time);
        intro.time += STEP;
        let now = rolls(intro.time);
        if intro.ending > 0.0 {
            intro.ending += STEP;
            if intro.ending >= REVEAL {
                self.mode = Mode::View;
            }
            return;
        }
        if now > before && now <= ROLLS {
            self.signals.knock(now - 1);
        }
        let skips = player(1).held & !player(1).was != 0;
        if skips || intro.time >= ROLLS as f32 * ROLL + 0.1 {
            intro.ending = 1e-6;
            self.play(Effect::Chord);
        }
    }

    pub fn lift_veil(&mut self) {
        if self.mode != Mode::Intro {
            self.intro.veil = self.intro.veil.towards(0, STEP / LIFT);
        }
    }
}
