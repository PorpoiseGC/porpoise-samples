# Notes on the card manager

Lists the saves on both memory cards, and copies and deletes them. Each copy and each delete has a question first, and the safe answer is the first row.

**It only copies saves of 1 block for now.** The kit loses the rest of a larger save and says that the copy worked. See below. `MOST_BLOCKS_TO_COPY` in `src/rules.rs` can go when that is repaired.

**Size.** 387 lines without tests. The release program is 609 KB, 77 memory card blocks.

**The fault.** `copy_data` in engine/cards.c, line 92, loops while `at < from->len`. But libogc2 uses `len` in an open file as a counter for the current read (`__card_seek` and `__read_callback` in its card.c), so it is 0 after the first block. A copied save of 8 blocks had 1 good block and 7 of 0xFF. The player would then delete the original. In a private copy of the workspace I kept the length in a variable before the loop, `for (s32 at = 0, all = from->len; at < all && …`, and the same save was copied whole. Without that change the same script failed again.

**Pleasant.** `Reading` in a scene is easy. `menu.button_if` suits a copy that is not possible. `go` with a new list after the work makes "read again" one line.

**Awkward, with the line I wanted.**

- A copy that fails only says `Failed`. Wanted: `Err(NoCopy::Full)`, `Err(NoCopy::ThereAlready)`. The program works both out before.
- The kit's menu does not scroll, so the list is written by hand. Wanted: `menu.rows(8)`.
- A scene is not told that the one above it closed. Wanted: `fn back(&mut self)`.
- `scenes!` wants `Default` for each scene, but a question about nothing makes no sense, and `CardFile` has no `Default`. I name only the list in `scenes!`, which works. The docs should say that it may be done.
- In tests a copy or a delete never fails, and the pretend cards do not change. Wanted: `with_card_trouble(Slot::B, NoFile::Failed)`.
- `start` makes a new pretend console, so `with_card_files` has to come after it. I found that out by reading.
- A flow cannot read the words on the screen. My first flow deleted another save than I thought, because a card does not keep files in the order of their names. Now the program logs each question. Wanted: `gc.see('Paper Kites')`.
- `kit perf` ignores the settings in a flow, and fails when the flow is longer than the recording.

**What the docs did not say.** `kit::cards` is not in how-do-i.md at all, and neither are `menu.sounds`, `menu.top`, `button_if` and `with_card_files`.

**Not checked.** Real cards, pulling a card out during the work, a full card in Dolphin, titles in Japanese (the letters are not in the kit's font), saves that forbid copying (the kit does not say so), and the sounds by ear.
