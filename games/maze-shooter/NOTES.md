# Maze Shooter

Walk through a cellar in first person, shoot slimes and bats, find the key, open the gate and get out. The fastest time is kept on the memory card. The level is `assets/cellar.txt`, one letter for each square.

**Size.** 619 lines of Rust without tests, 159 lines of tests. Release build 878 KB, 110 memory card blocks.

**Checked.** 15 tests. `flows/play.py` plays the whole cellar in Dolphin, from the title to the end, in about 140 seconds. The release build also starts and walks in Dolphin. Budget: 16 draws, 504 flat corners, 2 display lists with 58 KB, overdraw 1.48.

## Pleasant

- `self.at += stick().rotated(self.look) * WALK` is all it takes to walk where you look.
- `Grid::from_text`, `Grid::move_and_slide` and `MeshBuilder::face_with_image` did most of the work. `move_and_slide` was made for a screen seen from the side, and works just as well for a map seen from above.
- Standing pictures and models share fog and depth without a word about it.
- `see`, `hear` and `current_scene::<Play>()` make tests short. The flow played the whole game on the second try, because presses last a number of frames.
- `perf` showed at once that a search through the level ran in every picture.

## Awkward, with the line I wish for

In Porpoise since: `level.raycast(…)` for looks and shots, `push_c_stick`, `Vec2::dot`, `gc.see` and `gc.wait_scene` in flows, and a test that never ends is stopped after two minutes.

- **`move_and_slide` changes two things through `&mut`.** `level.walk(&mut self.at, self.step(), …)` does not compile when the step also reads `self.at`. Wish: `let (at, touch) = level.move_and_slide(at, step, half, SQUARE, solid)`.

## Good to know

- The camera sees nothing nearer than 0.5. With squares one wide, you would look through walls. Standing pictures are placed in steps of 1/64 (`crates/porpoise/engine/gfx.c:292`), so in a small world they should visibly jump. I read that in the code and did not try it. Squares are 4 wide here for both reasons.
- A picture on a wall cannot repeat, so each square has its own face.
- `vertices` in the budget does not count what is in a display list. The walls are invisible to it. `display_list_bytes` works as a budget, but no page says so.

## Not checked

A real console, a real controller, and how fast it runs there. Far walls have no smaller copies of their pictures, so they may flicker when you walk: I only looked at still pictures. Nobody has judged whether the game is too hard.
