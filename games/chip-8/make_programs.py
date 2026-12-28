"""Writes our own CHIP-8 programs and the beep: python3 make_programs.py

It is a very small assembler: each function below makes one instruction of two bytes. The numbers are in the CHIP-8 instruction table that src/chip.rs also follows."""
import struct
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import sound

ASSETS = HERE / 'assets'
START = 0x200       # where programs begin in the memory of a CHIP-8
LEFT, RIGHT, FIRE = 4, 6, 5     # keys


class Program:
    """Bytes with labels. An instruction may name a label that comes later."""

    def __init__(self):
        self.bytes = bytearray()
        self.labels = {}
        self.fixes = []

    def label(self, name):
        self.labels[name] = START + len(self.bytes)

    def word(self, value):
        self.bytes += struct.pack('>H', value)

    def to(self, first_digit, name):
        """An instruction whose last three digits are an address."""
        self.fixes.append((len(self.bytes), name))
        self.word(first_digit << 12)

    def picture(self, name, *rows):
        self.label(name)
        self.bytes += bytes(rows)

    def finish(self):
        for at, name in self.fixes:
            word = struct.unpack_from('>H', self.bytes, at)[0] | self.labels[name]
            struct.pack_into('>H', self.bytes, at, word)
        return bytes(self.bytes)

    def clear(self): self.word(0x00E0)
    def leave(self): self.word(0x00EE)
    def jump(self, name): self.to(0x1, name)
    def call(self, name): self.to(0x2, name)
    def skip_if(self, x, value): self.word(0x3000 | x << 8 | value)
    def skip_unless(self, x, value): self.word(0x4000 | x << 8 | value)
    def set(self, x, value): self.word(0x6000 | x << 8 | value & 255)
    def add(self, x, value): self.word(0x7000 | x << 8 | value & 255)
    def copy(self, x, y): self.word(0x8000 | x << 8 | y << 4)
    def add_from(self, x, y): self.word(0x8004 | x << 8 | y << 4)
    def take_from(self, x, y): self.word(0x8005 | x << 8 | y << 4)
    def point_at(self, name): self.to(0xA, name)
    def random(self, x, mask): self.word(0xC000 | x << 8 | mask)
    def draw(self, x, y, rows): self.word(0xD000 | x << 8 | y << 4 | rows)
    def skip_if_up(self, key_in): self.word(0xE0A1 | key_in << 8)
    def read_timer(self, x): self.word(0xF007 | x << 8)
    def wait_key(self, x): self.word(0xF00A | x << 8)
    def start_timer(self, x): self.word(0xF015 | x << 8)
    def beep(self, x): self.word(0xF018 | x << 8)
    def digit(self, x): self.word(0xF029 | x << 8)
    def decimal(self, x): self.word(0xF033 | x << 8)
    def load(self, last): self.word(0xF065 | last << 8)

    def pause(self, name, updates, spare):
        """Waits so many sixtieths of a second."""
        self.set(spare, updates)
        self.start_timer(spare)
        self.label(name)
        self.read_timer(spare)
        self.skip_if(spare, 0)
        self.jump(name)


def bounce():
    """A ball that beeps at the walls. V0 and V1 are its place, V2 and V3 its direction."""
    p = Program()
    p.set(0, 20); p.set(1, 9); p.set(2, 1); p.set(3, 1); p.set(5, 4)
    p.point_at('ball'); p.draw(0, 1, 4)
    p.label('again')
    p.pause('wait', 2, spare=4)
    p.draw(0, 1, 4)                         # drawing it a second time takes it away
    p.add_from(0, 2); p.add_from(1, 3)
    for place, direction, wall, back in ((0, 2, 0, 1), (0, 2, 60, -1), (1, 3, 0, 1), (1, 3, 28, -1)):
        p.skip_if(place, wall); p.jump(f'no {place} {wall}')
        p.set(direction, back); p.beep(5)
        p.label(f'no {place} {wall}')
    p.draw(0, 1, 4)
    p.jump('again')
    p.picture('ball', 0x60, 0xF0, 0xF0, 0x60)
    return p.finish()


