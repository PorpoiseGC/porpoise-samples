"""Draws the small pictures of the music player: python3 art.py. The songs come from make_card.py."""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas

ASSETS = HERE / 'assets'
Canvas(24).box(2, 5, 9, 6, '#d9a441', round=2).box(2, 7, 20, 13, '#ffc85a', round=2).save(ASSETS / 'folder.png')
Canvas(24).box(9, 3, 2.5, 15, '#7fe3ff').polygon([(9, 3), (20, 6), (20, 11), (9, 8)], '#7fe3ff').circle(7.5, 18, 4, '#7fe3ff').save(ASSETS / 'note.png')
Canvas(16, 10).polygon([(1, 1), (15, 1), (8, 9)], '#8c94aa').save(ASSETS / 'more.png')
Canvas(20).circle(10, 10, 9, '#fff6c9').circle(10, 10, 5, '#ffe066').save(ASSETS / 'knob.png')
