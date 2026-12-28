"""The pointer, before it has chosen anything."""
ARGS = {'scene': 'shut'}


def flow(gc):
    gc.wait_mark('settled')
    gc.hold('Z')
    gc.play_for(.5)
    gc.match('pointer')
