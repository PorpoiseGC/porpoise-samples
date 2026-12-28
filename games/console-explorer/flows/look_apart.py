ARGS = {'scene': 'apart'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('apart')
