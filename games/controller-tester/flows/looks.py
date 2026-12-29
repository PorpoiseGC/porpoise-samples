"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('start')
    gc.tap('A', 'X', 'D_UP'); gc.tilt_stick(1, 0); gc.pull_trigger('L'); gc.match_screenshot('some work')
    gc.tilt_stick(0, 1, 'C'); gc.match_screenshot('more work')
