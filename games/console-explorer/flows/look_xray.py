ARGS = {'scene': 'xray'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('xray')
