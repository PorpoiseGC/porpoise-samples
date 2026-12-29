# Coin Run (`platformer`)

One level, 120 squares wide and 15 high, drawn as text in `assets/level.txt`. Run, jump, take coins, keep away from spikes and pits, touch the gray flag to come back there, reach the golden flag. The best time stays on the memory card.

- **Size:** about 580 lines without tests, 227 lines of tests. Release: 872 KB, 110 memory card blocks. About 280 KB of that is sound.
- **Files:** `hero.rs` moves the hero and draws nothing, `level.rs` knows the letters, `play.rs` joins them, `screens.rs` has the other screens. `art.py` makes the pictures and sounds.
- **Costs:** at most 6 draws and 640 vertices, and 0.8 screens of overdraw, over 2700 pictures of the script.

## Pleasant

- `Grid::from_text`, `cells_on_screen` and `move_and_slide` are nearly the whole engine. `move_and_slide` returns what was touched, so standing on the ground was one line.
- All rules run on the Mac in under a second. A test with a simple robot found places in the level that could not be passed. The script in Dolphin found one more: a full jump over the last hill ended on spikes.
- `scroll` made far hills, the level and the words on top three short blocks.

## Awkward, with the line we wished for

In Porpoise since: `level.touching(…)`, and `hear_music(TUNE)` in tests.

- **A script cannot see the hero.** The game prints its place 30 times a second so that `flows/play.py` can jump in time. Wish: `gc.scene('hero.at.x')` in a flow. The script allows one press that comes too late.
- **`perf --flow` needs more pictures than the script takes.** With fewer, it waits until it times out, and then fails although the numbers are fine. Use `--frames 2700`.
- **One name, two things.** The letter `COIN` and the picture `COIN` want the same name, and `play` is a function of Porpoise while `play.rs` is a natural file name. The pictures here are called `COIN_DISC` and `FLAG_DOWN` for that reason.

## Good to know

`background` stays when the scene changes, while `text_color`, `font` and `scroll` start again.

## Not checked

- Never on a real console or a TV, and nobody listened to the sounds.
- How it feels in the hand. Speeds were chosen by numbers and by a robot, not by a player.
- On a TV with 50 pictures a second.
