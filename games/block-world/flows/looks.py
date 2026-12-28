"""The screens must look like the approved pictures."""
ARGS = {'still': '150', 'seed': '1'}


def flow(gc):
    gc.look('title')
    gc.tap('A'); gc.look('making the world')
    gc.lean(1, 0); gc.look('in the world')
    gc.lean(.5, 0, 'C'); gc.look('turned')
    gc.lean(0, -1, 'C'); gc.pull('R'); gc.look('a hole')
    gc.tap('START'); gc.look('pause')
