# Elements

Everything that a screen made of tags can have, on four pages: buttons, values, layout and lists. It is a place to look around, and to copy from.

![A page named Buttons with five of them, one of them chosen and one gray](flows/approved/looks/buttons.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [its screens](views), [the scripts that play it](flows)

```bash
porpoise dev elements
```

## Controls

| | |
|---|---|
| L and R | turn the page |
| Stick or D-pad | go to another button |
| A | press it |

## How it works

**One file has all four pages.** [`views/elements.blade`](views/elements.blade) describes the screens, and the Rust file has only what happens. This is the page with values:

```blade
<toggle :value="MUSIC_ON" @change="log!('music')">Music</toggle>
<slider :value="&mut self.volume" min="0" max="10">Volume</slider>
<select :value="&mut self.level" :options="&LEVELS">Level</select>
```

`MUSIC_ON` is a `Saved` value, so the memory card remembers it. There is no other code for that.

**A tag of your own is a struct.** `Card` is the box with a title. What stands inside `<x-card>` comes where its view says `<slot />`.

```rust
impl Card {
    fn view(self, ui: &mut Ui, slot: impl FnOnce(&mut Ui)) {
        view_file!(ui, "card");
    }
}
```

```blade
<column class="p-4 bg-white/5 border border-white/20">
    <text class="pb-2 text-sky">{{ self.title }}</text>
    <slot />
</column>
```

**A view can keep a place free.** The four colored bars on the page Layout are not tags. The view has a `<space>` with a name, and `draw` asks where it is.

```rust
let place = element_rect("own drawing");
```

[Views](https://gamecube.guide/porpoise/docs/views/) has every tag and every class.

## How it is tested

Tests press the buttons and read the words on the screen. This program found four faults in Porpoise that no other test had: for example, A pressed the wrong button after a new row came in above it.

## Try this

- Change a class in `views/elements.blade` and save. The page changes while you look at it.
- Misspell a class, and read the message.
- Add a page: a name in `Page` and in `PAGES`, whose number becomes 5, and a `@case` in the view.

## What is not checked

It has not run on a real GameCube.
