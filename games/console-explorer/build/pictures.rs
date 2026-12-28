//! The pictures that the first explorer paints when it starts: the studio that shines on everything, the floor and the shadow. And its letters and the picture on the disc, from its files.
use porpoise_build::{Assets, Format, Letter, Texture};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Rgb = [f32; 3];

pub fn write_all(assets: &mut Assets, font: &[u8], disc: &[u8]) -> Result<()> {
    assets.texture("STUDIO_SHARP", Texture::new(128, 128, Format::Rgb565, colours(128, sharp)))?;
    assets.texture("STUDIO_DULL", Texture::new(32, 32, Format::Rgb565, colours(32, dull)))?;
    assets
        .code("pub static STUDIO: porpoise::model::Room = porpoise::model::Room { sharp: &STUDIO_SHARP, dull: &STUDIO_DULL };\n");
    assets.texture("SOFT_TEXTURE", Texture::new(64, 64, Format::I8, shades(64, soft)))?;
    assets.image("SOFT", "SOFT_TEXTURE", (64, 64), [0, 0, 64, 64])?;

    let pixels = [64, 32, 16, 8].into_iter().flat_map(|size| shades(size, tile)).collect();
    let texture = Texture::new(64, 64, Format::I8, pixels);
    assets.texture("TILE_TEXTURE", Texture { levels: 4, repeat: true, sharper: 5, quick: true, ..texture })?;
    assets.image("TILE", "TILE_TEXTURE", (64, 64), [0, 0, 64, 64])?;

    let texture = Texture::new(256, 256, Format::Rgb565, disc.to_vec());
    assets.texture("LABEL_TEXTURE", Texture { levels: 6, sharper: 4, slanted: 1, ..texture })?;
    assets.image("LABEL", "LABEL_TEXTURE", (256, 256), [0, 0, 256, 256])?;
    write_font(assets, font)
}

/// A studio, looked up by the direction a surface faces. Warm lamps, cool walls, and the violet of the table from below. Seen from the side everything shines more, so the rim is bright.
fn studio(u: f32, v: f32) -> Rgb {
    let q = (u * u + v * v).min(1.0);
    let z = (1.0 - q).max(0.0).sqrt();
    let (x, y, ahead) = (2.0 * u * z, 2.0 * v * z, 2.0 * z * z - 1.0); // where the light that is thrown back comes from
    let part = |v: f32| v.clamp(0.0, 1.0);
    let up = part(y * 0.5 + 0.5);
    let up = up * up * (3.0 - 2.0 * up);
    let dim = 0.45 + 0.55 * part(1.0 - ahead);
    let lamp = part((0.44 - (x + 0.48).abs()) * 9.0) * part((0.26 - (y - 0.62).abs()) * 9.0);
    let strip = part((0.07 - (x - 0.93).abs()) * 14.0) * part((0.7 - (y - 0.1).abs()) * 4.0);
    let rim = q * q * q * q;
    let (dark, light) = ([0.035, 0.02, 0.08], [0.21, 0.215, 0.24]);
    let (warm, cool, edge) = ([1.0, 0.93, 0.82], [0.74, 0.80, 0.95], [0.32, 0.33, 0.40]);
    std::array::from_fn(|i| {
        (dark[i] + (light[i] - dark[i]) * up) * dim + warm[i] * lamp + cool[i] * strip + edge[i] * rim
    })
}

fn sharp(x: usize, y: usize) -> Rgb {
    studio((x as f32 - 63.5) / 64.0, (63.5 - y as f32) / 64.0)
}

/// The same out of focus. Plastic throws back little of it.
fn dull(x: usize, y: usize) -> Rgb {
    let (mut sum, mut all) = ([0.0; 3], 0.0);
    for down in -4..=4 {
        for across in -4..=4 {
            let weight = 1.0 / (4 + down * down + across * across) as f32;
            let near = |middle: f32, by: i32| (middle + by as f32 * 0.11).clamp(-0.99, 0.99);
            let colour = studio(near((x as f32 - 15.5) / 16.0, down), near((15.5 - y as f32) / 16.0, across));
            for (sum, part) in sum.iter_mut().zip(colour) {
                *sum += part * weight;
            }
            all += weight;
        }
    }
    sum.map(|part| part * 1.15 / all)
}

