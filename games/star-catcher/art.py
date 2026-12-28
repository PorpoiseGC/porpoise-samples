import sys; from pathlib import Path
here = Path(__file__).parent; sys.path.insert(0, str(here.parents[1] / 'tool')); from art import *
a = here / 'assets'
Canvas(48).polygon([(24, 2), (44, 44), (24, 35), (4, 44)], '#7fe3ff').polygon([(24, 2), (24, 35), (4, 44)], '#4aa8d8').circle(24, 24, 4.5, '#10203a').save(a / 'ship.png')
Canvas(32).star(16, 17, 15, 6.5, 5, '#ffe066').star(16, 17, 8, 3.5, 5, '#fff6c9').save(a / 'star.png')
Canvas(36).polygon([(9, 3), (24, 1), (34, 12), (32, 26), (20, 35), (6, 31), (1, 17)], '#9a6a48').polygon([(9, 3), (24, 1), (28, 9), (13, 14), (1, 17)], '#b98a64').circle(22, 22, 4, '#6f4a30').circle(12, 23, 2.5, '#6f4a30').save(a / 'rock.png')
Canvas(28).circle(8.5, 9.5, 7, '#ff5c7a').circle(19.5, 9.5, 7, '#ff5c7a').polygon([(2.4, 13), (25.6, 13), (14, 26)], '#ff5c7a').circle(8, 8, 2.2, '#ffc2ce').save(a / 'heart.png')
tone(a / 'coin.wav', .25, lambda t: 990 if t < .07 else 1480); tone(a / 'crash.wav', .5, lambda t: 220 - 300 * t, noise=.6, fade=2)
