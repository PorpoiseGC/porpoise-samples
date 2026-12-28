"""The programs on the SD card of the emulator. All of them are our own."""
import struct

from make_programs import bounce, catch, weave


def files():
    broken = struct.pack('>3H', 0x6001, 0x7001, 0x8018)     # the last one is not an instruction
    more = {f'Bounce {n}.ch8': bounce() for n in range(1, 4)}
    programs = {'Weave.ch8': weave(), 'Broken.ch8': broken, 'Too large.ch8': bytes(4000), 'Catch.ch8': catch(), **more}
    return {'chip8': programs | {'readme.txt': b'Not a program'}}
