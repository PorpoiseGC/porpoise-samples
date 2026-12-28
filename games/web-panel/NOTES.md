# Notes on the web panel

The console is a small web server. Its page switches a lamp on the TV and sends a message of up to 60 letters. The player sends an answer back, and the page shows it within a second.

**Size.** 190 lines without tests, and a page of 38 lines. The release program is 725 KB, 91 memory card blocks.

**A real page was fetched from the Mac.** No admin rights were needed. `gcdev/lan.py` is a private network of two in one Python program, and Dolphin connects to it through a socket. `kit flow` cannot switch it on, so `flows/phone.py` starts it with the console's port 80. By hand I also opened the page in Chromium, 390 dots wide, pressed a button and sent a message. That is not a part of the flow.

**Pleasant.** `site.visit()` once in each update is all there is to it. `visit("/")` and `page()` make tests short. The words for a missing network are ready to show.

**Awkward, with the line I wanted.**

- Forms have to be taken apart by hand, `+` and `%21` included. Wanted: `visit.field("words")`.
- `visit` in tests cannot send a form. I wrote a request into the pretend console. Wanted: `send_form("/message", "words=Hello")`.
- The kit can only answer 200 and 404. After a form a page should send the browser on, or loading it again sends the form again. Wanted: `visit.go_to("/")`. I send a page that moves on by itself.
- `Visit` does not say whether it was GET or POST.
- Text from a stranger must be made safe for a page by hand. Wanted: `html_words(&message)`.
- Long text does not break into lines. Wanted: `text_in!(200, 228, 380, "{message}")`.
- An `.html` file in `assets` becomes bytes. Mine is called `page.txt` so that it becomes text.
- Tests always have a network. Wanted: `without_network()`.
- Letters outside plain English show as `?` on the TV.

**What the docs did not say, or said wrongly.** `address()` already starts with `http://`, but the example in how-do-i.md, line 210, writes `Open http://{address}`. `Site::open(80)` and its port are not in the example.

**Not checked.** A real network adapter, a phone, more than one browser at the same time, plugging the cable in later (from the code in engine/net.c, the network is only tried once), and the sounds by ear.
