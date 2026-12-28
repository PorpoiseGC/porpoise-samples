"""Checks what really comes out of the sound chip in Dolphin: python3 check_sound.py.

Dolphin can write the sound of a run to a WAV file. This plays a short song to its end, then a part of a long one with a pause and a jump. Then it lays what was heard over the samples of the songs. A missing, doubled or damaged piece shows as a difference."""
import array
import io
import os
import shutil
import struct
import sys
import wave
from pathlib import Path

HERE = Path(__file__).parent
KIT = HERE.parents[1]
sys.path.insert(0, str(KIT / 'tool'))
import workspace  # noqa: F401, first because it tells Python where gcdev is
from builder import build
from game_session import GameDolphin
from card import files as songs
from sd_card import card_image, make_card

from gcdev import session
from gcdev.project import Project

DUMP_SOUND = ['-C', 'Dolphin.DSP.DumpAudio=True', '-C', 'Dolphin.DSP.DumpAudioSilent=True']
WAV_HEAD = 44
MIXER_RATE = 48000      # what the sound library believes its own speed is; the real chip is a little faster
PROBE = 300             # samples that are compared to find a place
WAVES = 600             # samples on both sides: a few waves of the lowest tone
PIECE = 256             # samples that are judged together: 5 ms
TRUSTED = .1            # of the loudest value: what rounding to the nearest sample may do to a high tone


class Recorder(GameDolphin):
    """gcdev only lets us set Dolphin's [Core] settings, so this adds the sound dump to the command that starts it."""

    def start(self):
        popen = session.subprocess.Popen

        def with_dump(command, **options):
            if 'dolphin' in Path(command[0]).name:
                command = [command[0], *DUMP_SOUND, *command[1:]]
            return popen(command, **options)

        session.subprocess.Popen = with_dump
        try:
            super().start()
        finally:
            session.subprocess.Popen = popen

    def recording(self):
        """The sound so far, as (rate, samples of the left channel). Dolphin starts a new file when the rate changes, and the largest has the songs."""
        file = max((self.tmp / 'Dump/Audio').glob('*dspdump*.wav'), key=lambda file: file.stat().st_size)
        shutil.copy(file, self.dir / 'heard.wav')
        content = file.read_bytes()
        body = content[WAV_HEAD:]
        both = array.array('h', body[:len(body) // 4 * 4])
        return struct.unpack_from('<I', content, 24)[0], both[::2]


def flow(gc):
    gc.wait_log(r'folder / has 6 rows', 30)
    gc.step('A short song to its end')
    for _ in range(5): gc.press('D_DOWN')
    gc.press('A'); gc.wait_log(r'song Hello'); gc.wait_log(r'over', 20); gc.play_for(.3)
    gc.step('Six seconds of a long song')
    for _ in range(4): gc.press('D_UP')
    gc.press('A'); gc.wait_log(r'folder /Long/'); gc.play_for(.2)
    gc.press('A'); gc.wait_log(r'song Slow Climb'); gc.play_for(6)
    gc.step('Pause for one second'); gc.press('A'); gc.play_for(1)
    gc.step('Play on for two seconds'); gc.press('A'); gc.play_for(2)
    gc.step('Jump 100 seconds ahead')
    for _ in range(10): gc.press('D_RIGHT')
    gc.play_for(4)
    gc.rate, gc.sound = gc.recording()


class Song:
    """The samples of a song as the player should send them, at any place."""

    def __init__(self, file):
        with wave.open(io.BytesIO(file)) as content:
            self.rate, channels = content.getframerate(), content.getnchannels()
            every = array.array('h', content.readframes(content.getnframes()))
        self.samples = every[::channels]    # the left side, as in the recording
        self.step = (self.rate << 16) // MIXER_RATE / 65536     # how far the library goes for each sample that it makes
        self.loudest = max(map(abs, self.samples))

    def at(self, place):
        place = int(place)
        return self.samples[place] if 0 <= place < len(self.samples) else 0

    def difference(self, sound, start, place, count, every=1):
        """The average difference when sound[start] lies on this place of the song."""
        looks = range(0, count, every)
        return sum(abs(sound[start + i] - self.at(place + i * self.step)) for i in looks) / len(looks)

    def find(self, sound, start, count, low, high):
        """The place between two others where the sound fits best. A tone looks the same in many places, so the best of each quarter of a second is judged again with much more sound, and then the places a few waves beside it."""
        def fits(place):
            return self.difference(sound, start, place, PROBE, 6)

        slices = range(max(0, int(low)), int(high), self.rate // 4)
        best = [min(range(first, min(first + self.rate // 4, int(high))), key=fits) for first in slices]
        near = min(best, key=lambda place: self.difference(sound, start, place, count, 7))
        return min(range(near - WAVES, near + WAVES), key=lambda place: self.difference(sound, start, place, count, 101))


def stretches(sound, rate):
    """The parts with sound in them, as (start, end). A twentieth of a second of silence lies between them."""
    found, last = [], None
    for i, value in enumerate(sound):
        if value == 0:
            continue
        if last is None or i - last > rate // 20:
            found.append([i, i])
        found[-1][1] = last = i
    return found


def compare(name, song, sound, rate, part, low, high):
    """Finds where in the song a part of the recording is, and compares all of it. Returns where it began and ended, in seconds of the song."""
    start, end = part
    probe = start + rate // 20
    place = song.find(sound, probe, (end - probe) // 2, low * song.rate, high * song.rate) - (probe - start) * song.step
    count = end - start
    # The worst piece counts, because a short hole would vanish in an average of seconds.
    pieces = [song.difference(sound, start + i, place + i * song.step, PIECE) for i in range(0, count - PIECE, PIECE)]
    difference = max(pieces) / song.loudest
    begins, ends = place / song.rate, (place + count * song.step) / song.rate
    verdict = 'every sample is there' if difference < TRUSTED else 'DIFFERENT'
    print(f'{name}: from {begins:.3f} s to {ends:.3f} s of the song, at worst {difference:.1%} different: {verdict}')
    return begins, ends, difference < TRUSTED


def main():
    build('music-player')
    make_card('music-player')
    os.chdir(HERE)
    project = Project()
    run = Recorder(project, project.elf, 'sound', sd=card_image('music-player'), video=False)
    result = run.run(flow)
    if not result['pass']:
        sys.exit(result['error'])
    card = songs()
    hello, climb = Song(card['Hello.wav']), Song(card['Long']['Slow Climb.wav'])
    sound, rate = run.sound, run.rate
    parts = stretches(sound, rate)
    print(f"\n{len(sound) / rate:.1f} s at {rate} Hz, in {run.dir / 'heard.wav'}")

    begins, ends, whole = compare('Hello', hello, sound, rate, parts[0], 0, .1)
    until_end = len(hello.samples) / hello.rate - ends < .01
    _, stopped, first = compare('Slow Climb', climb, sound, rate, parts[1], 0, .1)
    resumed = [parts[2][0], parts[2][0] + rate]       # the first second is enough: later there are the jumps
    went_on, _, second = compare('after the pause', climb, sound, rate, resumed, stopped - 1, stopped + 1)
    _, _, third = compare('after the jumps', climb, sound, rate, parts[-1], 100, 115)

    print(f'Hello was heard to its end: {until_end}')
    print(f'The pause lost {(went_on - stopped) * 1000:.1f} ms of the song')
    sys.exit(0 if whole and until_end and first and second and third and abs(went_on - stopped) < .001 else 1)


if __name__ == '__main__':
    main()
