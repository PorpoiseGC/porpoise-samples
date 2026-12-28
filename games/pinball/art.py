"""Draws the pictures and makes the sounds of Pinball: python3 art.py"""
import math
import re
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, mix, notes, sound, tone  # noqa: E402

ASSETS = HERE / 'assets'


def numbers_of_the_table():
    """The outside wall and the two triangles, read from src/table.rs, so that the painting always fits the game."""
    code = (HERE / 'src/table.rs').read_text()
    names = {name: float(value) for name, value in re.findall(r'const (\w+): f32 = ([\d.]+);', code)}
    outside = code.split('// The outside')[1].split('],')[0]
    points = [tuple(float(names.get(v, v)) for v in pair) for pair in re.findall(r'\((\w+(?:\.\d)?), ([\w.]+)\)', outside)]
    slings = code.split('const SLINGS')[1].split('];\n')[0]
    corners = [(float(x), float(y)) for x, y in re.findall(r'x: ([\d.]+), y: ([\d.]+)', slings)]
    return names, points, [corners[:3], corners[3:]]


def table():
    """Everything flat: the felt inside the wall, the lane, and some decoration."""
    names, outside, slings = numbers_of_the_table()
    left, top, lane = names['TABLE_LEFT'], 20, names['LANE']
    canvas = Canvas(int(names['TABLE_RIGHT'] - left), 480 - top)

    def moved(points):
        return [(x - left, y - top) for x, y in points]

    felt = lambda x, y: (24 + y // 24, 34 + y // 16, 78 + y // 9, 255)
    bottom = [(lane, 480), (left, 480)]
    canvas.polygon(moved(outside + bottom), '#0a0c18')
    canvas.polygon(moved([p for p in outside if p[0] <= lane] + [(lane, 45), *bottom]), felt)
    canvas.star(135, 235, 62, 26, 5, '#2d3f7d').star(135, 235, 44, 18, 5, '#354b93')
    for x in (75, 135, 195):
        canvas.polygon([(x, 330 - abs(x - 135) / 3), (x + 9, 346 - abs(x - 135) / 3), (x - 9, 346 - abs(x - 135) / 3)], '#4a62b5')
    for corners in slings:
        canvas.polygon(moved(corners), '#5b3f9a')
    canvas.save(ASSETS / 'table.png')


def ball():
    canvas = Canvas(20).circle(10, 10, 9.5, '#7d8798').circle(9.4, 9.2, 8.2, '#b9c3d3').circle(8, 7.4, 5, '#dfe6f0')
    canvas.circle(7, 6, 2.4, '#ffffff').save(ASSETS / 'ball.png')


def bumper(name, ring, cap, shine):
    canvas = Canvas(56).circle(28, 28, 27, '#1c2238').circle(28, 28, 25.5, ring).circle(28, 28, 19, '#f2f4ff')
    canvas.circle(28, 28, 16.5, cap).star(28, 28, 11, 4.8, 5, shine)
    canvas.save(ASSETS / f'{name}.png')


def flipper():
    """Points to the right. It turns about the middle of its thick end, which is the middle of the picture."""
    canvas = Canvas(136, 24)
    canvas.polygon([(68, 3), (122, 7), (122, 17), (68, 21)], '#ff5c7a').circle(68, 12, 9, '#ff5c7a').circle(122, 12, 5, '#ff5c7a')
    canvas.polygon([(68, 6), (121, 9), (121, 12), (68, 12)], '#ff9db0').circle(68, 12, 4, '#f2f4ff')
    canvas.save(ASSETS / 'flipper.png')


def target(name, colour, edge):
    Canvas(12, 26).box(0, 0, 12, 26, edge, round=3).box(2, 2, 8, 22, colour, round=2).save(ASSETS / f'{name}.png')


def spark():
    canvas = Canvas(16)
    canvas.dots = [(255, 255, 255, round(255 * max(0, 1 - math.hypot(i % 16 - 7.5, i // 16 - 7.5) / 8))) for i in range(256)]
    canvas.save(ASSETS / 'spark.png')


def sounds():
    tone(ASSETS / 'pop.wav', .22, lambda t: 760 - 900 * t, loud=.7, shape='triangle', fade=2)
    tone(ASSETS / 'sling.wav', .14, lambda t: 380 - 1200 * t, loud=.7, noise=.2, shape='square', fade=2)
    tone(ASSETS / 'flip.wav', .07, 130, loud=.8, noise=.4, fade=2)
    tone(ASSETS / 'launch.wav', .4, lambda t: 200 + 900 * t, loud=.5, noise=.3, fade=1.5)
    tone(ASSETS / 'ding.wav', .35, 1318, loud=.5, fade=2)
    tone(ASSETS / 'lost.wav', .8, lambda t: 420 - 380 * t, loud=.6, shape='triangle')
    sound(ASSETS / 'jackpot.wav', mix(notes('C5:.5 E5:.5 G5:.5 C6:.5 E6:2', beat=.18), notes('C4:2 G4:2', beat=.18)), 16000)


table()
ball()
bumper('bumper', '#4a8cff', '#2a4fb0', '#8fb7ff')
bumper('bumper_lit', '#ffe066', '#ff9a3c', '#fff6c9')
flipper()
target('target', '#596482', '#2b3350')
target('target_lit', '#6ee27f', '#2f8f45')
spark()
sounds()
