# Music player (`music-player`)

Looks through the folders of an SD card and plays WAV files with 16 bits a sample. Pause, jump ten seconds, next and last song, a progress bar, and bars that show how loud it is. The next song starts by itself.

- **Size:** about 660 lines without tests, 263 lines of tests. Release: 677 KB, 85 memory card blocks.
- **Files:** `wav.rs` finds the samples in a file, `song.rs` reads ahead and fills the stream, `loudness.rs` measures, `folder.rs` and `player.rs` are the two screens. `card.py` says which songs are on the SD card, and `check_sound.py` proves the sound.
- **Costs:** at most 3 draws and 636 vertices in a picture, and 0.13 screens of overdraw.

## What is proven about the sound

`check_sound.py` lets Dolphin write its sound output to a file, and lays it over the samples of the songs.

- A short song came out from its first sample to its last.
- Of a file of 32 MB, more than the console's memory, six seconds came out without a missing, doubled or damaged piece of 5 ms or more. The same holds for a second after a pause, and four seconds after ten jumps.
- The pause lost 0.0 ms.
- The check itself was tested: 256 missing samples and a hole of 1024 samples were both found.

This is Dolphin's sound chip, not a real one, and its SD card answers at once. Nobody listened to it.

## Pleasant

- `read_part` with `Pending` made a player that never waits, in few lines. Dropping a `Pending` in the middle of a jump just works.
- Every folder is a scene on top of the last one, so going back to the same row cost nothing.
- Tests get every sample that went to the stream, so "all samples, in order" is one line.

## Awkward, with the line we wished for

In Porpoise since: `stream.samples_played()`, `stream.finish()` and `stream.is_finished()`, left and right apart with `push_stereo`, menus that scroll (this list keeps its own, for its little pictures), `truncate` for long names, and files before `start` in tests.

- **A new scene is drawn once before `enter` runs.** The folder flashed "There are no WAV files here" for one picture. It now asks for the names when it is made.
- **A row with a picture and words costs two draws**, because they come from different textures. Drawing all pictures first and then all words went from 23 draws to 3. The docs could say it.
- **Dolphin's sound dump has no switch.** `check_sound.py` changes the command that gcdev starts. Wish: a flow with `SOUND = True` and `gc.heard()`

## Not checked

- A real card. Each `read_part` opens the file again and walks to its place, which may be slow far into a large file.
- Files above 2 GB. The engine keeps places in a signed 32 bit number, so they should fail.
- Names with letters that are not in the font. Those of western Europe are; others show as `?`.
