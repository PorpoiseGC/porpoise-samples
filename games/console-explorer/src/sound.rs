//! What happens besides the picture: sounds, and the controller that shakes.
use crate::{BUSY, CALM, EFFECTS, FAN, explorer::*};
use porpoise::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The cube of the intro lands. Eight in a row.
    Knock = 0,
    Chord = 8,
    Move,
    Group,
    Change,
    Open,
    Back,
    Lift,
    Drop,
    LidOpen,
    LidShut,
    DiscIn,
    DiscOut,
    PowerOn,
    PowerOff,
    Reset,
    Ratchet1,
    Ratchet2,
    End,
    XRay,
    Solid,
}

/// Collected during an update.
#[derive(Default)]
pub struct Signals {
    /// A bit for each effect that begins now.
    pub effects: u32,
    /// For how many updates the controller shakes.
    pub shake: u16,
}

impl Signals {
    pub fn play(&mut self, effect: Effect) {
        self.effects |= 1 << effect as u32;
    }
    pub fn knock(&mut self, number: usize) {
        self.effects |= 1 << (Effect::Knock as usize + number);
    }
    pub fn has(&self, effect: Effect) -> bool {
        self.effects >> effect as u32 & 1 == 1
    }
}

/// What goes on all the time. The two pieces of music stay in step, and one fades into the other as the console comes apart.
pub struct Background {
    music: [Voice; 2],
    fan: Voice,
}

impl Background {
    fn start() -> Background {
        Background { music: Voice::start_together([CALM, BUSY], 0.0), fan: Voice::start(FAN, 0.0) }
    }

    fn mix(&self, explorer: &Explorer) {
        let machine = &explorer.machine;
        let turn = glide((machine.apart * 1.6).min(1.0)) * 90.0;
        let music = loudness(explorer.settings.music) * 0.62;
        let [calm, busy] = &self.music;
        calm.volume(music * turn.cosine());
        busy.volume(music * turn.sine());
        self.fan.volume(if machine.power { loudness(explorer.settings.effects) * 0.5 } else { 0.0 });
    }
}

/// Squared, because that is how steps in loudness sound even.
fn loudness(volume: i32) -> f32 {
    let part = volume as f32 / VOLUMES as f32;
    part * part
}

impl Explorer {
    /// The sound and the shaking of this update. The music waits until the intro is over.
    pub fn send_signals(&mut self) {
        sound_volume(loudness(self.settings.effects));
        for (number, sound) in EFFECTS.iter().enumerate() {
            if self.signals.effects >> number & 1 == 1 {
                play(**sound);
            }
        }
        if self.settings.rumble && self.signals.shake > 0 {
            rumble(1.0, self.signals.shake);
        }
        if self.mode != Mode::Intro && self.background.is_none() {
            self.background = Some(Background::start());
        }
        if let Some(background) = &self.background {
            background.mix(self);
        }
    }
}
