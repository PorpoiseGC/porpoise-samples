# Pinball

One table, two flippers on the shoulder buttons, three bumpers, two kickers, three targets and three balls. The ball moves with rapier2d 0.36.1. The best score is kept.

**Size.** 518 lines of Rust without tests, 158 lines of tests. Release build 2287 KB, 286 memory card blocks. That is too much for the common cards of 59 and 251 blocks, so it should start from an SD card.

**Checked.** 13 tests, one of them a minute of random play in which the ball must stay on the table. `flows/play.py` plays three balls in Dolphin until the game is over. The release build also starts there. Budget: 7 draws, 404 corners, overdraw 0.58.

## rapier2d on this console

It builds and links without any change, with `default-features = false, features = ["dim2", "f32", "alloc"]`. No 64 bit atomics and no 64 bit decimals got in the way.

To judge it, I wrote the little that one ball needs: a circle against bars with round ends, about 120 dense lines. I put it in the same game with the same tests, which it passes, and then took it out again.

| | rapier2d, 2 steps an update | own code, 4 steps an update |
|---|---|---|
| Release build of the whole game | 2287 KB | 1010 KB |
| Instructions for one update on the Mac, release | about 55,000 | about 4,800 |
| Instructions for one step on the Mac | about 28,000 | about 1,200 |
| Requests for memory in a picture, average and most | 12 and 108 | 0.3 and 1 |
| `update` as Dolphin counts it, development build | 0.299 | 0.036 |

The Mac numbers are `instructions retired` from `/usr/bin/time -l` over 20,000 updates, minus a run with one update. They are ARM instructions, so read them as a comparison. The last row is in milliseconds of Dolphin's own count, which knows nothing of slow memory. **It is not a time on a console.** It only says that rapier does about eight times as much here.

**What I think.** rapier is affordable, and I kept it. It costs 1.25 MB, and it would pay for itself with several balls, joints or things that tumble. For one ball, those 120 lines are the better choice.

## Pleasant

- A package with about 35 others under it worked at the first try. `PhysicsWorld` makes it friendly.
- Only `src/physics.rs` knows about rapier, so swapping it was one file.
- The tests with real physics on the Mac found a launch that was too weak, before I ever saw the table.
- Sparks, `rumble` and `play_with` with a pitch made it feel alive in three lines.

## Awkward, with the line I wish for

- **Words in the middle of something else than the screen.** The table is not in the middle. `center!` only knows 320. Wish: `center_at!(305, 256, "Ball lost")`.
- **No round or filled shapes.** The kit has rectangles and lines. The felt and the kickers are painted by `art.py`, which reads the numbers from `src/table.rs` so that both fit. Wish: `circle(at, 20, RED)` and `polygon(&corners, PURPLE)`.
- **No word for the shoulder buttons in tests**, as in Block World.
- **Names meet.** `kit::prelude` has START, LEFT and RIGHT as buttons, and `assets!` makes BALL and TARGET. My table had the same names, and the compiler only says that they are ambiguous.
- **`perf` names are hard to read.** Rust names come out as `_RNvMNtNtNtCs61CpI9syP0H_8rapier2d…`.

## What the docs did not say

I looked into `kit/src` for: `play_with` and that it is not in the prelude, `Sparks`, and `Font::width`. In `how-do-i.md`, the part about packages could say that a large one costs more than a megabyte, and how to see that.

## Not checked

A real console and its speed. The feel of the flippers with real shoulder buttons: they lift at a third of the way. Whether the points and the slope of the table make a good game over more than a few minutes. The jackpot for all three targets has a test, but I never saw it in a picture.
