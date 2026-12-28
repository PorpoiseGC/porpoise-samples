# Web Panel

The console has a web page. Open it on your phone, switch a lamp on the TV and send a message. The player sends an answer back.

![A lamp, a message from somebody, and a choice of answers](picture.png)

**Source code:** [the program](src), [its tests](src/tests.rs), [pictures and sounds](assets), [the scripts that play it](flows)

```bash
./kit.sh play web-panel
```

## Controls

| | |
|---|---|
| Left and right | choose an answer |
| A | send it |

The TV shows the address to open. Your phone must be in the same network.

## How it works

**Ask once in each update whether somebody came.** There is nothing to wait for and nothing that runs beside the game.

```rust
if let Some(visit) = self.site.visit() {
    self.answer(visit);
}
```

**The address decides what happens.** The buttons on the page ask for `/lamp` and `/message`. After each, the browser goes back to the page.

```rust
match visit.path.as_str() {
    "/" => visit.show(&page::main_page(self)),
    "/state" => visit.answer("text/plain", page::state(self).as_bytes()),
    "/lamp" => {
        self.switch_lamp(&visit.field("colour").unwrap_or_default());
        visit.go_to("/");
    }
```

**The page is a file.** [`assets/page.html`](assets/page.html) has places such as `{lamp}`, and the program fills them in. A message from a visitor goes through `html_words` first, so that nobody can send a piece of a page. It is filled in last, so that nothing in it is taken for such a place.

```rust
PAGE.replace("{buttons}", &lamp_buttons())
    .replace("{lamp}", LAMPS[panel.lamp].0)
    .replace("{reply}", REPLIES[panel.reply])
    .replace("{message}", &html_words(&panel.message))
```

**It stays up to date by itself.** The page asks for `/state` once a second, which is three lines of plain text.

## How it is tested

A test can visit the page, send a form and read the answer, all without a network. One sends a message that is a piece of a page, and one sends a very long one. A script in `flows/phone.py` goes further: it starts the program in Dolphin and opens the page from the Mac, as a phone would.

## Try this

- Add a colour to `LAMPS`, and make its number one larger. The page gets a button for it by itself.
- Change the page in `assets/page.html`.
- Add an answer to `REPLIES`, in the same way.

## What is not checked

It has not run on a real GameCube with a network adapter. In Dolphin it was opened from a phone.
