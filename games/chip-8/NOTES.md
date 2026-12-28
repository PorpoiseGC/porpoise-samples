# CHIP-8 (`chip-8`)

Runs programs for CHIP-8, a small imaginary computer from the 1970s. Two programs of our own are built in, and others come from the folder `chip8` of an SD card, in files that end in `.ch8`.

- **Size:** about 610 lines without tests, 377 lines of tests. Release: 666 KB, 84 memory card blocks.
- **Files:** `chip.rs` is the computer and knows nothing about the console. `keys.rs`, `screen.rs` and `runner.rs` join it to the controller, the TV and the sound. `picker.rs` is the list of programs. `make_programs.py` is a very small assembler with our own programs in it. `make_card.py` makes an SD card image, and borrows the FAT32 writer of `music-player`.
- **Costs:** 3 draws and 228 vertices in a picture, and 1.2 screens of overdraw.

Every instruction has a test. Old and new CHIP-8 programs disagree about a few of them. This one follows the newer habit: shifts work on Vx alone, storing and loading leave I alone, and pictures are cut off at the edges. A program that needs the old way will go wrong. We did not make a switch, because we have no such program of our own.

A dot that goes off fades in a tenth of a second. CHIP-8 programs move things by taking them away and drawing them again, and without this they flicker.

## The beep

`Stream` is always some pieces of 1024 samples behind, so a beep would start about a tenth of a second late. So the beep is a short sound that goes round, started with `music` and stopped with `stop_music`. In Dolphin's sound dump, a beep of 4 updates (67 ms) was 64 ms long and had 500.4 Hz.

## Pleasant

- `Picture` with `sharp` and `set` is just right for this. 2048 dots, looked at 60 times a second, take 0.2 ms in Dolphin.
- Unknown files in `assets` become bytes, so the built-in programs were free.
- `Menu` with `pick`, `note` and rows that come and go made two screens in few lines.

## Awkward, with the line we wished for

- **A sound that can be stopped.** `play` cannot be stopped, and `music` is one for the whole game, so an emulator with a beep could not also have music. Wish: `let beep = hold_sound(BEEP); beep.stop();`
- **Tests cannot hear `music`.** The tests look at the timer of the chip instead. Wish: `hear_music(BEEP)`
- **Long lists.** `Menu` has no scrolling, so there are pages. When a page has fewer rows, the choice goes back to the first row, and `start_at` only works when the menu opens. Wish: `menu.list(&files, 8)` and `menu.choose(3)`
- **Every changed `Picture` waits for the graphics chip** before it is drawn, also when the chip has not used it in this picture. It did not matter here.
- **Our `START` hid the button `START`** in the tests. The prelude has many short names in capitals.

## What the docs did not say

`Picture` is not in "How do I…?" at all. Nor are `menu.note`, `menu.top`, that rows may change while the menu is open, and that other files in `assets` become bytes.

## Not checked

- Programs by other people. None were downloaded, so we only know that our own three work.
- A real console, a real SD card, and how the beep sounds to a person.
- The keys C, D, E and F in a real program. The tests only try A with Z.
