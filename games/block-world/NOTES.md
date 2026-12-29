# Block World

A world of 96 × 32 × 96 blocks to walk through, dig in and build on. Hills and trees come from a number, so only that number and your changes are saved.

**Size.** 746 lines of Rust without tests, 189 lines of tests. Release build 701 KB, 88 memory card blocks.

**Checked.** 16 tests. `flows/play.py` makes a world, walks, digs, builds, jumps and pauses in Dolphin. The release build also starts and makes a world there. Budget: 34 display lists with 871 KB, overdraw 0.97.

## What the world takes

Measured in Dolphin with seed 3, in the development build, with `malloc_footprint` and `SYS_GetArena1Size` from the C library.

| | |
|---|---|
| Blocks, one byte each | 288 KB |
| 72 chunks with 19,209 faces, 84 bytes a face | about 1,576 KB |
| Everything the world added, with the spare room of the allocator | 2,172 KB |
| All memory asked for, with screens and the command buffer | 3,648 KB, and never more |
| Still free | 13,372 KB of 24 MB |

A face takes six corners of 14 bytes. With light it would be 17 bytes a corner. The free number is for the development build, which keeps memory of its own for tools, so a release build should have more. That was not measured.

The largest picture sent 871 KB of commands, which is about 62,000 corners. **Whether a console draws that 60 times a second is not known.** If not, bring `FOG` nearer in `src/play.rs` first.

## How the work is spread

Making a world takes one row of ground or trees, or one chunk, in each update: 264 updates in all. After digging, one chunk is made again, or up to four at a corner, one in each update. The order matters: after digging, the chunk next door comes first, so nobody ever sees through the world.

## Pleasant

- `MeshBuilder`, `Mesh` and `draw(&shape, at)` are the right size. A chunk is one `Option<Mesh>`, and dropping it is safe.
- What is not in the picture is left out by itself: up to 51 of the 72 chunks.
- The save was three lines, and the message for a missing card came for free.

## Awkward, with the line I wish for

This program asked for eight things that Porpoise has since: meshes that meet without gaps, `tint` on a mesh with a picture, `memory_left()`, `face_with_colors`, `floor` and `round`, saving maps with any key, `pull_triggers` in tests, and `WHITE` for pure white. The changes are still packed into numbers and the corners have no soft shadows, because it works as it is.

- **Every scene needs `Default`.** A world that takes 264 updates has no sensible default, so `Play` is both the loading screen and the game.

## Not checked

A real console, its speed, and how long one chunk takes there. I only looked at two worlds. A save with 1,500 changes, the most the game allows, was never written.
