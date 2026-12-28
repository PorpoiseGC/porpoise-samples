//! The background: a glow in the colour of the case, and a floor of tiles like those of the intro. It is drawn after the console, so what is covered costs nothing.
use crate::explorer::*;
use porpoise::prelude::*;

const FLOOR_DROP: f32 = 60.0;
const ACROSS: usize = 12;
const DOWN: usize = 8;

const HIGH: Colour = rgb(78, 82, 108);
const LOW: Colour = rgb(30, 31, 46);
/// For the indigo, black, platinum and spice case.
const GLOW: [Colour; 4] = [rgb(104, 124, 172), rgb(92, 126, 158), rgb(154, 164, 192), rgb(214, 138, 84)];
const TILES: [Colour; 4] = [rgb(176, 168, 255), rgb(140, 190, 230), rgb(214, 222, 246), rgb(255, 196, 140)];
const SHADOW: Colour = rgb(8, 8, 14);

pub fn draw_backdrop(explorer: &Explorer) {
    behind(|| glow(explorer));
    floor(explorer);
}

/// Only the corners of a net are worked out, so it costs no more than a plain picture.
fn glow(explorer: &Explorer) {
    let glow = GLOW[explorer.machine.scheme % GLOW.len()];
    let middle = point(320.0, 240.0 - explorer.lifted() * 240.0);
    let colour = |x: usize, y: usize| {
        let (across, down) = (x as f32 / ACROSS as f32, y as f32 / DOWN as f32);
        let (u, v) = ((across * 640.0 - middle.x) / 430.0, (down * 480.0 - middle.y + 40.0) / 330.0);
        let near = (1.0 - u * u - v * v).max(0.0);
        between(between(HIGH, LOW, down), glow, near * near * 0.62)
    };
    let (wide, high) = (page_width() / ACROSS as f32, 480.0 / DOWN as f32);
    let mut above: [Colour; ACROSS + 1] = core::array::from_fn(|x| colour(x, 0));
    for y in 0..DOWN {
        let below: [Colour; ACROSS + 1] = core::array::from_fn(|x| colour(x, y + 1));
        for x in 0..ACROSS {
            let at = |right: usize, down: usize| point((x + right) as f32 * wide, (y + down) as f32 * high);
            // From the bottom left, so that the face is cut the same way everywhere.
            blend([at(0, 1), at(0, 0), at(1, 0), at(1, 1)], [below[x], above[x], above[x + 1], below[x + 1]]);
        }
        above = below;
    }
}

/// Rounds to the nearest colour, so that a slow change has no steps.
fn between(one: Colour, other: Colour, part: f32) -> Colour {
    let (a, b) = (one.0.to_be_bytes(), other.0.to_be_bytes());
    Colour(u32::from_be_bytes(core::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * part + 0.5) as u8)))
}

/// The floor sinks as the console comes apart. It is gone from below, and while a part is in the hand.
fn floor(explorer: &Explorer) {
    let (apart, scenery) = (explorer.machine.apart, &explorer.scenery);
    let here = (1.0 - explorer.alone) * (explorer.eye.pitch * 0.10472).clamp(0.0, 1.0);
    if here <= 0.0 {
        return;
    }
    let tiles = TILES[explorer.machine.scheme % TILES.len()];
    draw(scenery.floor().tint(tiles.fade(here)), place(0, -FLOOR_DROP * apart, 0));

    let dark = here * (1.0 - (apart * 6.0).min(1.0));
    if dark <= 0.0 {
        return;
    }
    draw(scenery.shadow().tint(SHADOW.fade(dark * 190.0 / 255.0)), place(0, 0, 0));
    for (which, x) in [-165, 165].into_iter().enumerate() {
        if explorer.machine.known.controllers[which].is_some() {
            let plugged = explorer.machine.plugged[which];
            let shadow = scenery.hand_shadow().tint(SHADOW.fade(dark * plugged * 150.0 / 255.0));
            draw(shadow, place(x, 0, 215.0 + 190.0 * (1.0 - plugged)));
        }
    }
}
