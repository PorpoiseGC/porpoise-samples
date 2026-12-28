"""Makes the sounds of the card manager. Run it again after a change: porpoise run art.py"""
from pathlib import Path

HERE = Path(__file__).resolve().parent
from art import tone

ASSETS = HERE / 'assets'

tone(ASSETS / 'step.wav', .04, 520, loud=.25)
tone(ASSETS / 'choose.wav', .1, lambda t: 520 if t < .04 else 780, loud=.35)
tone(ASSETS / 'good.wav', .4, lambda t: 660 if t < .12 else 990, loud=.4)
tone(ASSETS / 'bad.wav', .4, lambda t: 240 if t < .15 else 170, loud=.5, shape='square')
