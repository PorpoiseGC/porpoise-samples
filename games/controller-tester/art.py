"""Draws the pictures and makes the sounds of the controller tester. Run it again after a change: python3 art.py"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, tone  # noqa: E402

ASSETS = HERE / 'assets'
WHITE = '#ffffff'

# White, because the program gives them their colour.
Canvas(36).circle(18, 18, 17, WHITE).save(ASSETS / 'disc.png')
Canvas(64).fill(lambda x, y: 28 ** 2 <= (x - 32) ** 2 + (y - 32) ** 2 <= 31 ** 2, WHITE).save(ASSETS / 'ring.png')

tone(ASSETS / 'click.wav', .08, 700, loud=.4)
tone(ASSETS / 'complete.wav', .6, lambda t: 660 if t < .15 else 880 if t < .3 else 1320, loud=.5)
