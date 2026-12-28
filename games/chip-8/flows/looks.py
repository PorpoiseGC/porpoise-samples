"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('programs')
    gc.tap('D_UP', 'D_UP'); gc.look('further down')
    gc.tap('D_DOWN', 'D_DOWN', 'A'); gc.look('catch')
    gc.tap('START'); gc.look('pause')
