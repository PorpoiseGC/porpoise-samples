"""Draws the pictures and makes the sounds of the platformer: python3 art.py"""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, mix, notes, sound, tone

ASSETS = HERE / 'assets'
SKIN, SHIRT, TROUSERS, BOOTS, HAIR = '#ffd2a0', '#ff6a5c', '#3a5bb8', '#4a2f22', '#7a4426'


def figure(canvas, left, front_foot, back_foot, lift):
    """One frame of the hero, who looks to the right. The feet are measured from the middle, and `lift` raises the body."""
    middle = left + 16
    top = 2 - lift
    canvas.line(middle, 27, middle + back_foot, 37, 6, '#2c468f').box(middle + back_foot - 3, 35, 8, 5, BOOTS, round=2)
    canvas.line(middle, 27, middle + front_foot, 37, 6, TROUSERS).box(middle + front_foot - 3, 35, 8, 5, BOOTS, round=2)
    canvas.box(middle - 7, top + 15, 14, 14, SHIRT, round=4)
    canvas.line(middle, top + 19, middle - front_foot * .8, top + 25, 4, '#d94f44')
    canvas.circle(middle, top + 9, 8.5, SKIN)
    canvas.polygon([(middle - 9, top + 8), (middle - 7, top), (middle + 2, top - 1), (middle + 8, top + 3), (middle + 2, top + 5), (middle - 4, top + 6), (middle - 6, top + 11)], HAIR)
    canvas.circle(middle + 4.5, top + 9.5, 1.6, '#22222e')


def hero():
    """Two walking frames beside each other: feet together, and feet apart."""
    canvas = Canvas(64, 40)
    figure(canvas, 0, 2, -2, 0)
    figure(canvas, 32, 8, -8, 1)
    canvas.save(ASSETS / 'hero.png')


def ground():
    earth = Canvas(32).box(0, 0, 32, 32, '#8a5a3c')
    for x, y, r in ((7, 8, 2.5), (22, 14, 3), (12, 24, 2), (27, 27, 2)):
        earth.circle(x, y, r, '#744a30')
    earth.save(ASSETS / 'soil.png')
    blades = [(x, 9 if x % 8 else 14) for x in range(0, 33, 4)]
    earth.box(0, 0, 32, 8, '#5fc45a').polygon([(0, 0), *blades, (32, 0)], '#5fc45a').box(0, 0, 32, 3, '#8be07a')
    earth.save(ASSETS / 'grass.png')


def bricks():
    wall = Canvas(32).box(0, 0, 32, 32, '#6b4034')
    for x, y, w in ((1, 1, 14), (17, 1, 14), (0, 12, 7), (9, 12, 14), (25, 12, 7), (1, 23, 14), (17, 23, 14)):
        wall.box(x, y, w, 8.5, '#c9785a').box(x, y, w, 2, '#e09a78')
    wall.save(ASSETS / 'brick.png')


def things():
    Canvas(24).circle(12, 12, 11, '#e0a020').circle(12, 12, 8.5, '#ffd84a').box(10.5, 6, 3, 12, '#e0a020').save(ASSETS / 'coin_disc.png')
    spikes = Canvas(32)
    for x in (0, 11, 22):
        spikes.polygon([(x, 32), (x + 5, 10), (x + 10, 32)], '#c8d0dc').polygon([(x + 5, 10), (x + 10, 32), (x + 6, 32)], '#8b94a6')
    spikes.save(ASSETS / 'spikes.png')
    Canvas(28).circle(8.5, 9.5, 7, '#ff5c7a').circle(19.5, 9.5, 7, '#ff5c7a').polygon([(2.4, 13), (25.6, 13), (14, 26)], '#ff5c7a').save(ASSETS / 'heart.png')
    for name, colour in (('flag_down', '#9aa4b8'), ('flag_up', '#5fc45a'), ('goal', '#ffd84a')):
        flag = Canvas(32, 64).box(5, 2, 4, 62, '#e8ecf4', round=2).polygon([(9, 5), (31, 14), (9, 24)], colour)
        flag.save(ASSETS / f'{name}.png')
    Canvas(256, 120).circle(98, 130, 95, '#7cc4b0').circle(180, 140, 75, '#6cb8a4').save(ASSETS / 'hill.png')
    Canvas(96, 40).circle(26, 26, 13, '#f4faff').circle(48, 18, 17, '#f4faff').circle(70, 26, 13, '#f4faff').box(26, 24, 44, 15, '#f4faff').save(ASSETS / 'cloud.png')


def sounds():
    tone(ASSETS / 'jump.wav', .18, lambda t: 320 + 2200 * t, loud=.35, shape='square')
    tone(ASSETS / 'ding.wav', .25, lambda t: 990 if t < .07 else 1480, loud=.4)
    tone(ASSETS / 'ouch.wav', .4, lambda t: 300 - 450 * t, noise=.4, fade=2)
    tone(ASSETS / 'check.wav', .3, lambda t: 660 if t < .1 else 880, loud=.4)
    sound(ASSETS / 'win.wav', notes('C5 E5 G5 C6:3', beat=.13, loud=.5), 16000)
    melody = notes('C5 - E5 G5 A5 G5 E5 - D5 - F5 A5 G5:2 E5 - C5 - E5 G5 A5 G5 C6 - B5 G5 A5 F5 E5 D5 C5 -', beat=.18, loud=.22)
    bass = notes('C3:2 G3:2 A3:2 E3:2 D3:2 A3:2 G3:2 C3:2 C3:2 G3:2 A3:2 E3:2 G3:2 F3:2 G3:2 C3:2', beat=.18, loud=.3)
    sound(ASSETS / 'tune.wav', mix(melody, bass), 16000)


hero()
ground()
bricks()
things()
sounds()
