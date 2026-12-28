"""Makes an SD card image for Dolphin with songs of our own: python3 make_card.py. It goes to out/music-player/sd.img, which Git ignores.

gcdev can also make a card, but only with short names and without folders, so the FAT32 file system is written here."""
import array
import io
import math
import struct
import sys
import wave
from pathlib import Path

HERE = Path(__file__).parent
KIT = HERE.parents[1]
sys.path.insert(0, str(KIT / 'tool'))
from art import mix, notes

IMAGE = KIT / 'out/music-player/sd.img'
MEGABYTES = 64
SECTOR = 512            # a cluster is one sector, because FAT32 needs at least 65525 of them
RESERVED = 32
LAST = 0x0FFFFFFF       # the end of a file in the table
FOLDER, FILE, LONG_NAME = 0x10, 0x20, 0x0F
DATE = (2026 - 1980) << 9 | 1 << 5 | 1

CLIMB_SECONDS = 180
CLIMB_RATE = 44100


def climb_pitch(second):
    """Each second of Slow Climb has a pitch of its own, so the sound itself says which place in the song it is."""
    return 300 + 5 * second


def wav(samples, rate, channels=1, bits=16):
    file = io.BytesIO()
    with wave.open(file, 'wb') as out:
        out.setnchannels(channels)
        out.setsampwidth(bits // 8)
        out.setframerate(rate)
        out.writeframes(bytes(samples) if bits == 8 else array.array('h', samples).tobytes())
    return file.getvalue()


def slow_climb():
    """Three minutes in two channels: 32 MB, more than the memory of the console. The right channel is quieter."""
    turns = 0
    samples = array.array('h')
    for second in range(CLIMB_SECONDS):
        step = climb_pitch(second) / CLIMB_RATE * math.tau
        for i in range(CLIMB_RATE):
            turns += step
            value = math.sin(turns) * (9000 + 6000 * math.sin(i / CLIMB_RATE * math.tau * 2))
            samples.append(int(value))
            samples.append(int(value / 2))
    return wav(samples, CLIMB_RATE, channels=2)


def with_picture_before_the_sound(file):
    """Music programs put covers and names in front of the samples. A player must step over them."""
    extra = b'LIST' + struct.pack('<I', 20_001) + b'x' * 20_002     # an odd size, so there is a byte to fill up
    body = file[12:36] + extra + file[36:]
    return b'RIFF' + struct.pack('<I', len(body) + 4) + b'WAVE' + body


def songs():
    """What is on the card. A dictionary is a folder."""
    walk = mix(
        notes('C4 E4 G4 E4 A4 G4 E4:2 D4 F4 A4 F4 G4 E4 C4:2 C4 E4 G4 C5 B4 G4 E4:2 F4 A4 G4 F4 E4 D4 C4:2', beat=.22, rate=32000),
        notes('C3:4 A3:4 D3:4 C3:4 C3:4 G3:4 F3:4 C3:4', beat=.22, rate=32000),
    )
    rain = notes('A4 C5 E5 C5 A4 C5 E5 C5 F4 A4 C5 A4 E4 G4 B4 G4', beat=.3, rate=22050, shape='sine', loud=.5)
    hello = notes('G4 C5 E5 G5:2', beat=.2, rate=32000, loud=.5)
    many = {f'Song {n:02}.wav': wav(notes(f'{note}4:2', beat=.4), 16000) for n, note in enumerate('CDEFGABAGFEDCDEFGA', 1)}
    return {
        'Hello.wav': wav(hello, 32000),
        'notes.txt': b'This is not a song, so the player leaves it out.',
        'Tunes': {
            'Morning Walk.wav': wav(walk, 32000),
            'Rainy Window.wav': with_picture_before_the_sound(wav([side for value in rain for side in (value, value)], 22050, channels=2)),
            'The song with a name that is much too long for one line on any television.wav': wav(hello, 32000),
        },
        'Long': {'Slow Climb.wav': slow_climb()},
        'Many': many,
        'Empty': {},
        'Trouble': {'Eight bits.wav': wav([128] * 8000, 8000, bits=8), 'Not a song.wav': b'Just words. ' * 40},
    }


class Card:
    """A FAT32 file system: a table that says for each cluster which one is next, and the clusters."""

    def __init__(self, megabytes):
        self.sectors = megabytes * 2048
        self.table_sectors = (self.sectors * 4 + SECTOR - 1) // SECTOR
        self.table = [0x0FFFFFF8, LAST]
        self.data = bytearray()

    def store(self, content):
        """Puts bytes in the next free clusters, and returns the first. Nothing takes no cluster."""
        count = -(-len(content) // SECTOR)
        if not count:
            return 0
        first = len(self.table)
        self.table += [*range(first + 1, first + count), LAST]
        self.data += content.ljust(count * SECTOR, b'\0')
        return first

    def folder(self, content, is_root=False):
        """Stores what is in a folder first, and then the folder itself. Folders only lie directly on the card, so `..` is always the root, which is written as 0."""
        entries = b''
        for number, (name, inside) in enumerate(content.items()):
            if isinstance(inside, dict):
                assert is_root, 'folders in folders need the place of the folder around them'
                first, size, kind = self.folder(inside), 0, FOLDER
            else:
                first, size, kind = self.store(inside), len(inside), FILE
            entries += named_entry(name, number, kind, first, size)
        if not is_root:
            here = len(self.table)
            entries = entry(b'.          ', FOLDER, here, 0) + entry(b'..         ', FOLDER, 0, 0) + entries
        return self.store(entries)

    def save(self, path, root):
        start = RESERVED + 2 * self.table_sectors
        assert start * SECTOR + len(self.data) <= self.sectors * SECTOR, 'the files do not fit'
        boot = bytearray(SECTOR)
        boot[:11] = b'\xeb\x58\x90GCKIT   '
        struct.pack_into('<HBHBHHBHHHII', boot, 11, SECTOR, 1, RESERVED, 2, 0, 0, 0xF8, 0, 63, 255, 0, self.sectors)
        struct.pack_into('<IHHIHH', boot, 36, self.table_sectors, 0, 0, root, 1, 6)
        boot[64:90] = b'\x80\0\x29' + b'gkit' + b'GCKIT      ' + b'FAT32   '
        info = bytearray(SECTOR)
        info[:4], info[484:488] = b'RRaA', b'rrAa'
        struct.pack_into('<II', info, 488, 0xFFFFFFFF, 0xFFFFFFFF)
        boot[510:] = info[510:] = b'\x55\xaa'
        table = struct.pack(f'<{len(self.table)}I', *self.table)
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, 'wb') as out:
            out.truncate(self.sectors * SECTOR)
            for sector, content in ((0, boot), (1, info), (6, boot), (7, info), (RESERVED, table), (RESERVED + self.table_sectors, table), (start, self.data)):
                out.seek(sector * SECTOR)
                out.write(content)


def entry(short, kind, first, size):
    return short + struct.pack('<BBBHHHHHHHI', kind, 0, 0, 0, DATE, DATE, first >> 16, 0, DATE, first & 0xFFFF, size)


def named_entry(name, number, kind, first, size):
    """An entry with a long name: the name in parts of 13 letters, the last part first, and then an old short name."""
    ending = name.rpartition('.')[2].upper()[:3] if kind == FILE else ''
    short = f'F{number:07}'.encode() + ending.ljust(3).encode()
    check = 0
    for letter in short:
        check = ((check >> 1 | check << 7) + letter) & 0xFF
    letters = name.encode('utf-16-le')
    if len(letters) % 26:
        letters = (letters + b'\0\0').ljust(-(-len(letters) // 26) * 26, b'\xff')
    parts = [letters[i:i + 26] for i in range(0, len(letters), 26)]
    entries = b''
    for place in range(len(parts), 0, -1):
        part = parts[place - 1]
        order = place | (0x40 if place == len(parts) else 0)
        entries += bytes([order]) + part[:10] + bytes([LONG_NAME, 0, check]) + part[10:22] + b'\0\0' + part[22:]
    return entries + entry(short, kind, first, size)


def main():
    card = Card(MEGABYTES)
    card.save(IMAGE, card.folder(songs(), is_root=True))
    print(f'Made {IMAGE}')


if __name__ == '__main__':
    main()
