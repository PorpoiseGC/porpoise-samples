# Notes on the web panel

The console is a small web server. Its page switches a lamp on the TV and sends a message of up to 60 letters. The player sends an answer back, and the page shows it within a second.

**Size.** 190 lines without tests, and a page of 38 lines. The release program is 696 KB, 87 memory card blocks.

**A real page was fetched from the Mac.** No admin rights were needed. `gcdev/lan.py` is a private network of two in one Python program, and Dolphin connects to it through a socket. `porpoise flow` cannot switch it on, so `flows/phone.py` starts it with the console's port 80. By hand I also opened the page in Chromium, 390 dots wide, pressed a button and sent a message. That is not a part of the flow.

**Pleasant.** `site.next_request()` once in each update is all there is to it. `visit("/")` and `page()` make tests short. The words for a missing network are ready to show.

**In Porpoise since.** `request.field("words")`, `request.redirect("/")`, `request.send_html(page)`, `escape_html`, `paragraph` that also breaks long words, `.html` files as text, letters such as é, and `send_form` and `without_network` in tests. A cable that is plugged in later is noticed too, by the code; nobody has tried it.

**Awkward.**

- `Request` does not say whether it was GET or POST.

**Visitors in Dolphin.** The first version showed an address that nobody could open, because Dolphin's own network lets no one in. `visitors = 8080` in `Cargo.toml` now makes Porpoise take visitors on this Mac's own address. Checked from the Mac at that address, in the ordinary Dolphin app, and with a phone on 2026-12-28.

**A phone that goes on calling.** After the web panel had closed, the phone's calls still reached the network adapter, and the launcher stood still with a black picture. The network is now told to be quiet before the next program starts. `tool/check_visitors.py` keeps it so.

**Not checked.** A real network adapter, more than one browser at the same time, plugging the cable in later, and the sounds by ear.
