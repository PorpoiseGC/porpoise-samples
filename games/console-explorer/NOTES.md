# Console Explorer, on Porpoise

Turn a GameCube, open its lid, see through its case and take it apart. The first explorer was written in C and lives in `../console-explorer`, beside Porpoise's folder. This one reads the shapes, pictures, letters and sounds from there, so it only builds where that folder is.

## The same as the first one

- **Pictures.** The 15 views and the 4 screens of the first explorer are the approved pictures here. 15 of those 19 passed gcdev's comparison without a change. Four (`open`, `plugged`, `reveal`, `xray`) differed in 0.07 to 0.24 % of the dots, all at edges, and were approved again after a look side by side. The cause is rounding: Porpoise keeps places in other steps than the first explorer did.
- **Sound.** Porpoise's mixer gave the same 5.8 million samples as the first explorer's, one for one, with the music, all 28 effects and a change of volume. The fan was silent in that comparison, because it starts one block of sound later here.
- **Behaviour.** The tests in `src/tests.rs` ask for what the first explorer's tests asked for.
- **Cost.** `gcdev.toml` has the first explorer's own budgets for nine views, and all nine pass in Dolphin.

## Different

- An effect that begins while all voices are busy is left out. The first explorer cut off the oldest one.
- There is no message for a damaged model, because the model is part of the program.

## Not checked

- A real console: its speed, how it sounds, and how the controller feels. Dolphin's times say nothing about a console.
- A frame in the middle of a movement was never compared with the first explorer. Only the resting views were.
- The release is far too large for the 150 blocks of a memory card. It needs an SD card.
