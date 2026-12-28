//! The CHIP-8 itself. Nothing here knows about the console: bytes go in, and dots, a beep and new numbers come out.
//!
//! It has 4096 bytes of memory, sixteen numbers called V0 to VF, one address called I, a screen of 64 by 32 dots, sixteen keys, and two timers that count down 60 times a second. An instruction is two bytes. In the names below, `x` and `y` say which of the sixteen numbers, `n` is the last digit, `nn` the last two and `nnn` the last three.
use porpoise::prelude::{Vec, vec};

pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;
pub const FIRST: usize = 0x200; // where programs begin
pub const LARGEST: usize = MEMORY - FIRST;

const MEMORY: usize = 4096;
const FLAG: usize = 0xF; // VF also says whether something was carried over or hit
const CALLS: usize = 16; // how deep calls can go

/// Pictures of the digits 0 to F. Each is five rows of four dots.
const DIGITS: [[u8; 5]; 16] = [
    [0x60, 0x90, 0x90, 0x90, 0x60],
    [0x20, 0x60, 0x20, 0x20, 0x70],
    [0xE0, 0x10, 0x60, 0x80, 0xF0],
    [0xE0, 0x10, 0x60, 0x10, 0xE0],
    [0x90, 0x90, 0xF0, 0x10, 0x10],
    [0xF0, 0x80, 0xE0, 0x10, 0xE0],
    [0x60, 0x80, 0xE0, 0x90, 0x60],
    [0xF0, 0x10, 0x20, 0x40, 0x40],
    [0x60, 0x90, 0x60, 0x90, 0x60],
    [0x60, 0x90, 0x70, 0x10, 0x60],
    [0x60, 0x90, 0xF0, 0x90, 0x90],
    [0xE0, 0x90, 0xE0, 0x90, 0xE0],
    [0x70, 0x80, 0x80, 0x80, 0x70],
    [0xE0, 0x90, 0x90, 0x90, 0xE0],
    [0xF0, 0x80, 0xE0, 0x80, 0xF0],
    [0xF0, 0x80, 0xE0, 0x80, 0x80],
];

/// Why a program cannot go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// No CHIP-8 knows this instruction.
    Unknown(u16),
    OutsideMemory,
    TooManyCalls,
    /// It wants to go back from a call that never was.
    NoCall,
}

pub struct Chip {
    pub memory: [u8; MEMORY],
    pub v: [u8; 16],
    pub i: usize,
    /// Where the next instruction is.
    pub at: usize,
    pub calls: Vec<usize>,
    pub delay: u8,
    pub beep: u8,
    /// One bit for each key, 0 to F.
    pub keys: u16,
    /// The key that went down while the program waits for one.
    waiting: Option<u8>,
    /// A row is 64 bits, and the highest is the dot at the left.
    pub rows: [u64; HEIGHT],
}

impl Chip {
    /// A fresh computer with a program in its memory. What does not fit is left out, so look at `LARGEST` first.
    pub fn with(program: &[u8]) -> Chip {
        let mut memory = [0; MEMORY];
        memory[..DIGITS.as_flattened().len()].copy_from_slice(DIGITS.as_flattened());
        for (place, byte) in memory[FIRST..].iter_mut().zip(program) {
            *place = *byte;
        }
        Chip {
            memory,
            v: [0; 16],
            i: 0,
            at: FIRST,
            calls: vec![],
            delay: 0,
            beep: 0,
            keys: 0,
            waiting: None,
            rows: [0; HEIGHT],
        }
    }

    /// The timers count down. Call this 60 times a second.
    pub fn tick(&mut self) {
        self.delay = self.delay.saturating_sub(1);
        self.beep = self.beep.saturating_sub(1);
    }

    pub fn is_on(&self, x: usize, y: usize) -> bool {
        self.rows[y] >> (WIDTH - 1 - x) & 1 == 1
    }

    /// Does one instruction. `chance` is any number, for programs that want a random one.
    pub fn step(&mut self, chance: u8) -> Result<(), Trouble> {
        let word = self.instruction()?;
        self.at += 2;
        let (x, y) = ((word >> 8 & 0xF) as usize, (word >> 4 & 0xF) as usize);
        let (n, nn, nnn) = (word & 0xF, word as u8, (word & 0xFFF) as usize);
        match word >> 12 {
            0x0 => return self.clear_or_leave(word),
            0x1 => self.at = nnn,
            0x2 => return self.call(nnn),
            0x3 => self.skip_if(self.v[x] == nn),
            0x4 => self.skip_if(self.v[x] != nn),
            0x5 if n == 0 => self.skip_if(self.v[x] == self.v[y]),
            0x6 => self.v[x] = nn,
            0x7 => self.v[x] = self.v[x].wrapping_add(nn),
            0x8 => return self.calculate(word, x, self.v[y]),
            0x9 if n == 0 => self.skip_if(self.v[x] != self.v[y]),
            0xA => self.i = nnn,
            0xB => self.at = nnn + self.v[0] as usize,
            0xC => self.v[x] = chance & nn,
            0xD => return self.draw(self.v[x] as usize % WIDTH, self.v[y] as usize % HEIGHT, n as usize),
            0xE => return self.look_at_key(word, self.v[x]),
            0xF => return self.other(word, x),
            _ => return Err(Trouble::Unknown(word)),
        }
        Ok(())
    }

