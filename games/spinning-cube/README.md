# Spinning Cube

A cube that you turn with the stick. This is the smallest 3D program here: 40 lines, with its test.

![A cube in the middle of the screen, seen from a corner](flows/approved/looks/turned.png)

**Source code:** [all of it, with its test](src/lib.rs), [the scripts that play it](flows)

```bash
porpoise dev spinning-cube
```

## Controls

| | |
|---|---|
| Stick | turn and tilt the cube |

## How it works

**The scene remembers two numbers.** They say how far the cube is turned, and how far it is tilted.

```rust
fn update(&mut self) {
    self.turn += 1.0 + stick().x * 4.0;
    self.tilt += stick().y * 4.0;
}
```

It turns by one degree in each update, so it moves by itself. The stick adds up to four more.

**A camera is all that depth needs.** It gets a place to look from, and a place to look at. After that line, `draw` puts things into the world and no longer onto the flat screen.

```rust
fn draw(&self) {
    camera(Camera::new(place(0, 2, 6), place(0, 0, 0)));
    draw(CUBE.turn(self.turn).tilt(self.tilt), place(0, 0, 0));
    center!(430, "Turn the cube with the stick");
}
```

`CUBE` comes with Porpoise. A model of your own is a file in the folder `assets`: `boulder.obj` becomes `BOULDER`. [Worlds with depth](https://gamecube.guide/porpoise/docs/worlds/) goes on from here.

## How it is tested

One test lets a second pass and asks how far the cube has turned. Then it pushes the stick and expects more. It stands at the end of the same file.

## Try this

- Move the camera: change `place(0, 2, 6)` and save while it runs.
- Draw a second cube beside the first one.
- Put an `.obj` file into a folder `assets`, and draw that.

## What is not checked

It has not run on a real GameCube.
