ARGS = {'scene': 'shut'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('shut')
