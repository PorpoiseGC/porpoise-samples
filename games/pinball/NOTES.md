# Storm Harbour

A pinball table of our own, with a lighthouse. A ball in the harbour hole brings a ship, and each of the six ships has a task: bumpers, buoys, the spinner, the bridge, the letters S E A, and supplies. The lamp points at what the task wants. When all six are home, the storm brings two more balls and doubles everything. The first pinball here had only bumpers, kickers and targets.

- **`assets/layout.txt`** says where everything is. A file `storm-harbour/layout.txt` on the SD card is used instead, so a table can be changed without building anything. A mistake in it is named on the title screen.
- **`rules.rs`** knows points and tasks and nothing about places. **`physics.rs`** is the only file that knows rapier. **`bridge.rs`** moves a ball along the bridge without rapier, because a ball up there touches nothing.
- **A bot in the tests** plays 20 minutes. It must reach every part at least five times, no ball may leave the table, and none may lie still.

The numbers below are from the first, smaller table.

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

In Porpoise since: `center_at!`, `circle` and `polygon`, `pull_triggers` in tests, and `perf` shows readable names. The felt and the kickers are still painted by `art.py`.

- **Names meet.** `porpoise::prelude` has START, LEFT and RIGHT as buttons, and `assets!` makes BALL and TARGET. My table had the same names, and the compiler only says that they are ambiguous.

## Not checked

A real console and its speed. The feel of the flippers with real shoulder buttons: they lift at a third of the way. How hard the six tasks are for a person, and all sounds by ear.
