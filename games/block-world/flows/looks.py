"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '150', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('title')
    gc.tap('A'); gc.match_screenshot('making the world')
    gc.tilt_stick(1, 0); gc.match_screenshot('in the world')
    gc.tilt_stick(.5, 0, 'C'); gc.match_screenshot('turned')
    gc.tilt_stick(0, -1, 'C'); gc.pull_trigger('R'); gc.match_screenshot('a hole')
    gc.tap('START'); gc.match_screenshot('pause')
