//! The start of a WAV file: how fast the samples go, and where they are.
//!
//! A WAV file is a row of pieces. Each has a name of four letters and a size. The samples are in the piece `data`, and other pieces, even large pictures, can come before it. So the reader may need to look in more than one place.
const PIECE_HEAD: usize = 8; // a name and a size
const FILE_HEAD: usize = 12; // RIFF, a size, WAVE
const FORMAT_BYTES: usize = 16;
const PLAIN: u16 = 1; // samples as they are
const EXTENDED: u16 = 0xFFFE; // also plain samples, from newer programs

/// What the file holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wav {
    /// Moments a second.
    pub rate: u32,
    pub channels: u32,
    /// Where the samples start in the file, and how many bytes they take.
    pub start: u32,
    pub bytes: u32,
}

impl Wav {
    /// The bytes of one moment: 16 bits for each channel.
    pub fn step(&self) -> u32 {
        self.channels * 2
    }

    pub fn moments(&self) -> u32 {
        self.bytes / self.step()
    }
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    Found(Wav),
    /// Read on from `HeadReader::at`.
    ReadOn,
    Wrong(&'static str),
}

/// Goes from piece to piece until it finds the samples.
#[derive(Default)]
pub struct HeadReader {
    /// Which byte of the file to read from.
    pub at: u32,
    format: Option<(u32, u32)>, // the rate and the channels
}

impl HeadReader {
    /// `bytes` is what the file holds from `at` on.
    pub fn look(&mut self, bytes: &[u8]) -> Answer {
        let mut here = 0;
        if self.at == 0 {
            if bytes.len() < FILE_HEAD || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
                return Answer::Wrong("This is not a WAV file");
            }
            here = FILE_HEAD;
        }
        let first = here;
        while let Some(head) = bytes.get(here..here + PIECE_HEAD) {
            let size = number(&head[4..]);
            let body = here + PIECE_HEAD;
            match &head[..4] {
                b"data" => return self.found(self.at + body as u32, size),
                b"fmt " => match bytes.get(body..body + FORMAT_BYTES).map(read_format) {
                    Some(Ok(format)) => self.format = Some(format),
                    Some(Err(why)) => return Answer::Wrong(why),
                    None => break,
                },
                _ => {}
            }
            let next = body as u64 + size as u64 + size as u64 % 2; // pieces start at even places
            if next > bytes.len() as u64 {
                return self.read_on(self.at as u64 + next);
            }
            here = next as usize;
        }
        if here == first {
            return Answer::Wrong("The file ends too early");
        }
        self.read_on(self.at as u64 + here as u64)
    }

    fn read_on(&mut self, at: u64) -> Answer {
        match u32::try_from(at) {
            Ok(at) => {
                self.at = at;
                Answer::ReadOn
            }
            Err(_) => Answer::Wrong("The file is damaged"),
        }
    }

    fn found(&self, start: u32, bytes: u32) -> Answer {
        match self.format {
            Some((rate, channels)) => Answer::Found(Wav { rate, channels, start, bytes }),
            None => Answer::Wrong("The file does not say how fast it is"),
        }
    }
}

/// The rate and the channels, if this program can play them.
fn read_format(bytes: &[u8]) -> Result<(u32, u32), &'static str> {
    let (kind, channels, bits) = (short(&bytes[0..]), short(&bytes[2..]), short(&bytes[14..]));
    let rate = number(&bytes[4..]);
    if kind != PLAIN && kind != EXTENDED {
        return Err("The sound is packed. Only plain WAV files can be played");
    }
    if bits != 16 {
        return Err("Only samples of 16 bits can be played");
    }
    if !(1..=8).contains(&channels) || !(4_000..=96_000).contains(&rate) {
        return Err("The file is damaged");
    }
    Ok((rate, channels as u32))
}

/// Numbers in a WAV file start with their smallest byte.
fn number(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn short(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// What is heard on the left and on the right in each moment. One channel goes to both sides, and of more than two the first two are played. Bytes that are left over are dropped.
pub fn both_sides(bytes: &[u8], channels: u32) -> impl Iterator<Item = [i16; 2]> {
    let right = if channels > 1 { 2 } else { 0 };
    bytes.chunks_exact(channels as usize * 2).map(move |moment| [short(moment) as i16, short(&moment[right..]) as i16])
}
