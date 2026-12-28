"""Draws the pictures and makes the sounds of Maze Shooter: python3 art.py"""
import math
import random
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, notes, sound, tone  # noqa: E402

ASSETS = HERE / 'assets'
SIDE = 64       # dots along one side of a wall


def speckled(red, green, blue, spread, seed):
    """A colour that is a little different in each dot, so that stone looks rough."""
    dice = random.Random(seed)
    shades = [dice.uniform(-spread, spread) for _ in range(SIDE * SIDE)]

    def colour(x, y):
        shade = shades[y * SIDE + x]
        return tuple(max(0, min(255, round(part + shade))) for part in (red, green, blue)) + (255,)

    return colour


def everywhere(x, y):
    return True


def brick_wall(stone, gap, seed):
    """Four rows of bricks. Every second row starts half a brick later."""
    canvas = Canvas(SIDE).fill(everywhere, speckled(*gap, 6, seed))
    for row in range(4):
        for column in range(-1, 3):
            left = column * 32 + (16 if row % 2 else 0)
            top = row * 16
            shade = random.Random(seed * 100 + row * 10 + column % 2).randint(-12, 12)
            colour = [part + shade for part in stone]
            canvas.box(left + 1, top + 1, 30, 14, speckled(*colour, 9, seed + row), round=2)
            canvas.box(left + 2, top + 1.5, 28, 2, speckled(*[part + 22 for part in colour], 6, seed), round=1)
    return canvas


