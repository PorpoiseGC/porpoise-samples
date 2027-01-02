# CHIP-8 (`chip-8`)

Runs programs for CHIP-8, a small imaginary computer from the 1970s. Two programs of our own are built in, and others come from the folder `chip-8/chip8` beside the program on the SD card, in files that end in `.ch8`.

- **Size:** about 610 lines without tests, 377 lines of tests. Release: 680 KB, 85 memory card blocks.
- **Files:** `chip.rs` is the computer and knows nothing about the console. `keys.rs`, `screen.rs` and `runner.rs` join it to the controller, the TV and the sound. `picker.rs` is the list of programs. `make_programs.py` is a very small assembler with our own programs in it. `card.py` says what is in the disc image, and on the SD card of the scripts.
- **Costs:** 3 draws and 228 vertices in a picture, and 1.2 screens of overdraw.

Every instruction has a test. Old and new CHIP-8 programs disagree about a few of them. This one follows the newer habit: shifts work on Vx alone, storing and loading leave I alone, and pictures are cut off at the edges. A program that needs the old way will go wrong. We did not make a switch, because we have no such program of our own.

A dot that goes off fades in a tenth of a second. CHIP-8 programs move things by taking them away and drawing them again, and without this they flicker.

## The beep

`Stream` is always some pieces of 1024 samples behind, so a beep would start about a tenth of a second late. So the beep is a short sound that goes round, started with `play_music` and stopped with `stop_music`. In Dolphin's sound dump, a beep of 4 updates (67 ms) was 64 ms long and had 500.4 Hz.

## Pleasant

- `Canvas` with `sharp` and `set` is just right for this. 2048 dots, looked at 60 times a second, take 0.2 ms in Dolphin.
- Unknown files in `assets` become bytes, so the built-in programs were free.
- `Menu` with `select`, `text` and rows that come and go made two screens in few lines.

## Awkward, with the line we wished for

In Porpoise since: menus that scroll, a choice that stays near its place when rows go away, and `hear_music(BEEP)`. A sound that can be stopped exists too: `LoopingSound::start(BEEP, 1.0)` plays until it is dropped. This program still uses `play_music`.

- **Every changed `Canvas` waits for the graphics chip** before it is drawn, also when the chip has not used it in this picture. It did not matter here.
- **Our `START` hid the button `START`** in the tests. The prelude has many short names in capitals.

## Not checked

- Programs by other people. None were downloaded, so we only know that our own three work.
- How the beep sounds to a person.
- The keys C, D, E and F in a real program. The tests only try A with Z.
