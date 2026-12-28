//! Where everything on the table is, in pixels of the screen. The physics and the drawing both read it here.
use kit::prelude::*;

pub const TABLE_LEFT: f32 = 170.0;
pub const TABLE_RIGHT: f32 = 470.0;
/// The wall between the table and the lane where a ball starts.
pub const LANE: f32 = 440.0;
pub const DRAIN: f32 = 470.0; // a ball below this is lost

pub const BALL_RADIUS: f32 = 9.0; // half as wide as it is
pub const WALL_HALF: f32 = 3.0;
pub const BALL_WAITS: Point = Point { x: 455.5, y: 443.0 };

pub const BUMPERS: [Point; 3] =
    [Point { x: 258.0, y: 132.0 }, Point { x: 348.0, y: 132.0 }, Point { x: 303.0, y: 200.0 }];
pub const BUMPER_RADIUS: f32 = 25.0; // half as wide as it is

pub const TARGETS: [Point; 3] =
    [Point { x: 179.0, y: 218.0 }, Point { x: 179.0, y: 248.0 }, Point { x: 179.0, y: 278.0 }];
pub const TARGET_HALF: Point = Point { x: 6.0, y: 13.0 }; // half its size

/// Corners of the triangles above the flippers. The first two are the side that kicks.
pub const SLINGS: [[Point; 3]; 2] = [
    [Point { x: 204.0, y: 292.0 }, Point { x: 236.0, y: 366.0 }, Point { x: 204.0, y: 342.0 }],
    [Point { x: 406.0, y: 292.0 }, Point { x: 374.0, y: 366.0 }, Point { x: 406.0, y: 342.0 }],
];

/// Lines that the ball bounces off, each from point to point.
pub const WALLS: [&[(f32, f32)]; 4] = [
    // The outside: up on the left, over the top, and down on the right.
    &[
        (TABLE_LEFT, 352.0),
        (TABLE_LEFT, 110.0),
        (182.0, 70.0),
        (210.0, 40.0),
        (255.0, 26.0),
        (390.0, 26.0),
        (432.0, 38.0),
        (459.0, 66.0),
        (TABLE_RIGHT, 104.0),
        (TABLE_RIGHT, 456.0),
        (LANE, 456.0),
    ],
    &[(LANE, 456.0), (LANE, 150.0)],
    // The slopes that lead to the flippers.
    &[(TABLE_LEFT, 352.0), (230.0, 405.0)],
    &[(LANE, 352.0), (380.0, 405.0)],
];
/// Closes the lane as soon as the ball has left it.
pub const GATE: [(f32, f32); 2] = [(LANE, 150.0), (TABLE_RIGHT, 112.0)];

pub const PIVOTS: [Point; 2] = [Point { x: 234.0, y: 412.0 }, Point { x: 376.0, y: 412.0 }];
pub const FLIPPER_LONG: f32 = 54.0; // from the pivot to the middle of its round tip
pub const FLIPPER_HALF: f32 = 6.5; // half
pub const FLIPPER_REST: f32 = 28.0; // degrees down from level, and as far up when it is lifted

/// What a ball can touch.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Wall,
    Flipper,
    Bumper(usize),
    Target(usize),
    Sling(usize),
}
