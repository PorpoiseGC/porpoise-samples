# Comet Courier

Fly a small ship over a blue grid and collect ten crystals in a minute. Rocks drift through the field, and each hit costs one of three lives.

![A small orange ship between gray rocks, above a blue grid](flows/approved/looks/play.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev comet-courier
```

## Controls

| | |
|---|---|
| Stick | fly |
| START | pause |

## The sky is a file

`card.py` makes the picture of the stars, `backdrop.bin`, and `porpoise release` puts it into the disc image. The `.dol` file alone plays without it. To use another picture, put a `backdrop.bin` on the SD card, in a folder `comet-courier` beside the `.iso` or `.dol` file. It has 512 × 512 pixels in RGB565 with the high byte first, in blocks of 4 × 4. If the program is already in a folder `comet-courier`, put the file directly beside it.

## How it works

**The rules know nothing about pictures.** `rules.rs` moves the ship and the rocks, and then says what happened. `play.rs` turns that into a sound, sparks and a shake.

```rust
pub enum Event {
    Collected(Vec3),
    Hit,
    Won,
    Lost,
}
```

So the rules can be tested without a screen, and the game can look different without touching them.

**The camera is a little late.** In each update it goes 8 % of the way to the ship. That is one line, and the flight feels much softer.

```rust
self.eye = self.eye.lerp(self.game.ship, 0.08);
```

**Sparks from the world to the screen.** The crystal is in the world, and the sparks are flat pictures. `world_to_screen` says where on the TV a place is, if it can be seen.

```rust
if let Some(at) = world_to_screen(at) {
    self.sparks.burst(24, at, SKY);
}
```

**The options save themselves.** `Saved` is a value with a name on the memory card. A row in the menu can change it directly.

```rust
if menu.toggle("Rumble", RUMBLE_ON) {
    log!("COMET option rumble {}", RUMBLE_ON.load() as i32);
}
```

**A crowd to measure with.** "Stress" on the title draws 100 models and 200 pictures, and A and X add more.

## How it is tested

Tests play by the rules alone: points, lives, the time, and that no rock starts near the ship. A script plays the finished program in Dolphin, from the title to a saved best score. With L held, Y and Z cause a hit and take a crystal, so that the script does not need luck.

## Try this

- Change `0.08` in `src/play.rs` to `0.02`, and then to `1.0`.
- Make the ship faster: `TOP_SPEED` in `src/rules.rs`.
- Set the difficulty to Hard in the options.
