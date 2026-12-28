# Music player (`music-player`)

Looks through the folders of an SD card and plays WAV files with 16 bits a sample. Pause, jump ten seconds, next and last song, a progress bar, and bars that show how loud it is. The next song starts by itself.

- **Size:** about 660 lines without tests, 263 lines of tests. Release: 661 KB, 83 memory card blocks.
- **Files:** `wav.rs` finds the samples in a file, `song.rs` reads ahead and fills the stream, `loudness.rs` measures, `folder.rs` and `player.rs` are the two screens. `make_card.py` makes an SD card image with our own songs, and `check_sound.py` proves the sound.
- **Costs:** at most 3 draws and 636 vertices in a picture, and 0.13 screens of overdraw.

Before `./kit.sh flow` or `perf`, run `python3 games/music-player/make_card.py` once.

## What is proven about the sound

`check_sound.py` lets Dolphin write its sound output to a file, and lays it over the samples of the songs.

- A short song came out from its first sample to its last.
- Of a file of 32 MB, more than the console's memory, six seconds came out without a missing, doubled or damaged piece of 5 ms or more. The same holds for a second after a pause, and four seconds after ten jumps.
- The pause lost 0.0 ms.
- The check itself was tested: 256 missing samples and a hole of 1024 samples were both found.

This is Dolphin's sound chip, not a real one, and its SD card answers at once. Nobody listened to it.

## Pleasant

- `read_part` with `Reading` made a player that never waits, in few lines. Dropping a `Reading` in the middle of a jump just works.
- Every folder is a scene on top of the last one, so going back to the same row cost nothing.
- Tests get every sample that went to the stream, so "all samples, in order" is one line.

## Awkward, with the line we wished for

- **The stream does not say what was heard.** The progress bar needs it. `song.rs` works it out from `room()` and numbers copied from `engine/stream.c`. Wish: `stream.heard()`
- **The end of a song is lost.** The stream only plays whole pieces of 1024 samples, so the last part stays inside for ever. We push silence behind it, and count silence to know when the song is over. Wish: `stream.finish()` and `stream.is_silent()`
- **One channel only.** Songs with two channels are mixed to one. Wish: `Stream::open_stereo(rate)`
- **A list longer than the screen** is not possible with `Menu`. Wish: `menu.list(&names, 10)`
- **Names that are too long.** Wish: `text_in!(82, y, 500, "{name}")`, which cuts off with dots.
- **A new scene is drawn once before `enter` runs.** The folder flashed "There are no WAV files here" for one picture. It now asks for the names when it is made.
- **`start` throws the SD card away**, so a test must first start, then add files, and then make the program look again. Wish: `with_file` before `start`.
- **A row with a picture and words costs two draws**, because they come from different textures. Drawing all pictures first and then all words went from 23 draws to 3. The docs could say it.
- **There is no tool that makes a card with folders and long names.** `make_card.py` writes FAT32 by itself. `chip-8` borrows it. Wish: `./kit.sh card music-player FOLDER`
- **Dolphin's sound dump has no switch.** `check_sound.py` changes the command that gcdev starts. Wish: a flow with `SOUND = True` and `gc.heard()`

## What the docs did not say

`read_part`, `read_folder`, `menu_y`, `Font::width` and `with_file` are not in "How do I…?", nor is the shape of the names: folders end in `/`, and the order is that of the card. A stream example is there, but not what `room` means, that only one may be open, or how late the sound is.

## Not checked

- A real card. Each `read_part` opens the file again and walks to its place, which may be slow far into a large file.
- Files above 2 GB. The engine keeps places in a signed 32 bit number, so they should fail.
- Names with letters outside ASCII. They are shown as `?`.
