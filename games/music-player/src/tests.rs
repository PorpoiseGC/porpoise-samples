use super::*;
use crate::{
    folder::songs_and_folders,
    loudness::Loudness,
    player::minutes,
    wav::{Answer, HeadReader, Wav, both_sides},
};
use porpoise::testing::*;

const RATE: u32 = 8000;

fn piece(name: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = name.as_bytes().to_vec();
    bytes.extend((body.len() as u32).to_le_bytes());
    bytes.extend(body);
    if body.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

fn format(kind: u16, channels: u16, bits: u16) -> Vec<u8> {
    let step = channels * bits / 8;
    let mut body = Vec::new();
    body.extend(kind.to_le_bytes());
    body.extend(channels.to_le_bytes());
    body.extend(RATE.to_le_bytes());
    body.extend((RATE * step as u32).to_le_bytes());
    body.extend(step.to_le_bytes());
    body.extend(bits.to_le_bytes());
    piece("fmt ", &body)
}

fn file(pieces: &[Vec<u8>]) -> Vec<u8> {
    let mut body = b"WAVE".to_vec();
    pieces.iter().for_each(|piece| body.extend(piece));
    piece("RIFF", &body)
}

fn bytes_of(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|sample| sample.to_le_bytes()).collect()
}

/// A song of one channel.
fn song(samples: &[i16]) -> Vec<u8> {
    file(&[format(1, 1, 16), piece("data", &bytes_of(samples))])
}

/// Samples that say which place in the song they are.
fn counting(many: usize) -> Vec<i16> {
    (0..many).map(|i| (i % 30_000) as i16 + 1).collect()
}

/// What reached the sound chip, without the silence between songs.
fn heard() -> Vec<i16> {
    streamed().into_iter().filter(|sample| *sample != 0).collect()
}

/// How long a song with so many samples plays, and a little more.
fn updates_for(samples: usize) -> u32 {
    samples as u32 * 60 / RATE + 60
}

fn play_file(bytes: &[u8]) {
    with_file("song.wav", bytes);
    wait(10);
    press(Y);
    wait(10);
    press(A);
}

it!("finds the samples of a plain file", {
    let bytes = song(&[1, 2, 3]);
    expect(HeadReader::default().look(&bytes)).to_be(Answer::Found(Wav {
        rate: RATE,
        channels: 1,
        start: 44,
        bytes: 6,
    }));
});

it!("steps over a large piece before the samples, and reads on behind it", {
    let bytes = file(&[format(1, 2, 16), piece("LIST", &[7; 5001]), piece("data", &bytes_of(&[1, 2, 3, 4]))]);
    let mut head = HeadReader::default();
    expect(head.look(&bytes[..4096])).to_be(Answer::ReadOn);
    let at = head.at as usize;
    expect(&bytes[at..at + 4]).to_be(b"data".as_slice());
    let start = at as u32 + 8;
    expect(head.look(&bytes[at..])).to_be(Answer::Found(Wav { rate: RATE, channels: 2, start, bytes: 8 }));
});

it!("says what is wrong with other files", {
    let wrong = |bytes: &[u8]| match HeadReader::default().look(bytes) {
        Answer::Wrong(why) => why,
        other => panic!("{other:?}"),
    };
    expect(wrong(b"just words, and more words")).to_be("This is not a WAV file");
    expect(wrong(b"")).to_be("This is not a WAV file");
    expect(wrong(&file(&[format(1, 1, 8)]))).to_be("Only samples of 16 bits can be played");
    expect(wrong(&file(&[format(85, 1, 16)]))).to_be("The sound is packed. Only plain WAV files can be played");
    expect(wrong(&file(&[piece("data", &[0; 8])]))).to_be("The file does not say how fast it is");
    expect(wrong(&file(&[]))).to_be("The file ends too early");
    expect(wrong(&file(&[format(1, 0, 16)]))).to_be("The file is damaged");
});

it!("keeps left and right apart", {
    let bytes = bytes_of(&[100, 200, -300, -100, 32767, 32767]);
    let sides: Vec<_> = both_sides(&bytes, 2).collect();
    expect(sides).to_be(vec![[100, 200], [-300, -100], [32767, 32767]]);
    let sides: Vec<_> = both_sides(&bytes[..4], 1).collect();
    expect(sides).to_be(vec![[100, 100], [200, 200]]);
});

