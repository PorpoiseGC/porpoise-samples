# Maze Shooter

Find the key in a dark cellar full of slimes and bats, open the gate and get out. Your fastest time stays on the memory card.

![A stone corridor in first person, with a wand in the hand and a small map in the corner](flows/approved/looks/start.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
./kit.sh play maze-shooter
```

## Controls

| | |
|---|---|
| Stick | walk |
| C-stick | look around |
| D-pad left and right | turn a quarter |
| A | shoot |
| START | pause |

## How it works

**The cellar is a text file.** In [`assets/cellar.txt`](assets/cellar.txt), `#` and `%` are walls, `s` is a slime, `b` a bat, `k` the key and `G` the gate. These are four of its rows, with you at the `@`:

```text
%.#..#.#..#.#..#..#b.#
%.#.b..#.c#.#.s...#..#
%.####.#.##.#..#..##.#
%@...#..s......#c.#k.#
```

**Walls are made once.** The program goes through the text and builds one shape with all walls, floors and ceilings. It leaves out what nobody can see.

**You walk where you look.** The stick is turned by the direction of your eyes, and `walk` stops at walls and slides along them.

```rust
level.walk(&mut self.at, stick().turned(self.look) * WALK, SHOULDERS);
```

**Creatures are flat pictures.** A slime has two pictures and always faces you. `standing` puts such a picture into the world, where fog and walls hide it like everything else.

```rust
draw(picture.tint(colour).standing(2.0), self.foot());
```

**Aiming is a little generous.** Something far away is harder to hit, so a shot gets wider with each step. A wall in front still stops it, because `nearest` starts at the wall.

```rust
if ahead > 0.0 && ahead < nearest && aside < WIDE + ahead * AIM_HELP {
    nearest = ahead;
    found = Some(number);
}
```

**Fog is a part of the camera.** `fog(6.0, 44.0, DARK)` says where things begin to fade, where they are gone, and in which colour.

## How it is tested

A test finds the way to the key and from there to the gate, so a change to the map cannot lock anybody in. A script plays the whole cellar in Dolphin, from the title to the fresh air.

## Try this

- Draw a room of your own in `assets/cellar.txt`.
- Set `AIM_HELP` in `src/creature.rs` to `0.0`, and see how hard it gets.
- Change the numbers behind `fog` in `src/play.rs`.

## What is not checked

It has not run on a real GameCube, so its speed there is not known. Nobody has judged whether it is too hard.
