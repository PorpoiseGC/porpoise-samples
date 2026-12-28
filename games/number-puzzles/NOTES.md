# Notes on Number Puzzles

Six puzzles of my own, from 5 x 5 to 10 x 10, in `assets/puzzles.txt`. A fills, B crosses, and holding a button marks more squares. Numbers go green when their line is right, and red when it cannot become right any more. Beside the board, words say what the row and the column of the cursor ask for. Before the first puzzle comes a page that explains the game: the first player did not understand it without one. Every board is kept: two seconds after the last change, when the menu opens, and when it is solved. A test proves that no puzzle needs a guess.

**Size.** 440 lines without tests. The release program is 547 KB, 69 memory card blocks.

**Pleasant.** `Grid::from_text`, `save` and `load` with a list of bytes, `menu_x` and `menu_y` that repeat while held, and everything on the screen in one draw.

**In Porpoise since.** `restart(Title::default)` makes the scene after the console went off, `menu.button_with`, `center_at!` and `grid.row(y)`.

**Awkward, with the line I wanted.**

- A button that opened a scene is still `held` in the new one. The A that opened a puzzle wiped its first square, until a test showed it.
- `save` writes to the card at the next chance, so each square would be a write. I count updates by hand. Wanted: `save_soon("Heart", marks)`.
- An enum cannot be saved. I turn it into bytes and back.
- `porpoise flow` cannot start a program twice with the same card. `check_restart.py` does it with the tools of Porpoise. Wanted: `gc.restart()`.

**Not checked.** A real console and card, puzzles 2 to 6 played to the end in Dolphin (tests show that each can be solved), and the sounds by ear.
