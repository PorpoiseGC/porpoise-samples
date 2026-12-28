ARGS = {'scene': 'half'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('half')
