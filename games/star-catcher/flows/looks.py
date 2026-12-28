"""The screens must look like the approved pictures."""
ARGS = {'still': '90', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('A'); gc.look('play')
    gc.lean(1, 0); gc.look('flown to the right')
    gc.lean(-1, 0); gc.look('later')