    fn instruction(&self) -> Result<u16, Trouble> {
        let bytes = self.memory.get(self.at..self.at + 2).ok_or(Trouble::OutsideMemory)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    fn skip_if(&mut self, yes: bool) {
        if yes {
            self.at += 2;
        }
    }

    fn clear_or_leave(&mut self, word: u16) -> Result<(), Trouble> {
        match word {
            0x00E0 => self.rows = [0; HEIGHT],
            0x00EE => self.at = self.calls.pop().ok_or(Trouble::NoCall)?,
            _ => return Err(Trouble::Unknown(word)),
        }
        Ok(())
    }

    fn call(&mut self, to: usize) -> Result<(), Trouble> {
        if self.calls.len() == CALLS {
            return Err(Trouble::TooManyCalls);
        }
        self.calls.push(self.at);
        self.at = to;
        Ok(())
    }

    /// 8xy0 to 8xyE. Shifts work on Vx alone, as in most programs written since the 1990s; the first CHIP-8 took Vy.
    fn calculate(&mut self, word: u16, x: usize, other: u8) -> Result<(), Trouble> {
        let one = self.v[x];
        let (value, flag) = match word & 0xF {
            0x0 => (other, None),
            0x1 => (one | other, None),
            0x2 => (one & other, None),
            0x3 => (one ^ other, None),
            0x4 => (one.wrapping_add(other), Some(one.checked_add(other).is_none())),
            0x5 => (one.wrapping_sub(other), Some(one >= other)),
            0x6 => (one >> 1, Some(one & 1 == 1)),
            0x7 => (other.wrapping_sub(one), Some(other >= one)),
            0xE => (one << 1, Some(one & 0x80 != 0)),
            _ => return Err(Trouble::Unknown(word)),
        };
        self.v[x] = value;
        if let Some(flag) = flag {
            self.v[FLAG] = flag as u8; // last, so the flag wins when x is F
        }
        Ok(())
    }

    /// Dxyn: turns dots over, `n` rows of eight. VF says whether one went off. What is outside the screen is cut off.
    fn draw(&mut self, x: usize, y: usize, n: usize) -> Result<(), Trouble> {
        let picture = self.memory.get(self.i..self.i + n).ok_or(Trouble::OutsideMemory)?;
        let mut hit = false;
        for (row, byte) in self.rows[y..].iter_mut().zip(picture) {
            let dots = (*byte as u64) << (WIDTH - 8) >> x;
            hit |= *row & dots != 0;
            *row ^= dots;
        }
        self.v[FLAG] = hit as u8;
        Ok(())
    }

    fn look_at_key(&mut self, word: u16, key: u8) -> Result<(), Trouble> {
        let is_down = self.keys >> (key & 0xF) & 1 == 1;
        match word & 0xFF {
            0x9E => self.skip_if(is_down),
            0xA1 => self.skip_if(!is_down),
            _ => return Err(Trouble::Unknown(word)),
        }
        Ok(())
    }

    /// Fx07 to Fx65: timers, keys, digits and memory. Storing and loading leave I as it is; the first CHIP-8 moved it.
    fn other(&mut self, word: u16, x: usize) -> Result<(), Trouble> {
        let value = self.v[x];
        match word & 0xFF {
            0x07 => self.v[x] = self.delay,
            0x0A => self.wait_for_key(x),
            0x15 => self.delay = value,
            0x18 => self.beep = value,
            0x1E => self.i += value as usize,
            0x29 => self.i = (value & 0xF) as usize * DIGITS[0].len(),
            0x33 => self.part(3)?.copy_from_slice(&[value / 100, value / 10 % 10, value % 10]),
            0x55 => {
                let values = self.v;
                self.part(x + 1)?.copy_from_slice(&values[..=x]);
            }
            0x65 => {
                let mut values = self.v;
                values[..=x].copy_from_slice(self.part(x + 1)?);
                self.v = values;
            }
            _ => return Err(Trouble::Unknown(word)),
        }
        Ok(())
    }

    /// The memory from I on.
    fn part(&mut self, bytes: usize) -> Result<&mut [u8], Trouble> {
        self.memory.get_mut(self.i..self.i + bytes).ok_or(Trouble::OutsideMemory)
    }

    /// Fx0A does itself again until a key went down and came up.
    fn wait_for_key(&mut self, x: usize) {
        match self.waiting {
            Some(key) if self.keys >> key & 1 == 0 => {
                self.v[x] = key;
                self.waiting = None;
                return;
            }
            Some(_) => {}
            None if self.keys != 0 => self.waiting = Some(self.keys.trailing_zeros() as u8),
            None => {}
        }
        self.at -= 2;
    }

    pub fn is_waiting_for_key(&self) -> bool {
        matches!(self.instruction(), Ok(word) if word & 0xF0FF == 0xF00A)
    }
}
