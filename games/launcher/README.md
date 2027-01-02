# Launcher

Lists the programs on a disc, starts one, and is there again when that one ends.

```bash
porpoise samples
```

This puts every program that has a `picture.png` on one disc, `games/launcher/out/samples.iso`, and plays it in Dolphin. Up and down choose, A starts. The disc from `porpoise release launcher` has only the launcher, with an empty list.

**Source code:** [the launcher](src), [its tests](src/tests.rs)

- **To come back** from any program: hold START and Z together for almost a second. The launcher asks for this with `start_program_with_back_buttons`, so no program needs code for it. A program that calls `porpoise::scene::quit()` also comes back here.
- **To add a program** to the disc: give it a `description` in `Cargo.toml` and a `picture.png`. Its title goes under `[package.metadata]`.
- **How it works:** `crates/porpoise/engine/loader` is a program of about 2 KB that stays at 0x80001900 while others come and go. It reads a DOL file from the disc and jumps to it, and Porpoise jumps to it again when a program ends. Meanwhile a block hops along sixteen tiles, one for each sixteenth that is read. The loader draws it straight into the TV picture. Homebrew usually has such a loader at 0x80001800, but Dolphin closes its window at a jump to there. `tool/samples.py` makes the disc.
- **Files:** What each program has in `card` or `card.py` lies on the disc too, so the music player finds its songs and CHIP-8 its programs. A file in the [program's own folder](https://gamecube.guide/porpoise/docs/files-and-network/#where-to-put-the-files) on the SD card comes first. For a program that the launcher started, this folder is at the root of the card, and not beside the disc image. Nothing can be written to a disc.

## Limits

- Programs on the disc are releases, so changing one while it runs does not work here. Use `porpoise dev NAME` for that.
- The songs and the CHIP-8 programs lie on the disc beside `programs`, so the music player shows that folder too.
- If Swiss was there first, a program goes back to this launcher and no longer to Swiss.
