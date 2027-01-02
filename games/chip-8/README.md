# CHIP-8

Runs programs for CHIP-8, a small imaginary computer from the 1970s. Two programs of our own are built in, and more can come from an SD card.

![A green screen with large dots: a paddle at the bottom and something that falls](flows/approved/looks/catch.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [its programs and the beep](assets), [the scripts that play it](flows)

```bash
porpoise dev chip-8
```

## Controls

| | |
|---|---|
| D-pad or stick | 2, 4, 6 and 8, which most programs steer with |
| A | 5, which often fires |
| B, X, Y, L, R | 0, 7, 9, 1, 3 |
| Z with A, B, X, Y, L, R | A to F |
| START | menu, with the speed |

## Add programs

Put files that end in `.ch8` on the SD card, in a folder `chip-8/chip8` beside the `.iso` or `.dol` file:

```text
chip-8.iso
chip-8/
└── chip8/
    └── my-program.ch8
```

If the program is already in a folder `chip-8`, put the folder `chip8` directly beside it.

The list then shows your programs in place of the ones in the disc image. The two built-in programs stay.

## How it works

**A whole computer in one file.** `chip.rs` has 4096 bytes of memory, sixteen numbers, sixteen keys and a screen of 64 by 32 dots. It knows nothing about the GameCube. An instruction is two bytes, and its first digit says what kind it is:

```rust
0x1 => self.at = nnn,
0x2 => return self.call(nnn),
0x3 => self.skip_if(self.v[x] == nn),
0x4 => self.skip_if(self.v[x] != nn),
```

**A row of the screen is one number.** It has 64 bits, one for each dot. So drawing is a shift, and finding out whether something was hit is a single step.

```rust
let dots = (*byte as u64) << (WIDTH - 8) >> x;
hit |= *row & dots != 0;
*row ^= dots;
```

**Dots go off slowly.** These programs move something by removing it and drawing it again, which flickers. Here a dot comes on at once and fades in a tenth of a second, as on an old TV.

```rust
if is_on { 255 } else { light.saturating_sub(FADE) }
```

**A broken program does no harm.** It stops with a message that names the instruction, and START leads back to the list.

## How it is tested

Every instruction has a test of its own. Another test feeds it random bytes, and nothing may break. A script plays both built-in programs in Dolphin, and then opens one that is broken and one that is too large.

## Try this

- Set `FADE` in `src/screen.rs` to 255, and see how it flickers.
- Change `DARK` and `BRIGHT` there.
- Write a program of your own in `make_programs.py`, and add it in `card.py`.

## What is not checked

Only our own programs were tried, and none by other people. CHIP-8 programs from different years disagree about a few instructions. This one follows the newer habit, so some old programs will go wrong.
