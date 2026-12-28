# Notes on the card manager

Lists the saves on both memory cards, and copies and deletes them. Each copy and each delete has a question first, and the safe answer is the first row.

**Size.** 387 lines without tests. The release program is 609 KB, 77 memory card blocks.

**A fault it found.** The kit once copied only the first block of a larger save and said it had worked, because libogc2 counts the length in an open file down while it reads. The kit is repaired, and `flows/two_cards.py` compares all 8 blocks of a copy.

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
