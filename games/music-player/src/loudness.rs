//! How loud the song is, piece by piece, for the picture in the player.
use porpoise::prelude::*;

/// Moments of sound in one bar of the picture.
const BAR: u32 = 1024;
const LOUDEST: f32 = 32_767.0;

/// Samples are measured when they are sent to the sound chip, and shown when they are heard. So each value has its place in the song.
#[derive(Default)]
pub struct Loudness {
    bars: VecDeque<f32>,
    /// Which bar of the song is first in the list.
    first: u32,
    sum: f32,
    count: u32,
}

impl Loudness {
    /// Forgets everything. The next samples are from this place in the song.
    pub fn start_at(&mut self, moment: u32) {
        *self = Loudness { first: moment / BAR, ..Loudness::default() };
    }

    pub fn add(&mut self, samples: &[[i16; 2]]) {
        for [left, right] in samples {
            let part = (*left as f32 + *right as f32) / 2.0 / LOUDEST;
            self.sum += part * part;
            self.count += 1;
            if self.count == BAR {
                self.bars.push_back((self.sum / BAR as f32).root());
                self.sum = 0.0;
                self.count = 0;
            }
        }
    }

    /// Forgets bars that are more than `many` before this moment.
    pub fn forget_before(&mut self, moment: u32, many: u32) {
        let keep_from = (moment / BAR).saturating_sub(many);
        while self.first < keep_from && self.bars.pop_front().is_some() {
            self.first += 1;
        }
    }

    /// How loud it was so many bars before this moment, from 0 to 1.
    pub fn before(&self, moment: u32, bars: u32) -> f32 {
        let place = (moment / BAR).checked_sub(bars).and_then(|bar| bar.checked_sub(self.first));
        place.and_then(|place| self.bars.get(place as usize)).copied().unwrap_or(0.0)
    }
}
