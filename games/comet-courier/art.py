"""Draws every picture, builds every model and makes every sound of Comet Courier, the same each time. Run it again after a change: porpoise run art.py"""
import math
import random
import struct
import wave
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent / 'assets'


def png(name, w, h, pixel):
    rows = b''.join(b'\0' + b''.join(bytes(max(0, min(255, int(c))) for c in pixel(x + .5, y + .5)) for x in range(w)) for y in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    data = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(rows, 9)) + chunk(b'IEND', b'')
    (OUT / name).write_bytes(data)


def edge(d):
    return max(0, min(1, .5 - d))


def heart(x, y):
    u, v = (x - 16) / 12, (18 - y) / 12
    f = (u * u + v * v - 1) ** 3 - u * u * v ** 3
    return 235, 70, 90, 255 * edge(f * 6)


def gem(x, y):
    d = abs(x - 16) + abs(y - 16) * .75 - 12
    k = 1.15 if x < 16 else .8
    return 80 * k, 220 * k, 255 * k, 255 * edge(d)


def spark(x, y):
    r = math.hypot(x - 16, y - 16) / 16
    return 255, 255, 255, 255 * max(0, 1 - r) ** 1.5


def spinner(x, y):
    dx, dy = x - 32, y - 32
    a = (math.atan2(dy, dx) / math.tau) % 1
    return 255, 255, 255, 255 * a * edge(abs(math.hypot(dx, dy) - 22) - 5)


def logo(x, y):
    head = math.hypot(x - 208, y - 64) - 30
    tail = 0 if x > 208 else max(0, 1 - abs(y - 64) / (1 + 28 * x / 208)) * x / 208
    a = max(edge(head), tail * .9)
    heat = edge(head)
    return 255, 150 + 90 * heat, 60 + 150 * heat, 255 * a


def ground(x, y):
    line = min(x % 32, 32 - x % 32, y % 32, 32 - y % 32)
    k = 1.7 if line < 1 else 1
    n = 6 * math.sin(x * .31) * math.cos(y * .27)
    return 26 * k + n, 34 * k + n, 58 * k + n, 255


def sub(a, b):
    return [a[i] - b[i] for i in range(3)]


def unit(a):
    n = math.sqrt(sum(c * c for c in a)) or 1
    return [c / n for c in a]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def obj(name, tris, colour):
    """Flat-shaded triangles, counter-clockwise from outside, with a plain material."""
    v, n, f = [], [], []
    for t in tris:
        normal = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])))
        n.append('vn %.4f %.4f %.4f' % tuple(normal))
        for p in t: v.append('v %.4f %.4f %.4f' % tuple(p))
        i = len(v) - 2
        f.append(f'f {i}/1/{len(n)} {i + 1}/1/{len(n)} {i + 2}/1/{len(n)}')
    (OUT / f'{name}.mtl').write_text(f'newmtl {name}\nKd %.3f %.3f %.3f\n' % colour)
    (OUT / f'{name}.obj').write_text('\n'.join([f'mtllib {name}.mtl', f'o {name}', *v, 'vt 0.5 0.5', *n, f'usemtl {name}', *f, '']))


def outward(tris):
    """Turns each triangle so that it faces away from the middle of the model."""
    fixed = []
    for a, b, c in tris:
        n = cross(sub(b, a), sub(c, a))
        mid = [(a[i] + b[i] + c[i]) / 3 for i in range(3)]
        fixed.append((a, b, c) if sum(n[i] * mid[i] for i in range(3)) >= 0 else (a, c, b))
    return fixed


def rock():
    g = (1 + math.sqrt(5)) / 2
    p = [[-1, g, 0], [1, g, 0], [-1, -g, 0], [1, -g, 0], [0, -1, g], [0, 1, g], [0, -1, -g], [0, 1, -g], [g, 0, -1], [g, 0, 1], [-g, 0, -1], [-g, 0, 1]]
    faces = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    bump = lambda q: 1 + .13 * math.sin(q[0] * 5 + 1) * math.cos(q[1] * 4) + .09 * math.sin(q[2] * 7)
    place = lambda q: [c * bump(q) for c in q]
    tris = []
    for face in faces:
        a, b, c = (unit(p[i]) for i in face)
        ab, bc, ca = (unit([(q[i] + r[i]) / 2 for i in range(3)]) for q, r in ((a, b), (b, c), (c, a)))
        tris += [tuple(place(q) for q in t) for t in ((a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca))]
    return tris


def models():
    top, low = [0, .9, 0], [0, -.9, 0]
    ring = [[.55 * math.cos(i * math.tau / 6), 0, .55 * math.sin(i * math.tau / 6)] for i in range(6)]
    crystal = [t for i in range(6) for t in ((top, ring[i], ring[(i + 1) % 6]), (low, ring[i], ring[(i + 1) % 6]))]
    nose, back, up, down, left, right = [0, 0, -1.1], [0, .05, .6], [0, .38, .25], [0, -.2, .3], [-1, -.05, .75], [1, -.05, .75]
    ship = [(nose, up, left), (nose, up, right), (nose, down, left), (nose, down, right), (back, up, left), (back, up, right), (back, down, left), (back, down, right)]
    obj('crystal', outward(crystal), (.35, .85, 1))
    obj('ship', outward(ship), (1, .62, .2))
    obj('rock', outward(rock()), (.55, .5, .48))


def sound(name, seconds, rate, wave_at):
    n = int(seconds * rate)
    with wave.open(str(OUT / name), 'wb') as w:
        w.setparams((1, 2, rate, n, 'NONE', ''))
        w.writeframes(b''.join(struct.pack('<h', int(max(-1, min(1, wave_at(i / rate))) * 30000)) for i in range(n)))


def sounds():
    tone = lambda f, t: math.sin(math.tau * f * t)
    rnd = random.Random(3)
    sound('collect.wav', .35, 32000, lambda t: .5 * math.exp(-7 * t) * tone(880 if t < .08 else 1318.5, t))
    sound('bang.wav', .4, 32000, lambda t: .7 * math.exp(-9 * t) * (.6 * tone(90 - 60 * t, t) + .4 * rnd.uniform(-1, 1)))
    sound('select.wav', .09, 32000, lambda t: .4 * math.exp(-30 * t) * tone(660, t))
    notes = [57, 60, 64, 69, 53, 57, 60, 65, 48, 52, 55, 60, 55, 59, 62, 67]
    freq = lambda m: 440 * 2 ** ((m - 69) / 12)

    def music(t):
        i, u = int(t / .25), t % .25
        lead = math.exp(-6 * u) * tone(freq(notes[i % 16] + 12), t)
        bass = math.exp(-1.5 * (t % 1)) * tone(freq(notes[i // 4 % 4 * 4] - 12), t)
        return min(1, u / .004) * .22 * lead + .25 * min(1, t % 1 / .01) * bass
    sound('music.wav', 8, 32000, music)


def main():
    for name, w, h, f in (
        ('heart.png', 32, 32, heart), ('gem.png', 32, 32, gem), ('spark.png', 32, 32, spark),
        ('spinner.png', 64, 64, spinner), ('logo.png', 256, 128, logo), ('textures/ground.png', 128, 128, ground),
    ):
        png(name, w, h, f)
    models()
    sounds()


if __name__ == '__main__':
    main()
