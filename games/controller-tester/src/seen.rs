//! What worked so far on one controller.
use porpoise::{input::Port, prelude::*};

pub const BUTTONS: [Button; 12] = [A, B, X, Y, START, Z, L, R, UP, DOWN, LEFT, RIGHT];

/// Twelve buttons, two sticks with four sides each, and two triggers.
pub const PARTS: usize = 12 + 2 * 4 + 2;

const NEARLY_ALL: f32 = 0.9; // a stick or a trigger that comes this far is fine

#[derive(Clone, Copy, Default)]
pub struct Seen {
    buttons: [bool; BUTTONS.len()],
    pub stick: Sides,
    pub c_stick: Sides,
    pub left: bool,
    pub right: bool,
}

/// The sides that a stick has reached.
#[derive(Clone, Copy, Default)]
pub struct Sides {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl Seen {
    pub fn look_at(&mut self, pad: &Port) {
        for (seen, button) in self.buttons.iter_mut().zip(BUTTONS) {
            *seen |= pad.just_pressed(button);
        }
        self.stick.look_at(pad.stick);
        self.c_stick.look_at(pad.c_stick);
        self.left |= pad.left > NEARLY_ALL;
        self.right |= pad.right > NEARLY_ALL;
    }

    pub fn button(&self, wanted: Button) -> bool {
        BUTTONS.iter().zip(self.buttons).any(|(button, seen)| *button == wanted && seen)
    }

    /// How many parts worked.
    pub fn count(&self) -> usize {
        let buttons = self.buttons.iter().filter(|seen| **seen).count();
        buttons + self.stick.count() + self.c_stick.count() + self.left as usize + self.right as usize
    }

    pub fn is_complete(&self) -> bool {
        self.count() == PARTS
    }
}

impl Sides {
    fn look_at(&mut self, stick: Vec2) {
        self.left |= stick.x < -NEARLY_ALL;
        self.right |= stick.x > NEARLY_ALL;
        self.up |= stick.y < -NEARLY_ALL;
        self.down |= stick.y > NEARLY_ALL;
    }

    fn count(&self) -> usize {
        self.left as usize + self.right as usize + self.up as usize + self.down as usize
    }
}
