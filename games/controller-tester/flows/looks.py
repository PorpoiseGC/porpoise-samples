"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('start')
    gc.tap('A', 'X', 'D_UP'); gc.lean(1, 0); gc.pull('L'); gc.look('some work')
    gc.lean(0, 1, 'C'); gc.look('more work')
