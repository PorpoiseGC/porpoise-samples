# Notes on the controller tester

Shows every button, stick and trigger of four controllers at once, and remembers what already worked. When all 22 parts of a controller worked, its count turns green and a sound plays. A shakes the controller. B and START together begin again. It works without any controller.

**Size.** 234 lines without tests. The release program is 583 KB, 73 memory card blocks.

**Pleasant.** `player(number)` gives everything about one controller. Tinting one white disc makes every button. Three passes (boxes, round things, words) cost only three draws.

**Awkward, with the line I wanted.**

- Tests only know controller 1. I wrote into `kit::sys::console`. Wanted: `player(2).hold(A)`, `player(2).push_stick(1, 0)`, `pull_trigger(1.0)`, `push_c_stick(0, 1)` and `with_controllers(4)`.
- A flow only drives controller 1. The flow here adds more controllers to Dolphin's settings from inside, with a class of 30 lines. Wanted: `PADS = 4` and `gc.player(2).press('A')`.
- `kit perf --flow` ignores `DOLPHIN = {…}` in the flow, without a word. The settings had to go in `gcdev.toml`.
- Words can be centred on the screen but not on a button. Wanted: `text!(at, "A").centred()`, or `center_at!(x, y, "A")`.
- There are only two sizes of letters, 24 and 56. A panel for each of four players needs about 16.
- The kit gives sticks after its dead zone and scaling. A tester should also show the raw numbers, to find a worn stick. Wanted: `pad.raw_stick`.
- `connected()` is true for every port in the first half second (`MISSING` in kit/src/input.rs), so empty ports would flash up. I wait 30 updates.

**What the docs did not say.** `controller_trouble_is_mine`, `rumble_player`, the fields of `Port` (`stick`, `c_stick`, `left`, `right`), and `SMALL.width(…)`. I read kit/src for each.

**Not checked.** Real controllers, real rumble, and the sounds by ear. A real trigger may not rest at 0, and the kit has no dead zone for triggers; that is a guess from the code. The flow uses three controllers and leaves port 4 empty.
