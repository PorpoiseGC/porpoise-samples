"""The screens must look like the approved pictures."""
ARGS = {'still': '60', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('A'); gc.look('start')
    gc.lean(1, 0); gc.look('walked')
    gc.tap('START'); gc.look('pause')
