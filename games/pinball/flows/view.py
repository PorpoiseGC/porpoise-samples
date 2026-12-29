"""For `porpoise perf pinball --flow view`: the ball among the bumpers, with the flippers moving."""
ARGS = {'seed': 5}


def flow(gc):
    gc.wait_seconds(.3); gc.press('A'); gc.wait_seconds(.8)
    gc.hold('A'); gc.wait_frames(50); gc.release('A')
    for i in range(20):
        gc.trigger('LR'[i % 2], 1); gc.wait_frames(9); gc.trigger('LR'[i % 2], 0); gc.wait_frames(16)
