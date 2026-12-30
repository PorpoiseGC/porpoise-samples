# Coin Run

Run, jump, take coins, keep away from spikes, and reach the golden flag. One level, 120 squares long. Your best time stays on the memory card.

![A small figure walks through green hills, below a row of coins](flows/approved/looks/walked.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev platformer
```

## Controls

| | |
|---|---|
| Stick or D-pad | run |
| A | jump; hold it to jump higher |
| START | pause |

## How it works

**The level is a text file.** [`assets/level.txt`](assets/level.txt) has one letter for each square: `#` is earth, `=` is brick, `o` a coin, `^` a spike and `F` a flag. You see the level while you write it. [Levels](https://gamecube.guide/porpoise/docs/tile-maps/) explains how that works.

**A jump forgives you.** People press a little too late, when the hero has already left the ledge, or a little too early, before the ground. A strict game ignores both, and feels unfair. This one remembers each for six updates, a tenth of a second:

```rust
fn jump(&mut self, wish: Wish) -> bool {
    self.coyote = if self.on_ground { COYOTE_TIME } else { self.coyote.saturating_sub(1) };
    self.early = if wish.jump_now { EARLY_PRESS } else { self.early.saturating_sub(1) };
    if self.coyote == 0 || self.early == 0 {
        return false;
    }
    self.coyote = 0;
    self.early = 0;
    self.speed.y = JUMP;
    true
}
```

**A short press is a small jump.** When A is let go on the way up, most of the speed is taken away.

```rust
if !jump_held {
    self.speed.y = self.speed.y.max(CUT_JUMP);
}
```

**Hills that are far away move slowly.** That is all it takes to give a flat picture depth: clouds move a fifth as fast as the level, and hills two fifths.

```rust
scroll(view * 0.2);
for at in CLOUDS {
    draw(CLOUD, at);
}
scroll(view * 0.4);
```

**The hero draws nothing.** `hero.rs` only moves. It gets a wish, such as "run right and jump", and does not know about buttons. So a test can play it, and so could a computer player.

## How it is tested

A small robot in the tests runs through the level and jumps where it must. It found places that nobody could pass, before anybody had played it. A second one in `flows/play.py` plays the finished program in Dolphin. It found one more: a full jump over the last hill ended on spikes.

## Try this

Change these while you play, and feel the difference at once.

- `COYOTE_TIME` and `EARLY_PRESS` in `src/hero.rs`: set both to 1, and see how unfair it feels.
- `GRAVITY` and `JUMP`: make a moon of it.
- Add a row of `o` to `assets/level.txt`.

## What is not checked

It has not run on a real GameCube. The speeds were chosen by numbers and by the robot, more than by playing.
