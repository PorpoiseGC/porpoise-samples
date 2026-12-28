ARGS = {'scene': 'board'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('board')
