"""Plays Comet Courier from boot to a saved best score. The same file tests every version, so it reads only the printed lines."""
LIMIT = 400          # a quiet Mac needs about 30 seconds; a busy one can stall Dolphin for 20 at a time
PATIENCE = 12        # seconds to wait for one line


def flow(gc):
    said = lambda text: gc.wait_log(r'COMET ' + text, PATIENCE)

    def tap(button, line):
        """Holds the button until the game answers, so that a slow run loses no press."""
        gc.hold(button)
        match = said(line)
        gc.release(button); gc.wait(.25)      # long enough for a slow run to see the release
        return match

    def x_position(skip):
        """The ship's x, after passing over lines that may be old."""
        for _ in range(skip): said('pos ')
        return float(said(r'pos (-?[\d.]+) (-?[\d.]+)')[1])

    gc.step('It starts on the title screen'); said('scene boot'); said('scene title')
    gc.wait(.5); gc.shot('title'); gc.expect(gc.colors() > 20, 'the title screen is not blank')

    gc.step('Options change and are saved')
    tap('D_DOWN', 'menu 1'); tap('A', 'scene options'); gc.shot('options')
    tap('A', 'option music 0'); tap('A', 'option music 1')
    tap('B', 'save ok'); said('scene title')

    gc.step('Play loads in the background')
    tap('D_UP', 'menu 0'); tap('A', 'scene loading')
    loaded = said(r'backdrop ok (\d+) (\d+)'); gc.expect(int(loaded[2]) >= 1, 'pictures kept coming while it loaded')      # Dolphin's SD card is nearly instant
    said('scene play'); gc.hold('L'); gc.shot('play')                    # L keeps drifting rocks from hurting the ship

    gc.step('The stick moves the ship')
    first = x_position(0); gc.stick(1, 0)
    later = next((x for x in (x_position(0) for _ in range(12)) if x > first + 1), first); gc.stick(0, 0)
    gc.expect(later > first + 1, f'x stayed near {first}')

    gc.step('Pause freezes the game')
    tap('START', 'paused'); gc.wait(.4); gc.shot('pause'); tap('A', 'resumed')

    gc.step('A hit costs a life'); tap('Y', 'hit 2'); gc.shot('hit')
    gc.step('Ten crystals win')
    for n in range(1, 11): tap('Z', rf'crystal {n} \d+')
    gc.release('L'); score = int(said(r'result won (\d+)')[1]); gc.expect(1000 <= score <= 1600, f'score {score}')
    said('save ok'); said('scene results'); gc.wait(.8); gc.shot('results')

    gc.step('The best score comes back from the card')
    tap('A', 'scene title')
    for row in (1, 2, 3): tap('D_DOWN', f'menu {row}')
    best = int(tap('A', r'best (\d+)')[1]); gc.expect(best == score, f'best is {best}, not {score}'); gc.shot('title with best')

    gc.step('Three hits lose')
    for row in (2, 1, 0): tap('D_UP', f'menu {row}')
    tap('A', 'scene play'); gc.hold('L')
    for lives in (2, 1, 0):
        tap('Y', f'hit {lives}')
        if lives: [said('pos ') for _ in range(5)]                       # half a second each: the blinking is over
    gc.release('L'); said('result lost'); said('scene results'); gc.shot('lost'); tap('A', 'scene title')

    gc.step('The stress scene draws a crowd')
    for row in (1, 2): tap('D_DOWN', f'menu {row}')
    tap('A', 'scene stress'); said('stress 100 200'); tap('A', 'stress 100 300'); tap('X', 'stress 150 300'); gc.shot('stress')
    tap('B', 'scene title')

    gc.step('Nothing went wrong unseen')
    gc.expect('Lua Error' not in gc.text, 'a script failed while the game went on')
