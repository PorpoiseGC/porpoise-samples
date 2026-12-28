# Notes on Picross

Six puzzles of my own, from 5 x 5 to 10 x 10, in `assets/puzzles.txt`. A fills, B crosses, and holding a button marks more squares. Numbers go dark when their line is right. Every board is kept: two seconds after the last change, when the menu opens, and when it is solved. A test proves that no puzzle needs a guess.

**Size.** 440 lines without tests. The release program is 596 KB, 75 memory card blocks.

**Pleasant.** `Grid::from_text`, `save` and `load` with a list of bytes, `menu_x` and `menu_y` that repeat while held, and everything on the screen in one draw.

**Awkward, with the line I wanted.**

- `restart(Title::default())` makes the title before the console goes off. A scene that loads in `Default` then finds what was only in memory, so a test for saving can pass when nothing was saved. My tests go through an empty scene. Wanted: `restart::<Title>()`.
- A button that opened a scene is still `held` in the new one. The A that opened a puzzle wiped its first square, until a test showed it.
- A row of a menu cannot have a value at the right without being a setting. Wanted: `menu.button_with("1.  5 x 5", "started")`.
- Centring a number over a column takes two lines each time. Wanted: `center_at!(x, y, "{number}")`.
- `save` writes to the card at the next chance, so each square would be a write. I count updates by hand. Wanted: `save_soon("Heart", marks)`.
- An enum cannot be saved. I turn it into bytes and back.
- `Grid` cannot give a whole row or column. Wanted: `grid.row(y)` and `grid.column(x)`.
- `kit flow` cannot start a program twice with the same card. `check_restart.py` does it with the tools of the kit. Wanted: `gc.restart()`.

**What the docs did not say.** `assets/icon.png` is the picture of the save, `menu.start_at`, `menu_x` and `menu_y`, and what a flow can do (`press`, `frames_`, `wait_log`), which is only in gcdev's docs and tool/game_session.py.

**Not checked.** A real console and card, puzzles 2 to 6 played to the end in Dolphin (tests show that each can be solved), and the sounds by ear.
