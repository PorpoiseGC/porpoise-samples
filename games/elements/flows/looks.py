"""The screens must look like the approved pictures."""
ARGS = {'still': '30'}


def flow(gc):
    gc.look('buttons')
    gc.tap('D_LEFT', 'A', 'D_DOWN', 'A', 'D_UP', 'A'); gc.look('the door is open')
    gc.tap('R', 'A', 'D_DOWN', 'D_RIGHT', 'D_RIGHT', 'D_RIGHT', 'D_DOWN', 'A'); gc.look('values')
    gc.tap('R'); gc.look('layout')
    gc.tap('R'); gc.look('an empty list')
    gc.tap(*['A'] * 9); gc.tap(*['D_UP'] * 3); gc.look('a long list')
