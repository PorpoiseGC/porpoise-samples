"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('card')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.match_screenshot('long list')
    gc.tap('B', 'D_DOWN', 'D_DOWN', 'A'); gc.match_screenshot('long names')
