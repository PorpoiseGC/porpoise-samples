# Number puzzles

Numbers say how many squares in each line are filled. Find out which, and a picture appears. There are six puzzles, and every board is kept while you are away.

![A board of five by five squares with some of them filled in yellow, and numbers beside it](flows/approved/looks/some-squares.png)

**Source code:** [the game](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev number-puzzles
```

## Controls

| | |
|---|---|
| Stick or D-pad | move |
| A | fill a square; hold it to fill more |
| B | cross a square: nothing belongs here |
| START | menu |

## How it works

**A puzzle is a small drawing.** [`assets/puzzles.txt`](assets/puzzles.txt) has a name and a picture made of letters. The program counts the numbers from it, so they are never wrong.

```text
Heart
.#.#.
#####
#####
.###.
..#..
```

**It tells you early when something is wrong.** A line turns red as soon as it can no longer become right, and not only at the end. This function tries every place for the first piece, and then asks itself about the rest of the line:

```rust
for start in 0..=filled.len().saturating_sub(first) {
    let end = start + first;
    let fits_here = end <= filled.len() && filled.get(end) != Some(&true);
    if fits_here && can_still_fit(filled.get(end + 1..).unwrap_or(&[]), others) {
        return true;
    }
    if filled.get(start) == Some(&true) {
        return false;
    }
}
```

**A press has a brush.** The first square decides what the button does until you let go. On an empty square A fills, and on a filled one it empties. So holding A never undoes what it has just done.

```rust
let is_there = self.board.get(self.x, self.y) == mark;
self.brush = Some(if is_there { Mark::Empty } else { mark });
```

**It does not write to the memory card for every square.** The board is saved two seconds after the last change, when the menu opens, and when it is solved.

## How it is tested

One test solves every puzzle by logic alone, and so proves that none of them needs a guess. Others turn the console off in the middle of a puzzle, and play without a memory card. A script solves the heart in Dolphin.

## Try this

- Draw a puzzle of your own in `assets/puzzles.txt`. Then run the tests: they tell you whether it can be solved without guessing.
- Change the colour of a filled square in `src/play.rs`.

## What is not checked

It has not run on a real GameCube or written to a real memory card. In Dolphin only the first puzzle was played to its end.
