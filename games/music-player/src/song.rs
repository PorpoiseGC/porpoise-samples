//! One song: reads it from the card bit by bit, and keeps the sound chip fed.
use crate::{
    loudness::Loudness,
    wav::{Answer, HeadReader, Wav, one_channel},
};
use kit::{files::read_part, prelude::*, stream::Stream};

pub const BARS: u32 = 48; // of loudness on the screen

const HEAD_BYTES: u32 = 4096; // enough for the start of nearly every file
const READ_BYTES: u32 = 16 * 1024; // at a time; turning 48 KB into samples took half of an update in Dolphin
/// What the stream can hold before it is heard. The kit does not say it, so this is from engine/stream.c.
const STREAM_HOLDS: u32 = 6 * 1024;
/// The sound chip has taken one or two pieces of 1024 that the stream does not count any more.
const IN_THE_CHIP: u32 = 1024 + 512;
/// This much silence after the last sample pushes all of the song out of the stream.
const SILENCE_AT_THE_END: u32 = 8 * 1024;

#[derive(Default)]
pub struct Song {
    path: String,
    head: HeadReader,
    wav: Option<Wav>,
    reading: Reading,
    /// Read from the card, and not yet in the stream.
    samples: VecDeque<i16>,
    /// How many bytes of the samples were asked for.
    asked: u32,
    stream: Option<Stream>,
    /// Places in the song: where playing began after the last jump, and how far the stream was filled.
    began: u32,
    sent: u32,
    silence: u32,
    pub loudness: Loudness,
    pub paused: bool,
    /// Why it cannot be played, in words for the screen.
    pub problem: Option<&'static str>,
}

impl Song {
    pub fn open(path: &str) -> Song {
        Song { path: path.to_owned(), reading: read_part(path, 0, HEAD_BYTES), ..Song::default() }
    }

    pub fn update(&mut self) {
        match self.reading.take() {
            Some(Ok(bytes)) => self.receive(&bytes),
            Some(Err(why)) => self.problem = Some(explain(why)),
            None => {}
        }
        self.read_ahead();
        if !self.paused {
            self.feed_stream();
        }
        self.loudness.forget_before(self.heard(), BARS);
    }

    fn receive(&mut self, bytes: &[u8]) {
        if let Some(wav) = &mut self.wav {
            self.samples.extend(one_channel(bytes, wav.channels));
            if bytes.is_empty() {
                wav.bytes = self.asked.min(wav.bytes); // the file is shorter than it says
                self.asked = wav.bytes;
            }
            return;
        }
        match self.head.look(bytes) {
            Answer::Found(wav) => {
                self.stream = Some(Stream::open(wav.rate));
                self.wav = Some(wav);
            }
            Answer::ReadOn => self.reading = read_part(&self.path, self.head.at, HEAD_BYTES),
            Answer::Wrong(why) => self.problem = Some(why),
        }
    }

    /// Keeps a second of sound ready, so that a slow card does no harm.
    fn read_ahead(&mut self) {
        let Some(wav) = self.wav else { return };
        let enough = self.samples.len() >= wav.rate as usize;
        if enough || self.reading.is_busy() || self.is_all_read() {
            return;
        }
        let whole_moments = READ_BYTES / wav.step() * wav.step();
        let bytes = whole_moments.min(wav.bytes - self.asked);
        self.reading = read_part(&self.path, wav.start + self.asked, bytes);
        self.asked += bytes;
    }

    fn is_all_read(&self) -> bool {
        self.wav.is_some_and(|wav| self.asked >= wav.bytes) && !self.reading.is_busy()
    }

    fn feed_stream(&mut self) {
        let is_last = self.is_all_read();
        let Some(stream) = &mut self.stream else { return };
        let many = stream.room().min(self.samples.len());
        let samples = &self.samples.make_contiguous()[..many];
        stream.push(samples);
        self.loudness.add(samples);
        self.sent += many as u32;
        self.samples.drain(..many);
        if is_last && self.samples.is_empty() {
            const QUIET: [i16; 1024] = [0; 1024];
            let room = stream.room().min(QUIET.len());
            self.silence += stream.push(&QUIET[..room]) as u32;
        }
    }

    pub fn is_over(&self) -> bool {
        self.silence >= SILENCE_AT_THE_END
    }

    /// Goes on or stops, and keeps its place.
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
        if let Some(stream) = &mut self.stream {
            stream.pause(paused);
        }
    }

    /// Jumps so many seconds on, or back.
    pub fn jump(&mut self, seconds: i32) {
        let (Some(wav), Some(stream)) = (self.wav, &mut self.stream) else { return };
        stream.clear();
        let place = self.heard() as i64 + seconds as i64 * wav.rate as i64;
        let place = place.clamp(0, wav.moments() as i64) as u32;
        self.reading = Reading::default(); // what is still on its way is from the old place
        self.samples.clear();
        self.asked = place * wav.step();
        self.began = place;
        self.sent = place;
        self.silence = 0;
        self.loudness.start_at(place);
    }

    /// Which moment of the song comes out of the TV now. It may be wrong by a thirtieth of a second.
    pub fn heard(&self) -> u32 {
        let Some(stream) = &self.stream else { return 0 };
        let waiting = STREAM_HOLDS.saturating_sub(stream.room() as u32) + IN_THE_CHIP;
        let end = self.wav.map_or(0, |wav| wav.moments());
        (self.sent + self.silence).saturating_sub(waiting).clamp(self.began, end.max(self.began))
    }

    pub fn seconds_heard(&self) -> u32 {
        self.wav.map_or(0, |wav| self.heard() / wav.rate)
    }

    pub fn seconds(&self) -> u32 {
        self.wav.map_or(0, |wav| wav.moments() / wav.rate)
    }

    /// How much of it was heard, from 0 to 1.
    pub fn share(&self) -> f32 {
        let all = self.wav.map_or(0, |wav| wav.moments());
        self.heard() as f32 / all.max(1) as f32
    }

    pub fn describe(&self) -> String {
        match self.wav {
            Some(wav) if wav.channels == 1 => format!("{} Hz, one channel", wav.rate),
            Some(wav) => format!("{} Hz, {} channels played as one", wav.rate, wav.channels),
            None => String::new(),
        }
    }
}

pub fn explain(why: NoFile) -> &'static str {
    match why {
        NoFile::NoCard => "No SD card was found",
        NoFile::Missing => "It is not on the card any more",
        NoFile::Failed => "The card could not be read",
    }
}
