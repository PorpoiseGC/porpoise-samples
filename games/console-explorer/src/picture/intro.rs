//! The intro, seen from the same side as in the web version.
use super::words::*;
use crate::{
    behaviour::intro::{ROLL, ROLLS},
    explorer::*,
};
use porpoise::prelude::*;

const CUBE: f32 = 54.0;
const WAYS: [(f32, f32); ROLLS] =
    [(1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 1.0), (-1.0, 0.0), (-1.0, 0.0), (0.0, -1.0), (0.0, -1.0)];
const NIGHT: Colour = rgb(15, 13, 28);
const EDGE: Colour = rgb(179, 171, 255);
const SIDE: Colour = rgb(106, 95, 208);
const TOP: Colour = rgb(143, 134, 238);

pub fn draw(explorer: &Explorer) {
    let intro = &explorer.intro;
    let (solid, time) = (intro.veil, intro.time / ROLL);
    rectangle(0, 0, page_width(), 480, NIGHT.fade(solid));
    let mut tile = (-CUBE, -CUBE);
    for (i, way) in WAYS.into_iter().enumerate() {
        let lit = if i == 0 && time < 0.05 { 0.0 } else { ((time - i as f32) * 4.0).clamp(0.0, 1.0) };
        draw_tile(tile, solid * (0.08 + 0.92 * lit));
        tile = (tile.0 + way.0 * CUBE, tile.1 + way.1 * CUBE);
    }

    let done = (time as usize).min(ROLLS);
    let rolled = |(x, z), way: &(f32, f32)| (x + way.0 * CUBE, z + way.1 * CUBE);
    let (x, z) = WAYS[..done].iter().fold((-CUBE, -CUBE), rolled);
    let way = WAYS[done % ROLLS];
    let part = if done < ROLLS { time - done as f32 } else { 0.0 };
    let angle = curve(part, (0.5, 0.0), (0.8, 0.6)) * 90.0;
    cube(place(x, CUBE / 2.0, z), CUBE, place(way.0, 0, way.1), angle, solid);
    if intro.ending > 0.0 {
        let grown = curve(intro.ending / 0.42, (0.2, 1.3), (0.4, 1.0));
        let middle = place(0, CUBE * (0.15 + 1.35 * grown), 0);
        cube(middle, CUBE * 3.0 * (0.1 + 0.9 * grown), place(1, 0, 0), 0.0, solid);
    }

    let name = "GameCube Explorer";
    let fade = solid * (intro.time * 2.0).min(1.0);
    large(page_width() / 2.0 - width_of_name(name) / 2.0, 396.0, LIGHT.fade(fade), name);
}

/// Where a place is on the page, seen from above and from a corner.
fn spot(at: Place) -> Point {
    const DIAGONAL: f32 = core::f32::consts::FRAC_1_SQRT_2;
    let (side, near) = ((at.x - at.z) * DIAGONAL, (at.x + at.z) * DIAGONAL);
    point(page_width() / 2.0 + side, 258.0 - at.y * 0.84805 + near * 0.52992)
}

fn draw_tile((x, z): (f32, f32), solid: f32) {
    let half = CUBE / 2.0 - 2.0;
    let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
    face(corners.map(|(a, b)| place(x + a, 0, z + b)), 0.06, EDGE.fade(solid), SIDE.fade(solid));
}

/// Four corners, clockwise as seen. It is left out if it faces away.
fn face(corners: [Place; 4], inset: f32, edge: Colour, fill: Colour) {
    let outer = corners.map(spot);
    let (a, b) = (outer[1] - outer[0], outer[2] - outer[0]);
    if a.x * b.y - a.y * b.x <= 0.0 {
        return;
    }
    shape(outer, edge);
    let middle = (corners[0] + corners[2]) * 0.5;
    shape(corners.map(|corner| spot(corner.mix(middle, inset))), fill);
}

/// `roll` is the way it tips over, around the edge it stands on.
fn cube(middle: Place, size: f32, roll: Place, angle: f32, solid: f32) {
    const FACES: [[(i8, i8, i8); 4]; 6] = [
        [(-1, 1, -1), (1, 1, -1), (1, 1, 1), (-1, 1, 1)],
        [(-1, 1, 1), (1, 1, 1), (1, -1, 1), (-1, -1, 1)],
        [(1, 1, 1), (1, 1, -1), (1, -1, -1), (1, -1, 1)],
        [(-1, -1, 1), (1, -1, 1), (1, -1, -1), (-1, -1, -1)],
        [(1, 1, -1), (-1, 1, -1), (-1, -1, -1), (1, -1, -1)],
        [(-1, 1, -1), (-1, 1, 1), (-1, -1, 1), (-1, -1, -1)],
    ];
    let half = size / 2.0;
    let (sine, cosine) = (angle.sine(), angle.cosine());
    let turned = |(x, y, z)| {
        let corner = place(x, y, z) * half;
        let (along, high) = (corner.dot(roll) - half, corner.y + half);
        let side = corner - roll * (along + half) - place(0, corner.y, 0);
        let turned = roll * (half + along * cosine + high * sine);
        middle + side + turned + place(0, high * cosine - along * sine - half, 0)
    };
    for (i, corners) in FACES.into_iter().enumerate() {
        let fill = if i == 0 { TOP } else { SIDE };
        face(corners.map(turned), 3.2 / size, EDGE.fade(solid), fill.fade(solid));
    }
}

/// The curves that web pages use for movement, through two points.
fn curve(time: f32, one: (f32, f32), two: (f32, f32)) -> f32 {
    if time <= 0.0 || time >= 1.0 {
        return time.clamp(0.0, 1.0);
    }
    let at = |u: f32, one: f32, two: f32| {
        let left = 1.0 - u;
        3.0 * u * left * left * one + 3.0 * u * u * left * two + u * u * u
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..14 {
        let middle = (low + high) / 2.0;
        if at(middle, one.0, two.0) < time { low = middle } else { high = middle }
    }
    at(low, one.1, two.1)
}
