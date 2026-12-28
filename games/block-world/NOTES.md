# Block World

A world of 96 × 32 × 96 blocks to walk through, dig in and build on. Hills and trees come from a number, so only that number and your changes are saved.

**Size.** 746 lines of Rust without tests, 189 lines of tests. Release build 717 KB, 90 memory card blocks.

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

- `Mesh`, `Solid` and `draw(&shape, at)` are the right size. A chunk is one `Option<Solid>`, and dropping it is safe.
- What is not in the picture is left out by itself: up to 51 of the 72 chunks.
- The save was three lines, and the message for a missing card came for free.

## Awkward, with the line I wish for

- **Chunks do not quite meet.** `Mesh::build` fits its number steps to the furthest corner of each mesh, and cuts instead of rounding (`kit/src/graphics/mesh.rs:106` and `:129`). The same corner then lands in two places, and single dots shine through at the borders. I saw two such dots in one picture, on a tree trunk. They went away with an invisible face at 15.9992, which forces steps of exactly 1/2048. Wish: the kit rounds the scale up to a power of two, and nobody has to know.
- **Tint and fade do nothing on a mesh with a picture.** `draw(shape.model().tint(RED), at)` looks the same as without. The chip takes the colour from the corners there, and `engine/gfx.c:269` puts the tint in the register that is used when there are none.
- **No word for memory.** Wish: `log!("{} KB left", memory_left() / 1024)`. I had to call C from `src/memory.rs`.
- **One colour for a whole face.** Soft shadows in corners need four. Wish: `mesh.face_shaded(corners, [a, b, c, d])`.
- **`floor` is missing.** `x.floor()` works in tests on the Mac and does not compile for the console. Wish: `floor` and `round` on kit numbers.
- **Every scene needs `Default`.** A world that takes 264 updates has no sensible default, so `Play` is both the loading screen and the game.
- **`save` takes a map only when its keys are words.** `BTreeMap<u32, u8>` is refused, so changes are packed into numbers.
- **No word for the shoulder buttons in tests.** I reach into `kit::sys::console`. Wish: `pull(L, 1.0)`.
- **White is not white.** `WHITE` is (242, 244, 255), so a face with it is a little darker than its picture. The real one, `PLAIN`, is private.

## What the docs did not say

I looked into `kit/src` for: faces with pictures, `unlit`, that `reach` is measured from a mesh's own middle (so build around it), that corners go counter-clockwise from the bottom left, and what `save` accepts. `face_with` takes a picture from any sheet but always draws with the mesh's own sheet. With more art than fits on one, faces would show the wrong picture without a word.

## Not checked

A real console, its speed, and how long one chunk takes there. I only looked at two worlds. A save with 1,500 changes, the most the game allows, was never written.
