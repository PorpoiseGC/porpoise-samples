"""Makes an SD card image for Dolphin with a folder chip8: python3 make_card.py. It goes to out/chip-8/sd.img, which Git ignores.

The FAT32 writer is borrowed from the music player, because the kit has no tool for this yet."""
import importlib.util
import struct
from pathlib import Path

from make_programs import bounce, catch, weave

HERE = Path(__file__).parent
IMAGE = HERE.parents[1] / 'out/chip-8/sd.img'
MEGABYTES = 64


def card_maker():
    file = HERE.parent / 'music-player/make_card.py'
    spec = importlib.util.spec_from_file_location('music_player_card', file)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.Card


def files():
    broken = struct.pack('>3H', 0x6001, 0x7001, 0x8018)     # the last one is not an instruction
    more = {f'Bounce {n}.ch8': bounce() for n in range(1, 4)}
    return {'Weave.ch8': weave(), 'Broken.ch8': broken, 'Too large.ch8': bytes(4000), 'Catch.ch8': catch(), 'readme.txt': b'Not a program', **more}


def main():
    card = card_maker()(MEGABYTES)
    card.save(IMAGE, card.folder({'chip8': files()}, is_root=True))
    print(f'Made {IMAGE}')


if __name__ == '__main__':
    main()
