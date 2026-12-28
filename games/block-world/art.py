"""Draws the blocks and makes the sounds of Block World: python3 art.py"""
import random
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from art import Canvas, notes, png, sound, tone  # noqa: E402

ASSETS = HERE / 'assets'
SMALL = 16      # squares along one side of a block
SIDE = 32       # dots: each square is two dots wide, so that it stays crisp when it is near


def tile(name, square):
    """`square(x, y)` gives the red, green and blue of each of the 16 x 16 squares."""
    dots = [(*square(i % SIDE // 2, i // SIDE // 2), 255) for i in range(SIDE * SIDE)]
    png(ASSETS / f'{name}.png', SIDE, SIDE, dots)


def rough(colour, spread, seed):
    """One colour that is a little lighter or darker in each square."""
    dice = random.Random(seed)
    shades = [dice.choice((-1, -.5, 0, 0, .5, 1)) * spread for _ in range(SMALL * SMALL)]
    return lambda x, y: tuple(max(0, min(255, round(part + shades[y * SMALL + x]))) for part in colour)


def blocks():
    grass, dirt = rough((104, 176, 72), 14, 1), rough((139, 100, 66), 14, 2)
    dice = random.Random(3)
    depth = [dice.randint(3, 5) for _ in range(SMALL)]
    tile('grass_top', grass)
    tile('dirt', dirt)
    tile('grass_side', lambda x, y: grass(x, y) if y < depth[x] else dirt(x, y))
    tile('sand', rough((226, 208, 146), 9, 4))

    stone = rough((132, 136, 144), 10, 5)
    cracks = {(2, 4), (3, 4), (4, 5), (9, 2), (10, 2), (11, 3), (6, 10), (7, 10), (8, 11), (12, 12), (13, 12), (2, 13)}
    tile('stone', lambda x, y: (96, 100, 110) if (x, y) in cracks else stone(x, y))

    bark = rough((112, 82, 52), 8, 6)
    tile('wood_side', lambda x, y: tuple(v - 26 for v in bark(x, y)) if x % 4 == (y // 6) % 2 else bark(x, y))
    ring = rough((178, 142, 92), 6, 7)

    def rings(x, y):
        far = max(abs(x - 7.5), abs(y - 7.5))
        if far > 7:
            return bark(x, y)
        return tuple(v - 30 for v in ring(x, y)) if int(far) % 3 == 1 else ring(x, y)

    tile('wood_top', rings)
    leaf = rough((62, 128, 58), 24, 8)
    tile('leaves', leaf)

    plank = rough((188, 148, 94), 7, 9)
    tile('planks', lambda x, y: (134, 100, 60) if y % 4 == 3 or (x == (4 if y // 4 % 2 else 11)) else plank(x, y))

    def brick(x, y):
        gap = y % 4 == 3 or (x + (4 if y // 4 % 2 else 0)) % 8 == 7
        return (196, 186, 176) if gap else rough((172, 78, 62), 12, 10)(x, y)

    tile('bricks', brick)


def sounds():
    tone(ASSETS / 'dig.wav', .16, lambda t: 170 - 500 * t, loud=.8, noise=.75, fade=2)
    tone(ASSETS / 'put.wav', .12, lambda t: 260 - 900 * t, loud=.8, noise=.25, fade=1.5)
    tone(ASSETS / 'thud.wav', .14, lambda t: 90 - 200 * t, loud=.7, noise=.4, fade=2)
    tone(ASSETS / 'pick.wav', .05, 880, loud=.35, shape='triangle')
    sound(ASSETS / 'ready.wav', notes('C5:.5 G5', beat=.2), 16000)


def logo():
    """A block of grass, seen from a corner."""
    canvas = Canvas(96)
    top, left, right = [(48, 4), (90, 26), (48, 48), (6, 26)], [(6, 26), (48, 48), (48, 92), (6, 70)], [(48, 48), (90, 26), (90, 70), (48, 92)]
    canvas.polygon(left, '#7a5638').polygon(right, '#9a7048').polygon(top, '#6db84c')
    canvas.polygon([(6, 26), (48, 48), (48, 58), (6, 36)], '#4f8a38').polygon([(48, 48), (90, 26), (90, 36), (48, 58)], '#5fa344')
    canvas.save(ASSETS / 'logo.png')


blocks()
sounds()
logo()
