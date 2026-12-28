"""The screens must look like the approved pictures."""
ARGS = {'still': '60', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('A'); gc.look('ready')
    gc.pull('L'); gc.look('after a flip')
    gc.tap('START'); gc.look('pause')
