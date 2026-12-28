"""The screens must look like the approved pictures."""
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('list')
    gc.tap('A'); gc.look('how to play')
    gc.tap('A'); gc.look('empty board')
    gc.tap('D_RIGHT', 'A', 'D_DOWN', 'A', 'D_RIGHT', 'B'); gc.look('some squares')
    gc.tap('D_UP', 'A', 'D_LEFT'); gc.look('a wrong row')
    gc.tap('START'); gc.look('pause')
