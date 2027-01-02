<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/porpoise-dark.svg">
  <img src="docs/porpoise-light.svg" height="72" alt="Porpoise">
</picture>

# Games and tools to play, read and change

These GameCube programs are made with [Porpoise](https://github.com/PorpoiseGC/framework), in Rust. Take one apart, or change it while it runs. Each has its own page, with the controls, how it works, and things to try.

New here? Read [Star Catcher](games/star-catcher) first. It is a whole game in about 120 lines.

## Games

<table>
<tr>
<td width="33%" valign="top"><a href="games/star-catcher"><img src="games/star-catcher/picture.png" width="100%" alt="Star Catcher"></a><br><b><a href="games/star-catcher">Star Catcher</a></b><br>The first game from the guide. Catch stars, avoid rocks.</td>
<td width="33%" valign="top"><a href="games/platformer"><img src="games/platformer/picture.png" width="100%" alt="Coin Run"></a><br><b><a href="games/platformer">Coin Run</a></b><br>Run, jump, take coins and reach the golden flag.</td>
<td width="33%" valign="top"><a href="games/pinball"><img src="games/pinball/picture.png" width="100%" alt="Storm Harbour"></a><br><b><a href="games/pinball">Storm Harbour</a></b><br>A pinball table where six ships want to come home.</td>
</tr>
<tr>
<td width="33%" valign="top"><a href="games/block-world"><img src="games/block-world/picture.png" width="100%" alt="Block World"></a><br><b><a href="games/block-world">Block World</a></b><br>Walk through a world of blocks, dig and build. Your changes are saved.</td>
<td width="33%" valign="top"><a href="games/maze-shooter"><img src="games/maze-shooter/picture.png" width="100%" alt="Maze Shooter"></a><br><b><a href="games/maze-shooter">Maze Shooter</a></b><br>Find the key in a dark cellar full of slimes, and get out.</td>
<td width="33%" valign="top"><a href="games/comet-courier"><img src="games/comet-courier/picture.png" width="100%" alt="Comet Courier"></a><br><b><a href="games/comet-courier">Comet Courier</a></b><br>Collect ten crystals in time, and mind the rocks.</td>
</tr>
<tr>
<td width="33%" valign="top"><a href="games/number-puzzles"><img src="games/number-puzzles/picture.png" width="100%" alt="Number Puzzles"></a><br><b><a href="games/number-puzzles">Number Puzzles</a></b><br>Six pictures to find with numbers. Every board is kept while you are away.</td>
<td width="33%" valign="top"><a href="games/spinning-cube"><img src="games/spinning-cube/picture.png" width="100%" alt="Spinning Cube"></a><br><b><a href="games/spinning-cube">Spinning Cube</a></b><br>The smallest 3D program. Turn the cube with the stick.</td>
<td width="33%" valign="top"><a href="games/chip-8"><img src="games/chip-8/picture.png" width="100%" alt="CHIP-8"></a><br><b><a href="games/chip-8">CHIP-8</a></b><br>Runs programs for a small imaginary computer from the 1970s.</td>
</tr>
</table>

## Tools

<table>
<tr>
<td width="33%" valign="top"><a href="https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust"><img src="https://raw.githubusercontent.com/PorpoiseGC/cubeaway/main/console-rust/picture.png" width="100%" alt="Cubeaway"></a><br><b><a href="https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust">Cubeaway</a></b><br>Turn a GameCube, open its lid, see through it and take it apart. It lives in its own repo.</td>
<td width="33%" valign="top"><a href="games/music-player"><img src="games/music-player/picture.png" width="100%" alt="Music Player"></a><br><b><a href="games/music-player">Music Player</a></b><br>Plays WAV files from the folders of an SD card.</td>
<td width="33%" valign="top"><a href="games/card-manager"><img src="games/card-manager/picture.png" width="100%" alt="Card Manager"></a><br><b><a href="games/card-manager">Card Manager</a></b><br>Look at both memory cards, and copy or delete saves. It asks first.</td>
</tr>
<tr>
<td width="33%" valign="top"><a href="games/controller-tester"><img src="games/controller-tester/picture.png" width="100%" alt="Controller Tester"></a><br><b><a href="games/controller-tester">Controller Tester</a></b><br>Shows every button, stick and trigger of four controllers.</td>
<td width="33%" valign="top"><a href="games/elements"><img src="games/elements/picture.png" width="100%" alt="Elements"></a><br><b><a href="games/elements">Elements</a></b><br>Every element that a view can have, on four pages.</td>
<td width="33%" valign="top"><a href="games/web-panel"><img src="games/web-panel/picture.png" width="100%" alt="Web Panel"></a><br><b><a href="games/web-panel">Web Panel</a></b><br>A web page on the console. Open it on your phone or Mac.</td>
</tr>
</table>

There are [films of them all, with sound](https://gamecube.guide/porpoise/docs/samples/) on gamecube.guide.

**An early preview.** If something goes wrong in one of them, please [tell us](https://github.com/PorpoiseGC/porpoise-samples/issues).

## Play them

1. [Get Porpoise](https://github.com/PorpoiseGC/framework#start), with what it needs.
2. Get the samples:

   ```bash
   git clone https://github.com/PorpoiseGC/porpoise-samples
   ```
   ```bash
   cd porpoise-samples
   ```
3. Play one. Then change something in its `src/lib.rs`, save, and watch:

   ```bash
   porpoise dev star-catcher
   ```

| Command | What it does |
|---|---|
| `porpoise samples` | puts them all on one disc, with [a launcher](games/launcher) |
| `porpoise test` | runs all their tests on the Mac |
| `porpoise flow star-catcher` | plays it from a script in Dolphin, and compares the pictures |
| `porpoise release star-catcher` | makes `games/star-catcher/out/star-catcher.iso`, one file with everything for [Swiss](https://gamecube.guide/porpoise/docs/console/) or Dolphin |

To play a disc image in your own Dolphin, open Config > Audio and choose an LLE engine. With the default one, the samples are silent and Music Player does not play.

`Cargo.toml` names the version of Porpoise that they are built with. [Cubeaway](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust) is not in these lists, because its code is in the Cubeaway repo: its page there says how to play it.

## Where the art comes from

We made every picture, model, song and sound ourselves, mostly with a script that is beside it: `art.py`, `card.py` or `make_programs.py`. Nothing comes from another game. [The whole list](https://github.com/PorpoiseGC/framework/blob/main/docs/art.md) is with Porpoise.

Claude, an AI model, wrote most of the code and the art scripts. Luke Towers directed the work and played the results. The `NOTES.md` of a sample says what was hard, and what nobody has checked.

## Help, and the licence

Fix something, make a level, or add a sample of your own. [CONTRIBUTING.md](https://github.com/PorpoiseGC/.github/blob/main/CONTRIBUTING.md) says how.

The samples are under the [MIT licence](LICENSE), so you may use their code and art in your own game. Cubeaway, in its own repo, is under the GPL, version 2 only. A finished program also contains work by others, and Porpoise's [notices](https://github.com/PorpoiseGC/framework/blob/main/NOTICES.md) say what to put beside it.

Not connected with Nintendo.
