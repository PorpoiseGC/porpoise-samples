# Notes on the controller tester

Shows every button, stick and trigger of four controllers at once, and remembers what already worked. When all 22 parts of a controller worked, its count turns green and a sound plays. A shakes the controller. B and START together begin again. It works without any controller.

**Size.** 234 lines without tests. The release program is 556 KB, 70 memory card blocks.

**Pleasant.** `player(number)` gives everything about one controller. Tinting one white disc makes every button. Three passes (boxes, round things, words) cost only three draws.

**In Porpoise since.** `controller(2).hold(A)` in tests, `gc.player(2)` in flows, `center_at!`, a third size of letters, and `connected()` says no until a controller has answered. Small letters under each stick show the raw numbers, to find a worn one.

**Not checked.** Real controllers, real rumble, and the sounds by ear. A real trigger may not rest at 0, and Porpoise has no dead zone for triggers; that is a guess from the code. The flow uses three controllers and leaves port 4 empty.
