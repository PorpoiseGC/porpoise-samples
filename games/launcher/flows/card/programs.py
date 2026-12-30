"""An SD card with a list of twelve made-up programs, for the scripts of the launcher. The real ones are on a disc that `porpoise samples` makes, and `tool/check_samples.py` of Porpoise starts them from there.

Porpoise looks on the card first and then on the disc, so the launcher finds the list. The card has no programs on it, because they only start from a disc."""
import struct
from pathlib import Path

from sd_card import Card

RUNS = Path(__file__).resolve().parent.parent.parent / '.gcdev'
MEGABYTES = 64
WIDTH, HEIGHT = 288, 216        # of a picture, as in src/sample.rs
SEA, DESERT = 'Rowing Home', 'Long Walk'
LAST = 'The Twelfth'
OTHERS = [f'Number {number}' for number in range(3, 12)]


def card_with_programs(name):
    """The settings for a Dolphin with this card in. Each script has a card of its own, because two may run at once."""
    image = RUNS / f'programs-{name}.img'
    image.parent.mkdir(exist_ok=True)
    card = Card(MEGABYTES)
    card.save(image, card.folder(content(), is_root=True))
    return {'SerialPort2': '15', 'SP2SDCardPath': image, 'SlotB': '255'}


def content():
    """The pictures lie beside `programs`, because Card makes no folders in folders."""
    programs = [
        ('../sea', SEA, 'A small boat, a large sea, and a sun at the top left'),
        ('../desert', DESERT, 'Sand as far as you can see'),
        *(('nowhere', title, 'It has no picture') for title in OTHERS),
        ('nowhere', LAST, 'The end of the list'),
    ]
    return {
        'programs': {'list.txt': ''.join('\t'.join(program) + '\n' for program in programs).encode()},
        'sea': {'picture.bin': picture((110, 180, 240), (20, 70, 150))},
        'desert': {'picture.bin': picture((250, 190, 120), (200, 130, 60))},
    }


def picture(sky, ground):
    """A sun at the top left over a flat land, in RGB565 and blocks of 4 by 4 as the graphics chip reads it."""
    def color(x, y):
        if (x - 60) ** 2 + (y - 50) ** 2 < 30 ** 2:
            return 255, 240, 120
        return sky if y < HEIGHT * .6 else ground

    data = bytearray()
    for top in range(0, HEIGHT, 4):
        for left in range(0, WIDTH, 4):
            for y in range(top, top + 4):
                for x in range(left, left + 4):
                    red, green, blue = color(x, y)
                    data += struct.pack('>H', red >> 3 << 11 | green >> 2 << 5 | blue >> 3)
    return bytes(data)
