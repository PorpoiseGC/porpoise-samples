# Storm Harbour

A pinball table with a lighthouse, where six ships want to come home. Each has a task for you. When all six are in, the storm comes with two more balls, and everything counts double.

![A pinball table with a harbour, a lighthouse and red flippers](flows/approved/looks/after-a-flip.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev pinball
```

## Controls

| | |
|---|---|
| L and R | flippers |
| A | hold it and let go: launch the ball |
| B, left and right on the D-pad | push the table, but gently |
| START | pause |

Roll into the harbour to call a ship. Words beside the table say what it needs, and the lamp points there.

## How it works

**The table is a text file.** [`assets/layout.txt`](assets/layout.txt) says where every wall, bumper and flipper is, in dots of the screen:

```text
bumper 262,142
bumper 356,142
bumper 309,200
harbour 218,244
```

You can also build a table of your own without building the program. Change a copy of this file, and put it on the SD card, in a folder `pinball` beside the `.iso` or `.dol` file:

```text
pinball.iso
pinball/
└── storm-harbour/
    └── layout.txt
```

If the program is already in a folder `pinball`, put the folder `storm-harbour` directly beside it. The title screen names a mistake in the table.

**A task is a sentence, what counts, and how often.** All six are in one list, and these are the first three:

```rust
Task { words: "Light the lamp: hit the bumpers", counts: |part| matches!(part, Part::Bumper(_)), times: 10 },
Task { words: "Mark the way: hit the buoys", counts: |part| matches!(part, Part::Buoy(_)), times: 3 },
Task { words: "Follow the current: turn the spinner", counts: |part| part == Part::Spinner, times: 12 },
```

**Three files that do not know each other.** `rules.rs` knows points and tasks, but not where anything is. `physics.rs` knows how balls move, but not what they are worth. `view.rs` draws. Each can be changed or tested alone.

**The physics come from crates.io.** It is [rapier2d](https://rapier.rs), a package that knows nothing about the GameCube. It works here without a change, and only `physics.rs` talks to it. It makes the program about 1.25 MB larger. For one ball a hundred lines of your own are enough; with three balls and flippers it earns its place.

## How it is tested

A bot plays the table for twenty minutes, which takes a few moments on a Mac. It must reach every part at least five times. No ball may leave the table, and none may lie still.

## Try this

- Move a bumper in `assets/layout.txt` and save.
- Make the table steeper: `PULL` in `src/physics.rs`.
- Write a task of your own in `src/rules.rs`.

## What is not checked

How hard the six tasks are for a person is not known.
