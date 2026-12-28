"""Draws the lamp and makes the sounds of the web panel. Run it again after a change: python3 art.py"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, tone  # noqa: E402

ASSETS = HERE / 'assets'

# White, because the program gives it its colour.
Canvas(96).circle(48, 48, 46, '#ffffff').save(ASSETS / 'lamp.png')
Canvas(96).circle(34, 32, 10, '#ffffffb0').save(ASSETS / 'shine.png')

tone(ASSETS / 'arrived.wav', .35, lambda t: 740 if t < .1 else 1110, loud=.4)
tone(ASSETS / 'sent.wav', .25, lambda t: 880 if t < .08 else 660, loud=.35)
tone(ASSETS / 'step.wav', .04, 520, loud=.25)
