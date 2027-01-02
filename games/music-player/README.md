# Music Player

Plays WAV files from the folders of an SD card. The songs can be larger than the memory of the console.

![A list of folders and songs on an SD card](picture.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [its pictures](assets), [the scripts that play it](flows)

```bash
porpoise dev music-player
```

## Controls

| | |
|---|---|
| Up and down | choose |
| A | open, or pause and go on |
| Left and right | jump ten seconds |
| L and R | the last and the next song |
| B | back to the folder |

## Play your own songs

Put them on the SD card, in a folder `music-player` beside the `.iso` or `.dol` file. Folders in it are fine:

```text
music-player.iso
music-player/
├── One song.wav
└── More songs/
    └── Another.wav
```

If the program is already in a folder `music-player`, put the songs directly beside it.

Plain WAV files with 16 bits can be played, and no MP3. Without this folder, the disc image plays songs of our own, which `card.py` makes.

## How it works

**It reads a little ahead.** The console has 24 MB of memory, and one of the test songs is 32 MB. So the program keeps about a second of sound ready, and asks for 16 KB at a time.

```rust
let enough = self.samples.len() >= wav.rate as usize;
if enough || self.reading.is_busy() || self.is_all_read() {
    return;
}
```

The game goes on while the card is read. Nothing ever waits.

**The samples can be anywhere in the file.** A WAV file is a row of pieces, and a large picture may come before the sound. The reader goes from one piece to the next until it finds the one with the name `data`.

**The bars are not early.** A sample is measured when it goes to the sound chip, but it is heard a moment later. So each value keeps its place in the song, and the picture asks for what is heard now.

```rust
let loud = self.song.loudness.before(self.song.heard(), BARS - bar);
```

**Every folder is a scene.** An opened folder lies on top of the last one, so B goes back to the same row.

```rust
if is_folder(name) {
    open(Folder::at(format!("{}{name}", self.path)));
    return;
}
```

## How it is tested

`check_sound.py` lets Dolphin write down what comes out of its sound chip, and compares that with the song. No piece of 5 milliseconds or longer was missing, doubled or damaged, also after ten jumps, and a pause lost nothing. Other tests open files that are too short, packed, or not songs at all.

## Try this

- Change the colors of the bars: `BLUE.mix(PINK, …)` in `src/player.rs`.
- Jump further: `JUMP` in the same file.

## What is not checked

The sound was compared by a program, and not judged by a person.
