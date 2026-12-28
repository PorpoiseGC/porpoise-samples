//! The screen of the CHIP-8 as a picture. Programs take things away and draw them again to move them, which flickers. So a dot fades out slowly, as on an old TV.
use crate::chip::{Chip, HEIGHT, WIDTH};
use porpoise::prelude::*;

const DOT: f32 = 9.0; // pixels on the TV
const FADE: u8 = 40; // of 255, in each update
const DARK: Colour = rgb(16, 28, 34);
const BRIGHT: Colour = rgb(140, 240, 190);

pub struct Screen {
    picture: Picture,
    light: [u8; WIDTH * HEIGHT],
}

impl Default for Screen {
    fn default() -> Screen {
        let mut picture = Picture::new(WIDTH as u16, HEIGHT as u16).sharp();
        picture.fill(DARK);
        Screen { picture, light: [0; WIDTH * HEIGHT] }
    }
}

impl Screen {
    /// Once in each update. Only dots that change are painted.
    pub fn follow(&mut self, chip: &Chip) {
        for (place, light) in self.light.iter_mut().enumerate() {
            let (x, y) = (place % WIDTH, place / WIDTH);
            let new = next_light(*light, chip.is_on(x, y));
            if new != *light {
                *light = new;
                self.picture.set(x, y, DARK.mix(BRIGHT, new as f32 / 255.0));
            }
        }
    }

    pub fn draw(&self, middle: Point) {
        let (width, height) = (WIDTH as f32 * DOT, HEIGHT as f32 * DOT);
        let corner = middle - point(width / 2.0, height / 2.0);
        rectangle(corner.x - 6.0, corner.y - 6.0, width + 12.0, height + 12.0, GREY.fade(0.4));
        draw(self.picture.image().scale(DOT), middle);
    }
}

/// On at once, off slowly.
pub fn next_light(light: u8, is_on: bool) -> u8 {
    if is_on { 255 } else { light.saturating_sub(FADE) }
}
