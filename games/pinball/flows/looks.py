"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '60', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('title')
    gc.tap('A'); gc.match_screenshot('ready')
    gc.pull_trigger('L'); gc.match_screenshot('after a flip')
    gc.tap('START'); gc.match_screenshot('pause')
