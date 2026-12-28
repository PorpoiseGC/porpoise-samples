ARGS = {'scene': 'open'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('open')
