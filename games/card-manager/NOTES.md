# Notes on the card manager

Lists the saves on both memory cards, and copies and deletes them. Each copy and each delete has a question first, and the safe answer is the first row.

**Size.** 387 lines without tests. The release program is 795 KB, 100 memory card blocks.

**A fault it found.** Porpoise once copied only the first block of a larger save and said it had worked, because libogc2 counts the length in an open file down while it reads. Porpoise is repaired, and `flows/two_cards.py` compares all 8 blocks of a copy.

**Pleasant.** `Pending` in a scene is easy. `menu.button_if` suits a copy that is not possible. `go` with a new list after the work makes "read again" one line.

**In Porpoise since.** The reason why a copy failed, menus that scroll, `fn resume(&mut self)`, pretend cards that change and can fail, `gc.see('Paper Kites')` in flows, and the docs say that not every scene must be in `scenes!`.

**Awkward.**

- `porpoise perf` fails when the flow is longer than the recording.

**Not checked.** Real cards, pulling a card out during the work, a full card in Dolphin, titles in Japanese (the letters are not in Porpoise's font), saves that forbid copying (Porpoise does not say so), and the sounds by ear.
