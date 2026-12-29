"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('list')
    gc.tap('A'); gc.match_screenshot('how to play')
    gc.tap('A'); gc.match_screenshot('empty board')
    gc.tap('D_RIGHT', 'A', 'D_DOWN', 'A', 'D_RIGHT', 'B'); gc.match_screenshot('some squares')
    gc.tap('D_UP', 'A', 'D_LEFT'); gc.match_screenshot('a wrong row')
    gc.tap('START'); gc.match_screenshot('pause')
