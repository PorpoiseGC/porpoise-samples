"""The screens must look like the approved pictures. The game holds still after each press, so they are the same in every run."""
ARGS = {'pause_after': '90', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('title')
    gc.tap('D_DOWN', 'A'); gc.match_screenshot('options')
    gc.tap('B', 'A'); gc.match_screenshot('play')
    gc.tilt_stick(1, 0); gc.match_screenshot('flown to the right')
    gc.tap('START'); gc.match_screenshot('pause')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.match_screenshot('stress')
