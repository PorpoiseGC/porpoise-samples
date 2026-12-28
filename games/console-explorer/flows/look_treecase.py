ARGS = {'scene': 'treecase'}


def flow(gc):
    gc.wait_mark('settled')
    gc.match('treecase')
