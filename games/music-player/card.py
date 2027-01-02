"""The songs in the disc image of the music player, and on the SD card of its scripts. All of them are our own."""
import array
import io
import math
import struct
import wave

from art import mix, notes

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


def files():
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
