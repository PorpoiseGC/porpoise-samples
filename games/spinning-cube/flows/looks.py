"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('cube')
    gc.lean(1, 0); gc.look('turned')
    gc.lean(0, 1); gc.look('tilted')
