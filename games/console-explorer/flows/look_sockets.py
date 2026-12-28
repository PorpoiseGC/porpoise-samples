ARGS = {'scene': 'sockets'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('sockets')
