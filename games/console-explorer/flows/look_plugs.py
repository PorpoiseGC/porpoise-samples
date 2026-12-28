ARGS = {'scene': 'plugs'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('plugs')
