"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('looking for a network')
    gc.tap('D_RIGHT', 'A'); gc.match_screenshot('another answer')
