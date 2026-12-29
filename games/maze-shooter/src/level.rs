//! The cellar: its squares, the walls made from them, and how far you can see.
use crate::{BRICKS, CEILING, FLOOR, GATE, MOSS};
use porpoise::prelude::*;

pub const SQUARE: f32 = 4.0; // how wide a square of the text is in the world
const HIGH: f32 = 4.0;

pub struct Level {
    pub squares: Grid<char>,
    walls: Mesh,
    gate: Mesh,
    pub gates: Vec<Vec2>,
    pub exits: Vec<Vec2>,
    /// 0 is shut, 1 is open.
    pub open: f32,
}

impl Level {
    pub fn from_text(text: &str) -> Level {
        let squares = Grid::from_text(text);
        let walls = build_walls(&squares);
        let half = SQUARE / 2.0;
        let mut gate = MeshBuilder::with(GATE);
        gate.block(vec3(-half, 0, -half), vec3(half, HIGH, half), OFF_WHITE);
        Level { gates: find(&squares, 'G'), exits: find(&squares, 'E'), squares, walls, gate: gate.build(), open: 0.0 }
    }

    /// The middle of every square with this letter.
    pub fn find(&self, letter: char) -> Vec<Vec2> {
        find(&self.squares, letter)
    }

    /// The letter of the square that a point is in.
    pub fn at(&self, at: Vec2) -> char {
        let (x, y) = square_of(at);
        *self.squares.get(x, y).unwrap_or(&'#')
    }

    pub fn stops(&self, square: char) -> bool {
        is_wall(square) || (square == 'G' && self.open < 1.0)
    }

    /// Moves something round-shouldered through the cellar. It slides along walls.
    pub fn walk(&self, at: &mut Vec2, step: Vec2, half: f32) {
        let mut step = step;
        self.squares.move_and_slide(at, &mut step, vec2(half, half), SQUARE, |square| self.stops(*square));
    }

    /// How far it is from a point to the first wall in one direction.
    pub fn distance_to_wall(&self, from: Vec2, direction: Vec2) -> f32 {
        let hit = self.squares.raycast(from, direction, SQUARE, |square| self.stops(*square));
        hit.map_or(f32::INFINITY, |hit| hit.distance)
    }

    /// Whether nothing stands between two points.
    pub fn can_see(&self, from: Vec2, to: Vec2) -> bool {
        self.distance_to_wall(from, to - from) >= (to - from).length()
    }

    pub fn draw(&self) {
        draw(&self.walls, vec3(0, 0, 0));
        if self.open < 1.0 {
            for at in &self.gates {
                draw(&self.gate, vec3(at.x, -self.open * HIGH, at.y));
            }
        }
    }
}

fn find(squares: &Grid<char>, letter: char) -> Vec<Vec2> {
    squares.iter().filter(|(_, _, square)| **square == letter).map(|(x, y, _)| middle(x, y)).collect()
}

pub fn square_of(at: Vec2) -> (i32, i32) {
    ((at.x / SQUARE) as i32, (at.y / SQUARE) as i32)
}

pub fn middle(x: i32, y: i32) -> Vec2 {
    (vec2(x, y) + vec2(0.5, 0.5)) * SQUARE
}

pub fn is_wall(square: char) -> bool {
    matches!(square, '#' | '%')
}

/// One mesh for everything that never moves. Only sides that can be seen are in it.
fn build_walls(squares: &Grid<char>) -> Mesh {
    let mut mesh = MeshBuilder::with(BRICKS);
    for (x, y, square) in squares.iter() {
        if is_wall(*square) {
            continue;
        }
        add_floor_and_ceiling(&mut mesh, middle(x, y));
        for (right, down) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let picture = match squares.get(x + right, y + down) {
                Some('%') => MOSS,
                Some('#') => BRICKS,
                _ => continue,
            };
            add_wall(&mut mesh, middle(x, y), vec2(right, down), picture);
        }
    }
    mesh.build()
}

/// The side of a square that lies in the direction `towards`, seen from inside the square.
fn add_wall(mesh: &mut MeshBuilder, middle: Vec2, towards: Vec2, picture: Image) {
    let half = SQUARE / 2.0;
    let edge = middle + towards * half;
    let to_the_right = vec2(-towards.y, towards.x) * half;
    let (left, right) = (edge - to_the_right, edge + to_the_right);
    let corners =
        [vec3(left.x, 0, left.y), vec3(right.x, 0, right.y), vec3(right.x, HIGH, right.y), vec3(left.x, HIGH, left.y)];
    mesh.face_with_image(corners, OFF_WHITE, Some(picture));
}

fn add_floor_and_ceiling(mesh: &mut MeshBuilder, middle: Vec2) {
    let half = SQUARE / 2.0;
    let (left, right) = (middle.x - half, middle.x + half);
    let (far, near) = (middle.y - half, middle.y + half);
    let floor = [vec3(left, 0, near), vec3(right, 0, near), vec3(right, 0, far), vec3(left, 0, far)];
    let ceiling = [vec3(left, HIGH, far), vec3(right, HIGH, far), vec3(right, HIGH, near), vec3(left, HIGH, near)];
    mesh.face_with_image(floor, OFF_WHITE, Some(FLOOR));
    mesh.face_with_image(ceiling, OFF_WHITE, Some(CEILING));
}
