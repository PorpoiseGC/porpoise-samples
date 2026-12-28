"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('looking for a network')
    gc.tap('D_RIGHT', 'A'); gc.look('another answer')
