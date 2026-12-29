"""For `porpoise perf --flow view`: the start of the game, with a creature and a shot in the picture."""


def flow(gc):
    gc.wait_seconds(.5); gc.press('A'); gc.wait_seconds(1)
    gc.push_stick(0, -1, 200); gc.press('D_RIGHT'); gc.push_stick(0, -1, 40); gc.press('D_LEFT'); gc.push_stick(0, -1, 100); gc.press('D_RIGHT')
    for _ in range(4):
        gc.press('A'); gc.wait_frames(15)
