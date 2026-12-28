ARGS = {'scene': 'chosen'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('chosen')
