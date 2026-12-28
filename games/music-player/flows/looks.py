"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('card')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.look('long list')
    gc.tap('B', 'D_DOWN', 'D_DOWN', 'A'); gc.look('long names')
