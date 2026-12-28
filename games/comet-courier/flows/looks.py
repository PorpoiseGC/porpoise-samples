"""The screens must look like the approved pictures. The game holds still after each press, so they are the same in every run."""
ARGS = {'still': '90', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('D_DOWN', 'A'); gc.look('options')
    gc.tap('B', 'A'); gc.look('play')
    gc.lean(1, 0); gc.look('flown to the right')
    gc.tap('START'); gc.look('pause')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.look('stress')
