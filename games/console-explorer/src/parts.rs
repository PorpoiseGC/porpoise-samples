//! The parts of the console as the file describes them. `build.rs` writes the list. Everything is in millimetres.
use crate::PARTS;
use porpoise::{
    bend::Poses,
    model::{Colours, Model},
    prelude::*,
};

pub struct Part {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// What has to come off before this one can.
    pub first: &'static str,
    pub group: usize,
    pub parent: Option<usize>,
    /// A bit for each of the four consoles, and from bit 8 on what must be plugged in.
    pub fits: u32,
    /// Whether it can be seen from outside: `SEEN_SHUT`, `SEEN_OPEN`.
    pub seen: u32,
    pub home: [f32; 3],
    pub apart: [f32; 3],
    pub turn: [f32; 4],
    pub shape: Shape,
}

/// The models of a part, for each amount of detail. The case is apart from the rest, so that one can see through it.
pub struct Shape {
    pub body: [Option<&'static Model>; 5],
    pub case: [Option<&'static Model>; 5],
    /// Cables change shape. These have much and little detail.
    pub bends: Option<[&'static Poses; 2]>,
    pub middle: [f32; 3],
    /// From the middle to the sides of the box around it.
    pub half: [f32; 3],
}

/// The places in the lists of `Shape`. `OUTSIDE` and `CLOSE` are what can be seen of `FAR` and `NEAR` while the console is whole.
pub const NEAR: usize = 0;
pub const FAR: usize = 1;
pub const OUTSIDE: usize = 2;
pub const COARSE: usize = 3;
pub const CLOSE: usize = 4;

pub const SEEN_SHUT: u32 = 1;
pub const SEEN_OPEN: u32 = 2;

/// The colours of a case, with the lights of the console off and on.
pub struct Scheme {
    pub name: &'static str,
    pub dark: Colours,
    pub lit: Colours,
}

/// What is built in and plugged in, as bits. The first two choose one of four consoles.
pub const PICOLOADER: u32 = 1;
pub const ADAPTERS: u32 = 2;
/// What plugs in at the front, each one bit further: a controller, a WaveBird, and two memory cards.
pub const FIRST_PLUG: u32 = 4;
pub const PLUGS: usize = 4;
pub const FIRST_CARD: usize = 2;

impl Part {
    pub fn belongs_in(&self, config: u32) -> bool {
        let needs = self.fits >> 8;
        self.fits >> (config & 3) & 1 == 1 && needs & !(config >> 2) == 0
    }
    pub fn middle(&self) -> Place {
        place_of(self.shape.middle)
    }
    pub fn half(&self) -> Place {
        place_of(self.shape.half)
    }
    /// From the middle to the corners of its box.
    pub fn radius(&self) -> f32 {
        self.half().length()
    }
}

pub fn find(id: &str, config: u32) -> Option<usize> {
    PARTS.iter().position(|part| part.id == id && part.belongs_in(config))
}

/// Whether a part is another one, or fixed to it.
pub fn is_on(part: usize, whole: usize) -> bool {
    core::iter::successors(Some(part), |part| PARTS[*part].parent).any(|part| part == whole)
}

pub fn place_of([x, y, z]: [f32; 3]) -> Place {
    place(x, y, z)
}
