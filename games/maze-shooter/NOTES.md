# Maze Shooter

Walk through a cellar in first person, shoot slimes and bats, find the key, open the gate and get out. The fastest time is kept on the memory card. The level is `assets/cellar.txt`, one letter for each square.

**Size.** 619 lines of Rust without tests, 159 lines of tests. Release build 1002 KB, 126 memory card blocks.

**Checked.** 15 tests. `flows/play.py` plays the whole cellar in Dolphin, from the title to the end, in about 140 seconds. The release build also starts and walks in Dolphin. Budget: 16 draws, 504 flat corners, 2 display lists with 58 KB, overdraw 1.48.

## Pleasant

- `self.at += stick().turned(self.look) * WALK` is all it takes to walk where you look.
- `Grid::from_text`, `Grid::slide` and `Mesh::face_with` did most of the work. `slide` was made for a screen seen from the side, and works just as well for a map seen from above.
- Standing pictures and models share fog and depth without a word about it.
- `see`, `hear` and `the::<Play>()` make tests short. The flow played the whole game on the second try, because presses last a number of frames.
- `perf` showed at once that a search through the level ran in every picture.

## Awkward, with the line I wish for

- **A look through the map.** Shots and creatures both need it, and Block World wrote it again in three dimensions. Wish: `level.first_hit(from, direction, |square| is_wall(*square))`.
- **Pushing the C-stick in a test.** There is only `push_stick`. Turning with the C-stick has no test here. Wish: `push_c_stick(1, 0)`.
- **`slide` changes two things through `&mut`.** `level.walk(&mut self.at, self.step(), …)` does not compile when the step also reads `self.at`. Wish: `let (at, touch) = level.slide(at, step, half, SQUARE, solid)`.
- **`Point` has no `dot`**, although `Place` has. Every game with a look or a kick needs it.
- **A flow cannot ask what is on the screen.** My first flow passed although the player had died halfway. I print a line with `log!` and wait for it. Wish: `gc.see('FRESH AIR!')` or `gc.scene('Won')`.
- **A test that never ends says nothing.** I had an endless loop, and `kit test` waited for ever without the name of the test.

## What the docs did not say

I looked into `kit/src` for: `Mesh::with`, `face`, `face_with` and `unlit` (the recipe only shows `block`), `Grid::slide`, `Sparks`, `Camera::angle` and `Camera::range`, how large a world should be, and that LEFT, RIGHT, UP, DOWN and START in the prelude are buttons.

- The camera sees nothing nearer than 0.5. With squares one wide, you would look through walls. Standing pictures are placed in steps of 1/64 (`engine/gfx.c:292`), so in a small world they should visibly jump. I read that in the code and did not try it. Squares are 4 wide here for both reasons.
- A picture on a wall cannot repeat, so each square has its own face.
- The flow words for the C-stick and the triggers, `gc.stick(x, y, 'C')` and `gc.trigger('L', 1)`, are only in gcdev.
- `vertices` in the budget does not count what is in a display list. The walls are invisible to it. `display_list_bytes` works as a budget, but no page says so.

## Not checked

A real console, a real controller, and how fast it runs there. Far walls have no smaller copies of their pictures, so they may flicker when you walk: I only looked at still pictures. Nobody has judged whether the game is too hard.
