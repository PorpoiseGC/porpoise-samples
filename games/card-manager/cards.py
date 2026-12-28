"""Makes two memory cards for the scripts in `flows`, in the folder of their own runs. No other card is ever used.

A card is a folder here, with one .gci file for each save: 64 bytes about the file, and then its blocks."""
import shutil
import struct
from pathlib import Path

BLOCK = 8192
ABOUT = 64              # bytes in front of the blocks
TITLE_AT = 0            # where in the blocks the two lines for the player are
NOTHING = 0xFFFFFFFF    # there is no picture

# Folders of the runs only, so that the player's own cards are never touched.
CARDS = Path(__file__).resolve().parent / '.gcdev/cards'

# The game that made it, the file name, how many blocks, the title and the line below it. All invented.
ON_A = [
    ('DKIE', 'kites', 8, 'Paper Kites', 'Wind level 12'),
    ('DFEE', 'ferry', 3, 'Night Ferry', 'Harbour 4, 2 passengers'),
    ('DLAE', 'lantern', 5, 'Lantern Road', 'Chapter 3'),
    *[('DGAE', f'garden{number:02}', number, f'Garden plot {number:02}', f'{number * 7} flowers') for number in range(1, 11)],
]
ON_B = [ON_A[1]]


def make_save(folder, game, name, blocks, title, comment):
    about = struct.pack(
        '>4s2sBB32sIIHHBBHHHI', game.encode(), b'HB', 0xFF, 0, name.encode(), 0, NOTHING,
        0, 0, 4, 0, 5, blocks, 0xFFFF, TITLE_AT,
    )
    assert len(about) == ABOUT
    content = bytearray((at + at // BLOCK * 37) % 256 for at in range(blocks * BLOCK))     # each block differs
    content[:64] = struct.pack('32s32s', title.encode(), comment.encode())
    (folder / f'HB-{game}-{name}.gci').write_bytes(about + content)


def make_cards(flow):
    """New cards for one script, because scripts may run at the same time. Returns their folders."""
    shutil.rmtree(CARDS / flow, ignore_errors=True)
    card_a, card_b = CARDS / flow / 'a', CARDS / flow / 'b'
    for folder, saves in ((card_a, ON_A), (card_b, ON_B)):
        folder.mkdir(parents=True)
        for save in saves:
            make_save(folder, *save)
    return card_a, card_b


def blocks_of(folder, name):
    """The blocks of a save, without what the card adds about it. Nothing when it is not there."""
    for file in folder.glob('*.gci'):
        try:
            content = file.read_bytes()
        except FileNotFoundError:   # Dolphin renamed it just now, which is how it deletes
            continue
        if content[8:40].rstrip(b'\0') == name.encode():
            return content[ABOUT:]
    return None