def walls():
    brick_wall((150, 112, 96), (62, 52, 58), 1).save(ASSETS / 'bricks.png')

    mossy = brick_wall((112, 116, 104), (48, 54, 54), 2)
    dice = random.Random(5)
    for _ in range(26):
        x, y = dice.uniform(0, SIDE), SIDE - abs(dice.gauss(0, 18))
        mossy.circle(x, y, dice.uniform(1.5, 5), '#4f8a45' if dice.random() < .6 else '#6dab55')
    mossy.save(ASSETS / 'moss.png')

    floor = Canvas(SIDE).fill(everywhere, speckled(58, 56, 66, 5, 3))
    for x in (0, 32):
        for y in (0, 32):
            floor.box(x + 1, y + 1, 30, 30, speckled(98 + (x ^ y) // 4, 94, 104, 8, x + y), round=3)
    floor.save(ASSETS / 'floor.png')

    ceiling = Canvas(SIDE).fill(everywhere, speckled(108, 84, 64, 8, 4))
    for y in range(0, SIDE, 16):
        ceiling.box(0, y, SIDE, 2, '#3a2c22')
    ceiling.save(ASSETS / 'ceiling.png')

    gate = Canvas(SIDE).fill(everywhere, speckled(120, 78, 44, 8, 6))
    for x in range(0, SIDE, 16):
        gate.box(x, 0, 2, SIDE, '#3f2816')
    for y in (10, 46):
        gate.box(0, y, SIDE, 7, '#7c8596').circle(8, y + 3.5, 2, '#c8d0de').circle(56, y + 3.5, 2, '#c8d0de')
    gate.circle(32, 32, 8, '#ffd84a').circle(32, 30, 2.6, '#3f2816').box(30.8, 31, 2.4, 6, '#3f2816')
    gate.save(ASSETS / 'gate.png')


def slime(squash):
    """Two of these, one flatter than the other, make it wobble."""
    top = 20 + squash
    wide = 25 + squash * .6
    canvas = Canvas(SIDE)
    canvas.fill(lambda x, y: y > top and ((x - 32) / wide) ** 2 + ((y - 63) / (63 - top)) ** 2 <= 1 and y < 63, '#3f9b4f')
    canvas.fill(lambda x, y: ((x - 32) / (wide - 4)) ** 2 + ((y - 60) / (57 - top)) ** 2 <= 1 and y < 60, '#66cf6e')
    canvas.circle(22, top + 12, 4, '#c5f7b8')
    for x in (23, 41):
        canvas.circle(x, top + 22, 6, '#ffffff').circle(x + .5, top + 23, 3, '#1c2b22')
    canvas.box(25, top + 32, 14, 3.5, '#1f5a30', round=1.7)
    return canvas


def bat(lift):
    """`lift` says how high the tips of the wings are."""
    canvas = Canvas(SIDE)
    for side in (-1, 1):
        def at(x, y):
            return 32 + side * x, y
        canvas.polygon([at(6, 30), at(18, 24 - lift), at(31, 20 - lift), at(28, 38 - lift), at(21, 33 - lift / 2),
                        at(16, 42 - lift / 2), at(8, 40)], '#6b4a9c')
        canvas.polygon([at(3, 24), at(10, 24), at(8, 12)], '#8a63c4')
    canvas.circle(32, 33, 12, '#8a63c4')
    for x in (27, 37):
        canvas.circle(x, 31, 3.6, '#ffe066').circle(x, 31.5, 1.6, '#2a1740')
    canvas.polygon([(28, 38), (31, 38), (29.5, 43)], '#ffffff').polygon([(33, 38), (36, 38), (34.5, 43)], '#ffffff')
    return canvas


def side_by_side(*frames):
    """One picture with the frames beside each other."""
    whole = Canvas(sum(frame.w for frame in frames), frames[0].h)
    whole.dots = [dot for y in range(whole.h) for frame in frames for dot in frame.dots[y * frame.w:(y + 1) * frame.w]]
    return whole


def things():
    side_by_side(slime(0), slime(8)).save(ASSETS / 'slime.png')
    side_by_side(bat(10), bat(-10)).save(ASSETS / 'bat.png')

    key = Canvas(32)
    key.box(13.5, 12, 5, 19, '#e0a92e', round=1).box(18, 21, 6, 3.4, '#e0a92e').box(18, 27, 7, 3.4, '#e0a92e')
    key.circle(16, 8, 7.5, '#ffd84a').circle(16, 8, 3.2, (0, 0, 0, 0))
    key.fill(lambda x, y: 4.2 <= math.hypot(x - 16, y - 8) <= 5.4 and x < 15, '#fff2b0')
    hollow = [(0, 0, 0, 0) if math.hypot(i % 32 + .5 - 16, i // 32 + .5 - 8) < 3 else dot for i, dot in enumerate(key.dots)]
    key.dots = hollow
    key.save(ASSETS / 'key.png')

    heart = Canvas(32).circle(10, 12, 8, '#ff5470').circle(22, 12, 8, '#ff5470')
    heart.polygon([(3, 15), (29, 15), (16, 30)], '#ff5470').circle(9, 10, 2.6, '#ffc6d0').save(ASSETS / 'heart.png')

    crystal = Canvas(32).polygon([(16, 1), (25, 11), (21, 30), (11, 30), (7, 11)], '#46b7ff')
    crystal.polygon([(16, 1), (25, 11), (16, 14)], '#a9e2ff').polygon([(16, 14), (25, 11), (21, 30), (15, 30)], '#2c84d6')
    crystal.save(ASSETS / 'crystal.png')

    wand = Canvas(128)
    wand.line(74, 128, 60, 44, 15, '#5b3a22').line(71, 128, 58, 46, 6, '#8a5d38')
    wand.polygon([(48, 46), (60, 6), (74, 42), (64, 54)], '#46b7ff').polygon([(60, 6), (74, 42), (61, 44)], '#a9e2ff')
    wand.line(47, 47, 74, 43, 6, '#d9b04a')
    wand.box(56, 88, 36, 40, '#d99a72', round=14)
    for y in (92, 101, 110):
        wand.box(54, y, 30, 8, '#eeb48c', round=4)
    wand.save(ASSETS / 'wand.png')

    daylight = Canvas(SIDE)
    daylight.fill(lambda x, y: abs(x - 32) < 22 and (y > 24 or math.hypot(x - 32, y - 24) < 22), '#ffe9a0')
    daylight.fill(lambda x, y: abs(x - 32) < 15 and (y > 24 or math.hypot(x - 32, y - 24) < 15), '#fffbe6')
    daylight.save(ASSETS / 'daylight.png')

    glow = Canvas(16)
    glow.dots = [(255, 255, 255, round(255 * max(0, 1 - math.hypot(i % 16 - 7.5, i // 16 - 7.5) / 8))) for i in range(256)]
    glow.save(ASSETS / 'spark.png')


def sounds():
    tone(ASSETS / 'zap.wav', .28, lambda t: 1500 * math.exp(-t * 9) + 160, loud=.5, noise=.15, shape='square', fade=1.5)
    tone(ASSETS / 'empty.wav', .08, 140, loud=.5, shape='square')
    tone(ASSETS / 'hit.wav', .18, lambda t: 420 - 1300 * t, loud=.7, noise=.4)
    tone(ASSETS / 'splat.wav', .45, lambda t: 260 - 420 * t, loud=.7, noise=.7, fade=2)
    tone(ASSETS / 'ouch.wav', .4, lambda t: 200 - 220 * t, loud=.8, noise=.25, shape='square', fade=1.5)
    tone(ASSETS / 'grumble.wav', 1.1, lambda t: 58 + 8 * math.sin(t * 40), loud=.7, noise=.35)
    sound(ASSETS / 'take.wav', notes('E5:.5 A5', beat=.16), 16000)
    sound(ASSETS / 'fanfare.wav', notes('C5 E5 G5 C6:3', beat=.16), 16000)


walls()
things()
sounds()
