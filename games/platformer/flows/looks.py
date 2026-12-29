"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '60', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('title')
    gc.tap('A'); gc.match_screenshot('start')
    gc.tilt_stick(1, 0); gc.match_screenshot('walked')
    gc.tap('START'); gc.match_screenshot('pause')
