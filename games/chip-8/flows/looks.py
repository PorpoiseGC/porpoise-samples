"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('programs')
    gc.tap('D_UP', 'D_UP'); gc.match_screenshot('further down')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.match_screenshot('catch')
    gc.tap('START'); gc.match_screenshot('pause')
