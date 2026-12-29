"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '90', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('title')
    gc.tap('A'); gc.match_screenshot('play')
    gc.tilt_stick(1, 0); gc.match_screenshot('flown to the right')
    gc.tilt_stick(-1, 0); gc.match_screenshot('later')
