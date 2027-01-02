"""The sky of Comet Courier, which the game reads from the disc image or the SD card. It plays without one too."""
import random
import struct


def stars():
    """512 by 512 dots in the blocks of 4 by 4 that the graphics chip reads."""
    rnd = random.Random(7)
    px = [[(8 + 30 * y / 512, 8 + 14 * y / 512, 30 + 50 * y / 512) for x in range(512)] for y in range(512)]
    for _ in range(900):
        x, y, b = rnd.randrange(512), rnd.randrange(512), rnd.randrange(90, 255)
        px[y][x] = (b, b, b)
    out = bytearray()
    for by in range(0, 512, 4):
        for bx in range(0, 512, 4):
            for y in range(by, by + 4):
                for x in range(bx, bx + 4):
                    r, g, b = (int(c) for c in px[y][x])
                    out += struct.pack('>H', r >> 3 << 11 | g >> 2 << 5 | b >> 3)
    return bytes(out)


def files():
    return {'backdrop.bin': stars()}
