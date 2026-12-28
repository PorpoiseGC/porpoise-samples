# Controller Tester

Shows every button, stick and trigger of four controllers at once, and remembers what already worked. When all 22 parts of a controller worked, its count turns green.

![The panel of one controller with some parts in green, and three empty ports](flows/approved/looks/some-work.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev controller-tester
```

## Controls

| | |
|---|---|
| Anything | lights up while you use it, and stays green |
| A | also shakes the controller |
| B and START together | begin again |

## How it works

**Four players are a loop.** `player(number)` has everything about one controller. When it is pulled out, its list is empty again.

```rust
let pad = player(number);
let seen = &mut self.seen[number - 1];
let starts_over = pad.held(B) && pad.held(START);
if !pad.connected() || starts_over {
    *seen = Seen::default();
    return;
}
```

**What worked is never forgotten.** `|=` means "or it was true before".

```rust
self.left |= stick.x < -NEARLY_ALL;
self.right |= stick.x > NEARLY_ALL;
```

**One white disc is every button.** The program draws it in different sizes and colours. There is no picture for each button.

```rust
draw(DISC.scale(width / DISC_SIZE).tint(colour), at + point(x, y));
```

**The order of drawing matters for speed.** All boxes come first, then all round things, then all words. The graphics chip then gets three large pieces and not dozens of small ones.

**It works without a controller.** Porpoise usually shows a message when the controller is pulled out. This program says that it takes care of that itself, because an empty port is nothing special here.

## How it is tested

Tests press a button on one controller and look at the others, pull one out, and go through all 22 parts. In Dolphin, `flows/three_players.py` uses three controllers at the same time.

## Try this

- Change `NEARLY_ALL` in `src/seen.rs`: how far must a stick go to count?
- Give a part that works a colour of your own: `WORKED` in `src/panel.rs`.
- Read the small numbers under a stick. They come straight from the controller, so they show a worn one.

## What is not checked

No real controller was tested yet, and no real rumble. A real trigger may not rest at exactly 0.