/// A soft round shadow.
fn soft(x: usize, y: usize, _: usize) -> f32 {
    let (u, v) = ((x as f32 - 31.5) / 32.0, (31.5 - y as f32) / 32.0);
    let k = (1.0 - (u * u + v * v).sqrt()).max(0.0);
    k * k * (3.0 - 2.0 * k)
}

/// A floor tile with round corners: bright along its edge, faint inside.
fn tile(x: usize, y: usize, size: usize) -> f32 {
    let one = |k: usize| {
        let side = |at: usize, k: usize| ((at as f32 + (k as f32 + 0.5) / 4.0) / size as f32 * 2.0 - 1.0).abs();
        let (a, c) = ((side(x, k % 4) - 0.72).max(0.0), (side(y, k / 4) - 0.72).max(0.0));
        let inside = 0.2 - (a * a + c * c).sqrt();
        let edge = inside < 0.045 && (a > 0.0 || c > 0.0);
        if inside < 0.0 {
            0.0
        } else if edge {
            1.0
        } else {
            0.2
        }
    };
    (0..16).map(one).sum::<f32>() / 16.0
}

/// The chip reads colours in blocks of 4 by 4.
fn colours(size: usize, dot: impl Fn(usize, usize) -> Rgb) -> Vec<u8> {
    let pack = |[r, g, b]: Rgb| {
        let part = |v: f32, most: f32| (v.clamp(0.0, 1.0) * most + 0.5) as u16;
        (part(r, 31.0) << 11 | part(g, 63.0) << 5 | part(b, 31.0)).to_be_bytes()
    };
    blocks(size, 4, 4).into_iter().flat_map(|(x, y)| pack(dot(x, y))).collect()
}

/// And shades in blocks of 8 by 4.
fn shades(size: usize, dot: impl Fn(usize, usize, usize) -> f32) -> Vec<u8> {
    blocks(size, 8, 4).into_iter().map(|(x, y)| (dot(x, y, size) * 255.0) as u8).collect()
}

fn blocks(size: usize, wide: usize, high: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for top in (0..size).step_by(high) {
        for left in (0..size).step_by(wide) {
            out.extend((top..top + high).flat_map(|y| (left..left + wide).map(move |x| (x, y))));
        }
    }
    out
}

/// The file: width, height, fonts and pictures. Then for each font how far down its letters stand and how high a line is, then 224 letters for each font from the space on, the pictures, and the dots.
fn write_font(assets: &mut Assets, file: &[u8]) -> Result<()> {
    const LETTERS: usize = 224;
    const LETTER: usize = 14;
    let number = |at: usize| i16::from_be_bytes([file[at], file[at + 1]]) as i32;
    let size = |at: usize| number(at) as usize;
    let sheet = (size(0), size(2));
    let (fonts, pictures) = (size(4), size(6));
    let letters = 8 + fonts * 4;
    let parts = letters + fonts * LETTERS * LETTER;
    let dots = (parts + pictures * 8).next_multiple_of(32);
    assets.texture("SHEET", Texture::new(sheet.0, sheet.1, Format::I4, file[dots..].to_vec()))?;

    for (font, name) in ["WORDS", "NAMES"].into_iter().enumerate() {
        let (ascent, height) = (number(8 + font * 4), size(10 + font * 4));
        let letter = |i: usize| {
            let at = letters + (font * LETTERS + i) * LETTER;
            Letter {
                at: (size(at), size(at + 2)),
                size: (size(at + 4), size(at + 6)),
                offset: (number(at + 8), ascent + number(at + 10)),
                step: number(at + 12) as f32 / 64.0,
            }
        };
        assets.font(name, "SHEET", sheet, height, &(0..LETTERS).map(letter).collect::<Vec<_>>())?;
    }
    for (i, name) in ["DOT", "DISC", "RING", "CROSS", "STICK", "TRIGGER"].into_iter().enumerate() {
        let at = parts + i * 8;
        assets.image(name, "SHEET", sheet, [size(at), size(at + 2), size(at + 4), size(at + 6)])?;
    }
    let at = parts + 8; // rounded corners are quarters of the disc
    let [left, top, wide, high] = [size(at), size(at + 2), size(at + 4) / 2, size(at + 6) / 2];
    for (i, name) in ["ROUND_TOP_LEFT", "ROUND_TOP_RIGHT", "ROUND_LOW_LEFT", "ROUND_LOW_RIGHT"].into_iter().enumerate()
    {
        assets.image(name, "SHEET", sheet, [left + i % 2 * wide, top + i / 2 * high, wide, high])?;
    }
    Ok(())
}
