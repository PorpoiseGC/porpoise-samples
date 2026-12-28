//! What is not in the model: the floor, soft shadows, and the picture on the disc.
use crate::{LABEL, SOFT, STUDIO_DULL, TILE};
use porpoise::{
    mesh::Solid,
    model::{Model, Room},
    prelude::*,
};

/// Only a dull shine lies over the picture on the disc.
static MATT: Room = Room { sharp: &STUDIO_DULL, dull: &STUDIO_DULL };

pub struct Scenery {
    floor: Solid,
    shadow: Solid,
    hand_shadow: Solid,
    label: Solid,
}

impl Scenery {
    pub fn new() -> Scenery {
        Scenery {
            floor: floor(),
            shadow: soft_square(150.0, -160.0, 160.0),
            hand_shadow: soft_square(118.0, -88.0, 98.0),
            label: label(),
        }
    }
    pub fn floor(&self) -> Model {
        self.floor.model().see_through()
    }
    pub fn shadow(&self) -> Model {
        self.shadow.model().see_through()
    }
    /// Under a controller.
    pub fn hand_shadow(&self) -> Model {
        self.hand_shadow.model().see_through()
    }
    pub fn label(&self) -> Model {
        self.label.model().room(&MATT).shine(70.0 / 255.0)
    }
}

/// Three rings of tiles, which fade away from the middle.
fn floor() -> Solid {
    const RINGS: [(f32, u32); 4] = [(0.0, 96), (260.0, 82), (520.0, 34), (860.0, 0)];
    let white = |solid| Colour(0xFFFFFF00 | solid);
    let spot = |at: Place| point(at.x / 78.0 + 0.5, at.z / 78.0 + 0.5);
    let mut mesh = Mesh::with(TILE).unlit();
    for rings in RINGS.windows(2) {
        ring(&mut mesh, 24, 0.0, (rings[0].0, white(rings[0].1)), (rings[1].0, white(rings[1].1)), spot);
    }
    mesh.build()
}

/// A flat ring just above the disc.
fn label() -> Solid {
    const OUT: f32 = 39.3;
    let plain = Colour(!0);
    let spot = |at: Place| point(0.5 + at.x / (2.0 * OUT), 0.5 + at.z / (2.0 * OUT));
    let mut mesh = Mesh::with(LABEL);
    ring(&mut mesh, 48, 1.26, (11.5, plain), (OUT, plain), spot);
    mesh.build()
}

/// `inner` and `outer` are how far from the middle, and in which colour.
fn ring(
    mesh: &mut Mesh, sides: usize, height: f32, inner: (f32, Colour), outer: (f32, Colour),
    spot: impl Fn(Place) -> Point,
) {
    let corner = |(far, colour): (f32, Colour), side: usize| {
        let angle = side as f32 * 360.0 / sides as f32;
        let at = place(far * angle.cosine(), height, far * angle.sine());
        (at, colour, spot(at))
    };
    for side in 0..sides {
        mesh.free_face([corner(inner, side + 1), corner(outer, side + 1), corner(outer, side), corner(inner, side)]);
    }
}

fn soft_square(half: f32, back: f32, front: f32) -> Solid {
    let plain = Colour(!0);
    let mut mesh = Mesh::with(SOFT).unlit();
    mesh.free_face([
        (place(-half, 0, front), plain, point(0, 1)),
        (place(half, 0, front), plain, point(1, 1)),
        (place(half, 0, back), plain, point(1, 0)),
        (place(-half, 0, back), plain, point(0, 0)),
    ]);
    mesh.build()
}