def catch():
    """Catch the drops with the paddle. V6: paddle, V7 and V8: the drop, V9: score, VA: misses that are left, VB: every other update."""
    p = Program()
    p.label('new game')
    p.clear(); p.set(6, 28); p.set(9, 0); p.set(10, 3); p.set(11, 0); p.set(12, 30)
    p.call('draw paddle'); p.call('draw score'); p.call('new drop')
    p.label('again')
    p.pause('wait', 1, spare=0)
    p.call('draw paddle')
    p.set(0, LEFT); p.skip_if_up(0); p.call('go left')
    p.set(0, RIGHT); p.skip_if_up(0); p.call('go right')
    p.call('draw paddle')
    p.set(0, 1); p.word(0x8B03)             # VB is VB xor V0, so it is 1 every other time
    p.skip_if(11, 0); p.jump('again')
    p.call('draw drop'); p.add(8, 1)
    p.skip_unless(8, 29); p.jump('at the bottom')
    p.call('draw drop')
    p.jump('again')

    p.label('at the bottom')
    p.copy(0, 7); p.add(0, 1); p.take_from(0, 6)            # how far the middle of the drop is from the left end of the paddle
    p.set(1, 0xF8); p.word(0x8012)                          # V0 and V1: only 0 to 7 leave nothing
    p.skip_if(0, 0); p.jump('missed')
    p.call('draw score'); p.add(9, 1); p.call('draw score')
    p.set(0, 5); p.beep(0)
    p.call('new drop'); p.jump('again')

    p.label('missed')
    p.set(0, 25); p.beep(0)
    p.add(10, -1); p.skip_unless(10, 0); p.jump('game over')
    p.call('new drop'); p.jump('again')

    p.label('game over')
    p.clear(); p.call('draw score')
    p.point_at('sad'); p.set(0, 28); p.set(1, 12); p.draw(0, 1, 8)
    p.label('wait for fire')
    p.wait_key(0); p.skip_if(0, FIRE); p.jump('wait for fire')
    p.jump('new game')

    p.label('go left'); p.skip_if(6, 0); p.add(6, -2); p.leave()
    p.label('go right'); p.skip_if(6, 56); p.add(6, 2); p.leave()
    p.label('draw paddle'); p.point_at('paddle'); p.draw(6, 12, 2); p.leave()
    p.label('new drop'); p.random(7, 0x3F); p.set(8, 7); p.set(0, 60); p.copy(1, 7); p.take_from(1, 0)
    p.skip_if(15, 0); p.jump('new drop')                    # too far to the right, so try again
    p.label('draw drop'); p.point_at('drop'); p.draw(7, 8, 3); p.leave()
    p.label('draw score')
    p.point_at('number'); p.decimal(9); p.load(2)
    p.set(3, 24); p.set(4, 0)
    for digit in (0, 1, 2):
        p.digit(digit); p.draw(3, 4, 5); p.add(3, 5)
    p.leave()
    p.picture('paddle', 0xFF, 0x7E)
    p.picture('drop', 0x40, 0xE0, 0xE0)
    p.picture('sad', 0x3C, 0x42, 0xA5, 0x81, 0x99, 0xA5, 0x42, 0x3C)
    p.picture('number', 0, 0, 0, 0)
    return p.finish()


def weave():
    """Fills the screen with a random pattern of slanted lines, and starts again at a press. This one goes on the SD card."""
    p = Program()
    p.label('new'); p.clear(); p.set(0, 0); p.set(1, 0)
    p.label('next')
    p.random(2, 1); p.point_at('down'); p.skip_if(2, 0); p.point_at('up')
    p.draw(0, 1, 4); p.add(0, 4)
    p.skip_if(0, 64); p.jump('next')
    p.set(0, 0); p.add(1, 4)
    p.skip_if(1, 32); p.jump('next')
    p.wait_key(3); p.jump('new')
    p.picture('down', 0x80, 0x40, 0x20, 0x10)
    p.picture('up', 0x10, 0x20, 0x40, 0x80)
    return p.finish()


def beep():
    """A tenth of a second of a square wave. It goes round and round, so it must hold only whole waves."""
    rate, pitch = 32000, 500
    wave = rate // pitch
    corner = 6          # samples from low to high; a softer edge is kinder to the ears
    one = [max(-1, min(1, (wave / 4 - abs(i - wave / 2)) / corner)) for i in range(wave)]
    sound(ASSETS / 'beep.wav', [int(value * 9000) for value in one] * (rate // 10 // wave), rate)


def main():
    ASSETS.mkdir(exist_ok=True)
    (ASSETS / 'bounce.ch8').write_bytes(bounce())
    (ASSETS / 'catch.ch8').write_bytes(catch())
    beep()


if __name__ == '__main__':
    main()
