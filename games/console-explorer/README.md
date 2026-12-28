# Cubeaway

Turn a GameCube, open its lid, look through its case and take it apart, on a GameCube. Every part has a name, and words about what it does.

![A purple GameCube with an open lid and a disc inside](flows/approved/look_open/open.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [the scripts that play it](flows)

It needs the first [Cubeaway](https://github.com/PorpoiseGC/cubeaway) beside this repository, because the shapes of all parts, the music and the letters come from there:

```bash
git clone https://github.com/PorpoiseGC/cubeaway ../cubeaway
```

```bash
cd games/console-explorer
```

```bash
porpoise dev
```

## Controls

| | |
|---|---|
| C-stick | turn the console |
| Stick | closer and further away |
| R and L | pull it apart, and put it back together. Squeeze harder to go faster |
| A | use a part: the lid, the power, the disc |
| Y | take a part into your hand |
| X | see through the case |
| D-pad | the list of all parts |
| Z | hold it to point with the stick |
| B | let go |
| START | menu: colours, what is plugged in, settings |

## How it works

This is the largest sample, and on the screen it still has its first name, GameCube Explorer. The same console can also be explored [in your browser](https://gamecube.guide/explore/).

**Every part knows two places.** One is where it belongs, and the other is where it goes when the console is apart. `apart` runs from 0 to 1, and the part is somewhere between the two. A part can be fixed to another one, and then it moves with it.

```rust
let at = place_of(part.home).mix(place_of(part.apart), self.apart) + moved.shift;
let mut own = Matrix::from_quaternion(part.turn, at);
```

**R is not a switch.** The trigger counts with its square. A light touch moves the parts slowly, and a hard squeeze quickly.

```rust
let force = controls.right * controls.right - controls.left * controls.left;
let apart = (before + force * STEP * 0.75).clamp(0.0, 1.0);
```

**The nearest part is drawn first.** Then the chip can skip whatever lies behind it, before it works out the colours.

```rust
seen.sort_by(|a, b| a.distance.total_cmp(&b.distance));
```

**Far away, a part has a simpler shape.** Each comes in up to five versions. The program takes the simplest one whose mistakes are smaller than about half a dot on the screen. While the console is whole, it uses shapes that have only the outside.

**The controller on the table copies yours.** Plug one in from the menu, and its buttons, sticks and triggers move with your own.

**The lid has a spring.** It starts fast and gets slower, because grease holds it back. When you shut it, a hand pushes it down until the latch clicks.

## How it is tested

The first version of this program was written in C, and its pictures are the ones this version must match: 15 views and 4 screens. Tests go through every part, and check that the camera never ends up inside the console. Nine views have a limit for how much the chip may have to draw.

## Try this

- Change how far the lid opens: `LID_OPENS` in `src/machine.rs`.
- Make parts fly apart faster: `0.75` in `src/behaviour/step.rs`.
- Hold Z and point at something, then press Y.

## Licence

Unlike the other samples, this one is under the [GPL, version 2](https://github.com/PorpoiseGC/cubeaway/blob/main/LICENSE) only, because some of its shapes are.

## What is not checked

It has not run on a real GameCube, so its speed there is not known. The program is too large for a memory card and needs an SD card.