it!("measures how loud it is, at the right place", {
    let mut loudness = Loudness::default();
    loudness.start_at(2048);
    loudness.add(&[[0; 2]; 1024]);
    loudness.add(&[[16_384; 2]; 1024]);
    expect(loudness.before(2048, 0)).to_be(0.0);
    expect(loudness.before(3072, 0)).to_be_close_to(0.5);
    expect(loudness.before(3072, 1)).to_be(0.0);
    expect(loudness.before(3072, 9)).to_be(0.0); // before the first one that is known
    loudness.forget_before(3072, 0);
    expect(loudness.before(3072, 0)).to_be_close_to(0.5);
});

it!("lists folders first and leaves other files out", {
    let names = ["b.wav", "notes.txt", "Zoo/", "A.WAV", "apes/"].map(String::from).to_vec();
    expect(songs_and_folders(names)).to_be(vec!["apes/", "Zoo/", "A.WAV", "b.wav"]);
});

it!("writes minutes", {
    expect(minutes(187)).to_be("3:07");
});

it!("says that there is no card, and looks again", {
    start(Folder::default());
    wait(10);
    see("No SD card was found");
    with_file("song.wav", &song(&[1]));
    press(Y);
    wait(10);
    dont_see("No SD card");
    see("song.wav");
});

it!("goes into a folder and back to the same row", {
    start(Folder::default());
    with_file("a/one.wav", &song(&[1]));
    with_file("b/two.wav", &song(&[1]));
    press(Y);
    wait(10);
    press(DOWN);
    press(A);
    wait(10);
    see("SD card / b /");
    see("two.wav");
    press(B);
    press(A);
    wait(10);
    see("two.wav");
});

it!("sends every sample to the sound chip, in order", {
    let samples = counting(100_000); // more than one read
    start(Folder::default());
    play_file(&song(&samples));
    wait(updates_for(samples.len()));
    expect(heard() == samples).to_be(true);
    expect(scene_name()).to_be("Folder"); // it was the last song
});

it!("plays a file that is shorter than it says", {
    let samples = counting(60_000);
    let mut bytes = song(&samples);
    bytes.truncate(44 + 2 * 50_000);
    start(Folder::default());
    play_file(&bytes);
    wait(updates_for(50_000));
    expect(heard() == samples[..50_000]).to_be(true);
    expect(scene_name()).to_be("Folder");
});

it!("pauses, and goes on where it was", {
    let samples = counting(100_000);
    start(Folder::default());
    play_file(&song(&samples));
    wait(30);
    press(A);
    see("Paused");
    let before = heard().len();
    wait(60);
    expect(heard().len()).to_be(before);
    press(A);
    wait(updates_for(samples.len()));
    expect(heard() == samples).to_be(true);
});

it!("jumps ahead and back, and never past the ends", {
    let second_of_each: Vec<i16> = (0..30 * RATE).map(|i| (i / RATE) as i16 + 1).collect();
    start(Folder::default());
    play_file(&song(&second_of_each));
    wait(20);
    see("0:30");
    expect(*heard().last().unwrap()).to_be_less_than(5);
    press(RIGHT);
    wait(60);
    expect(*heard().last().unwrap()).to_be_greater_than(10);
    see("0:11");
    press(LEFT);
    press(LEFT);
    see("0:00");
    for _ in 0..4 {
        press(RIGHT);
    }
    wait(20);
    expect(scene_name()).to_be("Folder"); // past the end is the end
});

it!("goes to the next song by itself, and by a button", {
    start(Folder::default());
    for name in ["a.wav", "b.wav", "c.wav"] {
        with_file(name, &song(&counting(20_000)));
    }
    wait(10);
    press(Y);
    wait(10);
    press(A);
    see("Song 1 of 3");
    wait(updates_for(20_000));
    see("Song 2 of 3");
    press(R);
    see("Song 3 of 3");
    press(L);
    see("Song 2 of 3");
});

it!("tells why a song cannot be played, and can go on", {
    start(Folder::default());
    with_file("bad.wav", b"words");
    with_file("good.wav", &song(&counting(3000)));
    wait(10);
    press(Y);
    wait(10);
    press(A);
    wait(10);
    see("This is not a WAV file");
    press(R);
    wait(5);
    see("good");
    dont_see("not a WAV");
});

it!("says nothing wrong in the first picture of a folder", {
    start(Folder::default());
    with_file("a/one.wav", &song(&[1]));
    press(Y);
    wait(10);
    hold(A);
    wait(1);
    dont_see("There are no WAV files");
    see("Reading...");
});

it!("plays a song from a real SD card", in_dolphin, {
    start(Folder::default());
    wait(1);
    see("Hello");
    matches_screenshot("the songs on the card");

    caption("Down to the first song");
    for _ in 0..5 {
        press(DOWN);
    }
    caption("It plays");
    press(A);
    wait(30);
    expect(scene_name()).to_be("Player");
    see("Hello");
});
