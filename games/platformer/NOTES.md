# Coin Run (`platformer`)

One level, 120 squares wide and 15 high, drawn as text in `assets/level.txt`. Run, jump, take coins, keep away from spikes and pits, touch the grey flag to come back there, reach the golden flag. The best time stays on the memory card.

- **Size:** about 580 lines without tests, 227 lines of tests. Release: 1067 KB, 134 memory card blocks. About 280 KB of that is sound.
- **Files:** `hero.rs` moves the hero and draws nothing, `level.rs` knows the letters, `play.rs` joins them, `screens.rs` has the other screens. `art.py` makes the pictures and sounds.
- **Costs:** at most 6 draws and 640 vertices, and 0.8 screens of overdraw, over 2700 pictures of the script.

## Pleasant

- `Grid::from_text`, `on_screen` and `slide` are nearly the whole engine. `slide` returns what was touched, so standing on the ground was one line.
- All rules run on the Mac in under a second. A test with a simple robot found places in the level that could not be passed. The script in Dolphin found one more: a full jump over the last hill ended on spikes.
- `scroll` made far hills, the level and the words on top three short blocks.

## Awkward, with the line we wished for

- **Which squares does the hero touch?** `slide` only stops at walls. Coins, spikes and flags needed our own loop over squares, with the rounding that `slide` has inside. Wish: `for (x, y, square) in level.touching(self.at, HALF, SIDE) { … }`
- **A script cannot see the hero.** The game prints its place 30 times a second so that `flows/play.py` can jump in time. Wish: `gc.scene('hero.at.x')` in a flow. The script allows one press that comes too late.
- **`perf --flow` needs more pictures than the script takes.** With fewer, it waits until it times out, and then fails although the numbers are fine. Use `--frames 2700`.
- **One name, two things.** The letter `COIN` and the picture `COIN` want the same name, and `play` is a kit function while `play.rs` is a natural file name. The pictures here are called `COIN_DISC` and `FLAG_DOWN` for that reason.
- **The music goes round, and the test cannot hear it.** `hear(TUNE)` fails, because only `play` is written down in tests. Wish: `hear_music(TUNE)`

## What the docs did not say

These were found in `kit/src`: `Grid::slide` and `Touch`, `mirror`, `corner` and `size` of a picture, `towards`, `scroll`, `fade_to`, and for tests `push_stick`, `hold`, `release`, `count` and `restart`. That `background` stays when the scene changes, while `ink` and `scroll` start again, is also only in the code.

## Not checked

- Never on a real console or a TV, and nobody listened to the sounds.
- How it feels in the hand. Speeds were chosen by numbers and by a robot, not by a player.
- On a TV with 50 pictures a second.
