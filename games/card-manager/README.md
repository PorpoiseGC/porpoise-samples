# Card Manager

Shows what is on both memory cards, and copies or deletes saves. It always asks first, and the safe answer is always the first one.

![A list of saves on the card in slot A, with details of the chosen one below](flows/approved/looks/slot-a.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [its screens](views), [sounds](assets), [the scripts that play it](flows)

```bash
porpoise dev card-manager
```

## Controls

| | |
|---|---|
| Stick or D-pad | choose a save |
| A | copy or delete it |
| L and R | the other slot |
| X | read the cards again |
| B | back |

## How it works

**It never waits for a card.** A card takes its time. `read_card` returns at once, and the answer comes in a later update. Meanwhile the screen says "Reading the card...".

```rust
if let Some(answer) = side.reading.take() {
    log_answer(slot, &answer);
    side.answer = Some(answer.map(in_order));
}
```

**It says why something is not possible.** The program looks for a reason before it offers a copy. When there is one, the row is gray and the reason stands below it.

```rust
if card.files.iter().any(|there| is_same_file(there, file)) {
    Some("it is on the other card already")
} else if card.free < file.blocks {
    Some("not enough room on the other card")
} else {
    None
}
```

**The screens are view files.** This is most of the last question, in [`views/question.blade`](views/question.blade). [Views](https://gamecube.guide/porpoise/docs/views/) explains how they work.

```blade
<column class="w-[400] pt-8">
    <button @press="close()">{{ no }}</button>
    <button @press="self.work()">{{ yes }}</button>
</column>

@if (*action == Action::Delete)
    <text class="pt-6 text-orange">It cannot be brought back.</text>
@endif
```

**A question knows its file.** It keeps the details of the file that you chose, and not a row in the list. So the answer is always about the file whose name you see.

## How it is tested

Tests have pretend memory cards: empty, missing, or failing during a copy. A script in Dolphin copies a save of eight blocks and compares every block. It once found a fault in Porpoise, which had copied only the first block and said that all was well.

## Try this

- Change the words of a question in `src/ask.rs`.
- Move the details above the list in `views/browse.blade`, while it runs.

## What is not checked

**It was never tried with a real memory card.** Do not use it on saves that you want to keep until somebody has. A card that is pulled out during a copy was not tested either.
