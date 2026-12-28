# Block World

Walk through a world of blocks, dig and build. There are 294,912 places for blocks, and your changes are saved.

![A world of blocks with grass, sand and trees](flows/approved/looks/in-the-world.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
./kit.sh play block-world
```

## Controls

| | |
|---|---|
| Stick | walk |
| C-stick | look around |
| A | jump |
| R | dig |
| L | put a block |
| D-pad left and right | choose a block |
| START | save and pause |

## How it works

**The world comes from one number.** The same number always gives the same hills. So a save has only that number and what you changed.

```rust
let hills = at(28.0, seed) * 0.7 + at(11.0, seed ^ 1) * 0.22 + at(5.0, seed ^ 2) * 0.08;
```

This adds large hills, smaller ones on top of them, and small bumps on top of those.

**Only what can be seen is drawn.** A side of a block is left out when another block is in front of it. The world has 72 pieces of 16 × 16 × 16 blocks, and each becomes one shape for the graphics chip.

```rust
for side in &SIDES {
    if world.is_solid(at.beside(side.towards)) {
        continue;
    }
```

**A little work in each update.** Making a world takes 264 small steps, so the bar on the screen moves while it waits. When you dig, only the pieces that show that block are made again, one in each update.

**The order hides the seams.** When you dig at the edge of a piece, the piece next door is made first. Otherwise you would see through the world for a moment.

```rust
if was_dug {
    self.wait_for(own);
}
for side in &SIDES {
    let next = number_of(at.beside(side.towards));
    if next != own {
        self.wait_for(next);
    }
}
if !was_dug {
    self.wait_for(own);
}
```

The last one that is named here is made first.

## How it is tested

Tests make a world, count its faces, dig, build and jump. One checks that a changed block has only its own piece made again. A script does the same in Dolphin.

## Try this

- Make the hills higher: `HILLS` in `src/terrain.rs`. Then make a new world.
- Jump like on the moon: `FALL` in `src/walker.rs`.
- Plant more trees: a smaller number for `TREE_EVERY`.

## What is not checked

It has not run on a real GameCube. A picture can have about 62,000 corners, and whether the console draws that 60 times a second is not known. It leaves 13 MB of its 24 MB of memory free, measured in Dolphin.
