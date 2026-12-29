"""Plays the whole level: gets hurt once, pauses once, then runs to the golden flag."""
import re
from pathlib import Path

LIMIT = 200
SIDE = 32
HALF_HEIGHT = 18
REST = 4              # places between two presses, so that the game sees A come up
LOOK_AHEAD = 34      # pixels; a press needs a few updates to arrive
LEVEL = (Path(__file__).parent.parent / 'assets/level.txt').read_text().split('\n')


def square(x, y):
    """The letter in the level, or a space outside it."""
    return LEVEL[y][x] if 0 <= y < len(LEVEL) and 0 <= x < len(LEVEL[y]) else ' '


def must_jump(x, y):
    """The ground ends here, or something is in the way. The numbers are squares."""
    return square(x, y + 1) not in '#=' or square(x, y) in '#=^'


def newest_place(gc):
    """Where the hero is now, or None when they won or got hurt. Older lines are passed over, because taking a picture can hold the script up for a moment."""
    line = re.compile(r'at (-?\d+) (-?\d+)|won|hurt, \d left')
    found = gc.wait_log(line.pattern, 20)
    while found[1] and (newer := line.search(gc.text, gc.pos)):
        found, gc.pos = newer, newer.end()
    return (int(found[1]), int(found[2])) if found[1] else None


def run(gc, pictures, careful=True):
    """Holds the stick to the right and jumps where the level asks for it, until the hero wins or gets hurt. `pictures` are places where one is taken, once."""
    last_y = 0
    holds, rests = False, REST
    gc.stick(1, 0)
    while place := newest_place(gc):
        x, y = place
        for where in [where for where in pictures if where < x < where + 200]:
            gc.shot(pictures.pop(where))
        falls, last_y = y > last_y, y
        ahead, row = (x + LOOK_AHEAD) // SIDE, (y + HALF_HEIGHT - 1) // SIDE
        stands = (y + HALF_HEIGHT) % SIDE == 0
        if stands and (must_jump(ahead, row) if careful else square(ahead, row) == '#'):
            if rests >= REST:
                gc.hold('A')
                holds = True
        elif holds and (falls or stands):
            gc.release('A')
            holds, rests = False, 0
        rests += 1
    gc.stick(0, 0)
    gc.release('A')


def won(gc):
    return re.search(r'^won', gc.text, re.M)


def flow(gc):
    gc.step('The title'); gc.wait_seconds(1); gc.shot('title')

    gc.step('Falling into a pit hurts'); gc.press('A'); gc.wait_seconds(.5); gc.shot('start')
    run(gc, {}, careful=False); gc.wait_seconds(.3); gc.shot('hurt')
    gc.wait_seconds(1)

    gc.step('Pause'); gc.press('START'); gc.wait_seconds(.3); gc.shot('pause')
    gc.press('A'); gc.wait_seconds(.3)

    gc.step('The whole level')
    pictures = {900: 'on the step', 1750: 'at the flag', 2100: 'over the pit', 3000: 'near the end'}
    run(gc, pictures)
    if not won(gc):         # on a busy Mac a press can come too late, and there is one more heart for that
        gc.wait_seconds(1.5)
        run(gc, pictures)
    gc.wait_seconds(1); gc.shot('won')
    gc.expect(won(gc), 'the hero reached the golden flag')
    gc.expect(re.search(r'^flag', gc.text, re.M), 'the flag was touched')

    gc.step('The best time stays'); gc.press('A'); gc.wait_seconds(1); gc.shot('title with best time')
