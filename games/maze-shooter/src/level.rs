//! The cellar: its squares, the walls made from them, and how far you can see.
use crate::{BRICKS, CEILING, FLOOR, GATE, MOSS};
use kit::prelude::*;

pub const SQUARE: f32 = 4.0; // how wide a square of the text is in the world
const HIGH: f32 = 4.0;
const LOOK_STEP: f32 = 0.25; // how finely a look or a shot feels its way

pub struct Level {
    pub squares: Grid<char>,
    walls: Solid,
    gate: Solid,
    pub gates: Vec<Point>,
    pub exits: Vec<Point>,
    /// 0 is shut, 1 is open.
    pub open: f32,
}

impl Level {
    pub fn from_text(text: &str) -> Level {
        let squares = Grid::from_text(text);
        let walls = build_walls(&squares);
        let half = SQUARE / 2.0;
        let mut gate = Mesh::with(GATE);
        gate.block(place(-half, 0, -half), place(half, HIGH, half), WHITE);
        Level { gates: find(&squares, 'G'), exits: find(&squares, 'E'), squares, walls, gate: gate.build(), open: 0.0 }
    }

    /// The middle of every square with this letter.
    pub fn find(&self, letter: char) -> Vec<Point> {
        find(&self.squares, letter)
    }

    /// The letter of the square that a point is in.
    pub fn at(&self, at: Point) -> char {
        let (x, y) = square_of(at);
        *self.squares.get(x, y).unwrap_or(&'#')
    }

    pub fn stops(&self, square: char) -> bool {
        is_wall(square) || (square == 'G' && self.open < 1.0)
    }

    /// Moves something round-shouldered through the cellar. It slides along walls.
    pub fn walk(&self, at: &mut Point, step: Point, half: f32) {
        let mut step = step;
        self.squares.slide(at, &mut step, point(half, half), SQUARE, |square| self.stops(*square));
    }

    /// How far it is from a point to the first wall in one direction.
    pub fn distance_to_wall(&self, from: Point, direction: Point) -> f32 {
        let mut far = 0.0;
        while !self.stops(self.at(from + direction * far)) {
            far += LOOK_STEP;
        }
        far
    }

    /// Whether nothing stands between two points.
    pub fn can_see(&self, from: Point, to: Point) -> bool {
        let steps = ((to - from).length() / LOOK_STEP) as i32;
        (0..steps).all(|step| !self.stops(self.at(from.mix(to, step as f32 / steps as f32))))
    }

    pub fn draw(&self) {
        draw(&self.walls, place(0, 0, 0));
        if self.open < 1.0 {
            for at in &self.gates {
                draw(&self.gate, place(at.x, -self.open * HIGH, at.y));
            }
        }
    }
}

fn find(squares: &Grid<char>, letter: char) -> Vec<Point> {
    squares.each().filter(|(_, _, square)| **square == letter).map(|(x, y, _)| middle(x, y)).collect()
}

pub fn square_of(at: Point) -> (i32, i32) {
    ((at.x / SQUARE) as i32, (at.y / SQUARE) as i32)
}

pub fn middle(x: i32, y: i32) -> Point {
    (point(x, y) + point(0.5, 0.5)) * SQUARE
}

pub fn is_wall(square: char) -> bool {
    matches!(square, '#' | '%')
}

/// One mesh for everything that never moves. Only sides that can be seen are in it.
fn build_walls(squares: &Grid<char>) -> Solid {
    let mut mesh = Mesh::with(BRICKS);
    for (x, y, square) in squares.each() {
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
            add_wall(&mut mesh, middle(x, y), point(right, down), picture);
        }
    }
    mesh.build()
}

/// The side of a square that lies in the direction `towards`, seen from inside the square.
fn add_wall(mesh: &mut Mesh, middle: Point, towards: Point, picture: Image) {
    let half = SQUARE / 2.0;
    let edge = middle + towards * half;
    let to_the_right = point(-towards.y, towards.x) * half;
    let (left, right) = (edge - to_the_right, edge + to_the_right);
    let corners = [
        place(left.x, 0, left.y),
        place(right.x, 0, right.y),
        place(right.x, HIGH, right.y),
        place(left.x, HIGH, left.y),
    ];
    mesh.face_with(corners, WHITE, Some(picture));
}

fn add_floor_and_ceiling(mesh: &mut Mesh, middle: Point) {
    let half = SQUARE / 2.0;
    let (left, right) = (middle.x - half, middle.x + half);
    let (far, near) = (middle.y - half, middle.y + half);
    let floor = [place(left, 0, near), place(right, 0, near), place(right, 0, far), place(left, 0, far)];
    let ceiling = [place(left, HIGH, far), place(right, HIGH, far), place(right, HIGH, near), place(left, HIGH, near)];
    mesh.face_with(floor, WHITE, Some(FLOOR));
    mesh.face_with(ceiling, WHITE, Some(CEILING));
}
