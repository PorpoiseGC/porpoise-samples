"""Draws the pictures and makes the sounds of Storm Harbour: python3 art.py"""
import math
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, mix, notes, sound, tone  # noqa: E402

ASSETS = HERE / 'assets'


def places(kind):
    """Every line of layout.txt that starts with this word, as lists of points, so that the painting always fits the game."""
    lines = [line.split() for line in (ASSETS / 'layout.txt').read_text().splitlines()]
    return [[tuple(float(value) for value in point.split(',')) for point in words[1:]] for words in lines if words and words[0] == kind]


def sea(x, y):
    """Darker at the far end, with short waves in rows."""
    row, height = divmod(y - 90, 32)
    along = (x + row % 2 * 30) % 62
    if row >= 0 and along < 20 and abs(height - 16 - abs(along - 10) / 3) < 1.2:
        return 44, 106, 134, 255
    return 10 + y // 40, 30 + y // 9, 48 + y // 6, 255


def table():
    """Everything flat: the sea at night inside the wall, the island with its lighthouse, and foam."""
    left, top = 147, 16
    canvas = Canvas(356, 464)

    def moved(points):
        return [(x - left, y - top) for x, y in points]

    outside = places('wall')[0]
    canvas.polygon(moved([*outside, (468, 480)]), sea)
    x, y = 309 - left, 286 - top
    canvas.circle(x, y, 31, '#1d5a70').circle(x, y, 27, '#c9b37e').circle(x, y, 22, '#5d8a4e')
    canvas.circle(x, y, 14, '#e8ecef').circle(x, y, 10.5, '#d0473f')
    for corners in places('sling'):
        canvas.polygon(moved(corners), '#7d2f3a')
    canvas.save(ASSETS / 'table.png')


def ship():
    canvas = Canvas(28, 24)
    canvas.polygon([(2, 15), (26, 15), (21, 22), (6, 22)], '#d9824a').polygon([(13, 2), (13, 13), (4, 13)], '#f4f1e4')
    canvas.polygon([(15, 4), (15, 13), (23, 13)], '#cfd8dc').save(ASSETS / 'ship.png')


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


def buoy(name, colour, edge):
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
    tone(ASSETS / 'tick.wav', .05, 900, loud=.4, shape='square', fade=2)
    tone(ASSETS / 'horn.wav', .7, 146, loud=.6, shape='square', fade=1)
    tone(ASSETS / 'whoosh.wav', .5, lambda t: 300 + 700 * t, loud=.4, noise=.6, fade=1.5)
    tone(ASSETS / 'thunder.wav', 1.2, lambda t: 70 - 30 * t, loud=.8, noise=.7, fade=1.5)
    sound(ASSETS / 'jackpot.wav', mix(notes('C5:.5 E5:.5 G5:.5 C6:.5 E6:2', beat=.18), notes('C4:2 G4:2', beat=.18)), 16000)


table()
ship()
ball()
bumper('bumper', '#4a8cff', '#2a4fb0', '#8fb7ff')
bumper('bumper_lit', '#ffe066', '#ff9a3c', '#fff6c9')
flipper()
buoy('buoy', '#a5483f', '#4a2320')
buoy('buoy_lit', '#ffd35c', '#a8751c')
spark()
sounds()
