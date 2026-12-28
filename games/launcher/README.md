# Launcher

Lists the programs on a disc, starts one, and is there again when that one ends.

```bash
porpoise samples
```

This puts every program that has a `picture.png` on one disc, and plays it in Dolphin. Up and down choose, A starts.

**Source code:** [the launcher](src), [its tests](src/tests.rs)

- **To come back** from any program: hold START and Z together for almost a second. Porpoise does this in each program, so no program needs code for it. A program that calls `porpoise::scene::quit()` also comes back here.
- **To add a program** to the disc: give it a `description` in `Cargo.toml` and a `picture.png`. A title that is not just the name in capitals goes under `[package.metadata]`.
- **How it works:** `crates/porpoise/engine/loader` is a program of about 2 KB that stays at 0x80001900 while others come and go. It reads a DOL file from the disc and jumps to it, and Porpoise jumps to it again when a program ends. Meanwhile a block hops along sixteen tiles, one for each sixteenth that is read. The loader draws it straight into the TV picture. Homebrew usually has such a loader at 0x80001800, but Dolphin closes its window at a jump to there. `tool/samples.py` makes the disc.
- **Files:** Porpoise looks on the SD card first and then on the disc, so the songs of the music player and the programs of CHIP-8 are on the disc too. Nothing can be written to a disc.

## Limits

- Programs on the disc are releases, so changing one while it runs does not work here. Use `porpoise dev NAME` for that.
- The songs and programs for the SD card lie on the disc beside `programs`, so the music player shows that folder too.
- Never tried on a real console. The disc image should start from Swiss, which can also serve it from an SD card, but that is *unverified*. If Swiss was there first, a program goes back to this launcher and no longer to Swiss.
