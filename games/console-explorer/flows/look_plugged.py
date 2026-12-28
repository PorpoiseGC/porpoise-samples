ARGS = {'scene': 'plugged'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('plugged')
