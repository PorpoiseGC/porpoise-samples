"""The screens must look like the approved pictures."""
ARGS = {'still': '60', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('A'); gc.look('start')
    gc.lean(0, -1); gc.look('walked')
    gc.tap('D_RIGHT', 'A'); gc.look('turned, with a shot')
    gc.tap('START'); gc.look('pause')
