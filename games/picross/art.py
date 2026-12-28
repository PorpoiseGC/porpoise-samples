"""Draws the memory card icon and makes the sounds of Picross. Run it again after a change: python3 art.py"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, tone  # noqa: E402

ASSETS = HERE / 'assets'
HEART = ('.#.#.', '#####', '#####', '.###.', '..#..')

icon = Canvas(32).box(0, 0, 32, 32, '#181c30', round=4)
for row, line in enumerate(HEART):
    for column, square in enumerate(line):
        colour = '#ffe066' if square == '#' else '#2e3454'
        icon.box(3.5 + column * 5, 3.5 + row * 5, 4, 4, colour)
icon.save(ASSETS / 'icon.png')      # icon.png is what the console shows for the save

tone(ASSETS / 'fill.wav', .07, 620, loud=.35)
tone(ASSETS / 'cross.wav', .07, 340, loud=.3)
tone(ASSETS / 'step.wav', .03, 500, loud=.15)
tone(ASSETS / 'solved.wav', .9, lambda t: 523 if t < .15 else 659 if t < .3 else 784 if t < .45 else 1047, loud=.5)
