# Star Catcher

Catch the stars, dodge the rocks. This is the smallest whole game here: a title, a game, an ending, sounds and a best score, in 116 lines.

![A blue ship among falling stars and rocks, with two stars caught and two lives left](flows/approved/looks/later.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev star-catcher
```

## Controls

| | |
|---|---|
| Stick | fly |
| A | start |

## How it works

**A scene is a struct.** Everything the game remembers is in one place, and there is nothing else to look for.

```rust
struct Play {
    ship: Vec2,
    stars: Vec<Vec2>,
    rocks: Vec<Vec2>,
    score: i32,
    lives: i32,
}
```

**Catching is one line.** `remove_if` takes out every star that is near the ship, and says how many that were.

```rust
let caught = self.stars.remove_if(|star| star.near(self.ship, 28));
if caught > 0 {
    self.score += caught;
    play(COIN);
}
```

Rocks do the same with a smaller distance, 24 and not 28. So the game is a little kind: a star counts when it nearly touches, and a rock has to come closer.

**The best score is two calls.** No file, no slot, no waiting. When there is no memory card, the player is told.

```rust
if self.score > load("best", 0) {
    save("best", self.score);
}
```

## How it is tested

A test puts a rock where the ship is and lets one update go by:

```rust
it!("takes a life for a rock", {
    a_game_with(|play| play.rocks = vec![play.ship]);

    wait(1);
    expect(current_scene::<Play>().lives).to_be(2);
    expect(count(HEART)).to_be(2);
    hear(CRASH);
});
```

It looks at the number of lives, and also counts the hearts on the screen.

## Try this

Start it, change `src/lib.rs`, and save while you play.

- Make rocks fall faster as the score grows: `rock.y += 4.0 + self.score as f32 * 0.1;`
- Draw another ship over `assets/ship.png`.
- Give a life back for every twenty stars.

To build this game yourself from an empty file, follow [your first game](https://gamecube.guide/porpoise/docs/first-game/).

## What is not checked

It has not run on a real GameCube.
