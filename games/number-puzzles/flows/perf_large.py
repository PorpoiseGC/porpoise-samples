"""The largest board with a few crosses, for `porpoise perf`. It is short, because the recording has to end after it."""


def flow(gc):
    gc.press('D_UP')
    gc.press('D_UP')
    gc.press('A')
    gc.press('A')
    gc.hold('B')
    for _ in range(9):
        gc.press('D_RIGHT', hold=2)
    gc.release('B')
