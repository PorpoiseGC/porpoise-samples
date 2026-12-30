//! The world as shapes for the graphics chip: one for each chunk of 16 × 16 × 16 blocks. When a block changes, only the chunks that show it are made again.
use crate::{
    blocks::Block,
    world::{HIGH, Spot, WIDE, World, spot},
};
use porpoise::prelude::*;

pub const SIZE: i32 = 16; // blocks along each side of a chunk
const ACROSS: i32 = WIDE / SIZE;
const UP: i32 = HIGH / SIZE;
pub const COUNT: usize = (ACROSS * UP * ACROSS) as usize;

/// Porpoise stores corners as whole numbers, and fits their size to the furthest corner of each mesh. Then the same corner lands in slightly different places in two chunks, and the sky shines through between them. A face without any size, this far out, makes Porpoise use steps of exactly 1/2048 of a block in every chunk.
const ROUND_SIZE: f32 = 8.0 * 1.9999;

const ROCK_LIGHT: u8 = 90; // the ground below the world is dark

/// One of the six sides of a block: which way it looks, how bright it is, and its corners from the bottom left, counter-clockwise.
struct Side {
    towards: Spot,
    light: u8,
    corners: [[i32; 3]; 4],
}

/// The sun stands high in the south, so each side has a brightness of its own.
#[rustfmt::skip]
const SIDES: [Side; 6] = [
    Side { towards: Spot { x: 0, y: 1, z: 0 }, light: 255, corners: [[0, 1, 1], [1, 1, 1], [1, 1, 0], [0, 1, 0]] },
    Side { towards: Spot { x: 0, y: -1, z: 0 }, light: 110, corners: [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]] },
    Side { towards: Spot { x: 0, y: 0, z: 1 }, light: 215, corners: [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]] },
    Side { towards: Spot { x: 0, y: 0, z: -1 }, light: 150, corners: [[1, 0, 0], [0, 0, 0], [0, 1, 0], [1, 1, 0]] },
    Side { towards: Spot { x: 1, y: 0, z: 0 }, light: 185, corners: [[1, 0, 1], [1, 0, 0], [1, 1, 0], [1, 1, 1]] },
    Side { towards: Spot { x: -1, y: 0, z: 0 }, light: 175, corners: [[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]] },
];

pub struct Chunks {
    shapes: Vec<Option<Mesh>>,
    /// How many faces each has.
    faces: Vec<u32>,
    /// The chunks that must be made again, the most urgent last.
    waiting: Vec<usize>,
    /// How many were made so far.
    pub made: u32,
}

impl Chunks {
    /// Nothing is made yet, and everything waits.
    pub fn new() -> Chunks {
        Chunks {
            shapes: (0..COUNT).map(|_| None).collect(),
            faces: vec![0; COUNT],
            waiting: (0..COUNT).rev().collect(),
            made: 0,
        }
    }

    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    pub fn faces(&self) -> u32 {
        self.faces.iter().sum()
    }

    /// A block changed. Its chunk is made again, and also the one next door when the block lies at the border.
    ///
    /// Only one is made in each update, and in between nobody should see through the world. So a new block appears before the face behind it goes, and a block that was dug goes after the face behind it is there. The last one named here is made first.
    pub fn changed(&mut self, at: Spot, was_dug: bool) {
        let own = number_of(at);
        if was_dug {
            self.wait_for(own);
        }
        for side in &SIDES {
            let next = number_of(at.beside(side.towards));
            if next != own {
                self.wait_for(next);
            }
        }
        if !was_dug {
            self.wait_for(own);
        }
    }

    /// Moves a chunk to the front of the queue.
    fn wait_for(&mut self, chunk: Option<usize>) {
        let Some(chunk) = chunk else { return };
        self.waiting.retain(|other| *other != chunk);
        self.waiting.push(chunk);
    }

    /// Makes one of the waiting chunks. Call it once in each update, so that much work never holds up the picture.
    pub fn work(&mut self, world: &World) {
        let Some(chunk) = self.waiting.pop() else { return };
        self.shapes[chunk] = None; // gives its memory back first
        let (mesh, faces) = build(world, first_of(chunk));
        self.shapes[chunk] = Some(mesh.build());
        self.faces[chunk] = faces;
        self.made += 1;
    }

    pub fn draw(&self) {
        for (number, shape) in self.shapes.iter().enumerate() {
            if let Some(shape) = shape {
                draw(shape, first_of(number).corner() + middle());
            }
        }
    }
}

/// Which chunk a block is in, or nothing outside the world.
fn number_of(at: Spot) -> Option<usize> {
    at.number()?;
    Some((((at.y / SIZE) * ACROSS + at.z / SIZE) * ACROSS + at.x / SIZE) as usize)
}

/// The lowest corner of a chunk.
fn first_of(chunk: usize) -> Spot {
    let chunk = chunk as i32;
    spot(chunk % ACROSS, chunk / ACROSS / ACROSS, chunk / ACROSS % ACROSS).times(SIZE)
}

/// Shapes are built around their middle, because Porpoise asks how far a shape reaches from there to see whether it is in the picture.
fn middle() -> Vec3 {
    vec3(SIZE, SIZE, SIZE) / 2
}

/// The faces of a chunk that can be seen: those with air in front. Also says how many.
pub fn build(world: &World, first: Spot) -> (MeshBuilder, u32) {
    let mut mesh = MeshBuilder::with(Block::Dirt.side()).unlit();
    mesh.face([vec3(ROUND_SIZE, 0, 0); 4], BLACK);
    let mut faces = 0;
    for y in 0..SIZE {
        for z in 0..SIZE {
            for x in 0..SIZE {
                let inside = spot(x, y, z);
                faces += add_block(&mut mesh, world, inside, first.beside(inside));
            }
        }
    }
    (mesh, faces)
}

/// The ground below the world, for places where the lowest block is gone. Nobody can dig there, and without it the sky would show.
fn add_rock_below(mesh: &mut MeshBuilder, inside: Spot) -> u32 {
    let top = &SIDES[0];
    let corners = top.corners.map(|[x, _, z]| inside.beside(spot(x, 0, z)).corner() - middle());
    mesh.face_with_image(corners, rgb(ROCK_LIGHT, ROCK_LIGHT, ROCK_LIGHT), Some(Block::Stone.top()));
    1
}

/// `inside` counts from the corner of the chunk, and `at` from the corner of the world.
fn add_block(mesh: &mut MeshBuilder, world: &World, inside: Spot, at: Spot) -> u32 {
    let block = match world.get(at) {
        Some(Block::Air) if at.y == 0 => return add_rock_below(mesh, inside),
        Some(Block::Air) | None => return 0,
        Some(block) => block,
    };
    let mut faces = 0;
    for side in &SIDES {
        if world.is_solid(at.beside(side.towards)) {
            continue;
        }
        let picture = match side.towards.y {
            1 => block.top(),
            -1 => block.bottom(),
            _ => block.side(),
        };
        let corners = side.corners.map(|[x, y, z]| inside.beside(spot(x, y, z)).corner() - middle());
        mesh.face_with_image(corners, rgb(side.light, side.light, side.light), Some(picture));
        faces += 1;
    }
    faces
}
