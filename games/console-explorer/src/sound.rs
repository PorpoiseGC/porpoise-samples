//! What happens besides the picture: sounds, and the controller that shakes.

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
