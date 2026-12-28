//! Sixteen keys on a controller. Most programs steer with 2, 4, 6 and 8, and fire with 5.
use porpoise::prelude::*;

const KEYS: [(Button, u8); 10] =
    [(UP, 0x2), (LEFT, 0x4), (RIGHT, 0x6), (DOWN, 0x8), (A, 0x5), (B, 0x0), (X, 0x7), (Y, 0x9), (L, 0x1), (R, 0x3)];
/// The same buttons while Z is held.
const WITH_Z: [(Button, u8); 6] = [(A, 0xA), (B, 0xB), (X, 0xC), (Y, 0xD), (L, 0xE), (R, 0xF)];

const STICK_COUNTS: f32 = 0.5;

/// One bit for each key that is down.
pub fn keys_down() -> u16 {
    let buttons: &[(Button, u8)] = if held(Z) { &WITH_Z } else { &KEYS };
    let mut keys = 0;
    for (button, key) in buttons {
        if held(*button) {
            keys |= 1 << key;
        }
    }
    keys | stick_keys(stick())
}

fn stick_keys(stick: Point) -> u16 {
    let directions = [(-stick.y, 0x2), (-stick.x, 0x4), (stick.x, 0x6), (stick.y, 0x8)];
    directions.iter().filter(|(far, _)| *far > STICK_COUNTS).map(|(_, key)| 1 << key).sum()
}
