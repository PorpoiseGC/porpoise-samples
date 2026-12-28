//! Reads the file with sounds of the first explorer. They are packed already, in the way that Porpoise does it too.
//!
//! "GCS1", how many tracks, how many sounds, 0. Then 48 bytes for each track. The first two sounds are music, with two tracks each: left and right.
use porpoise_build::{Packed, Sound};

const HEAD: usize = 16;
const TRACK_HEAD: usize = 48;
const RATE: u32 = 48_000;
const PACK: (usize, usize) = (14, 8); // samples, and the bytes they take

pub fn read(file: &[u8]) -> Vec<Sound> {
    assert_eq!(&file[..4], b"GCS1", "this is not a file with sounds");
    let tracks = number(file, 4) as usize;
    let stereo = [[0, 1], [2, 3]].map(|sides| sound(file, &sides));
    stereo.into_iter().chain((4..tracks).map(|track| sound(file, &[track]))).collect()
}

fn sound(file: &[u8], tracks: &[usize]) -> Sound {
    let head = HEAD + tracks[0] * TRACK_HEAD;
    let length = number(file, head + 4) as usize;
    let repeat_from = usize::try_from(number(file, head + 8)).ok();
    let tracks = tracks.iter().map(|track| read_track(file, HEAD + track * TRACK_HEAD, length)).collect();
    Sound { length, rate: RATE, repeat_from, tracks }
}

fn read_track(file: &[u8], head: usize, length: usize) -> Packed {
    let at = number(file, head) as usize;
    let short = |at: usize| i16::from_be_bytes([file[at], file[at + 1]]);
    Packed {
        bytes: file[at..at + length.div_ceil(PACK.0) * PACK.1].to_vec(),
        before: [0, 1].map(|i| short(head + 12 + i * 2)),
        guesses: std::array::from_fn(|i| short(head + 16 + i * 2)),
    }
}

fn number(file: &[u8], at: usize) -> i32 {
    i32::from_be_bytes(file[at..at + 4].try_into().expect("four bytes"))
}
