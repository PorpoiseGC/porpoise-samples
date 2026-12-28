ARGS = {'scene': 'tree'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('tree')
