"""For `kit perf pinball --flow view --frames 800`: the ball among the bumpers, with the flippers moving."""
ARGS = {'seed': 5}


def flow(gc):
    gc.play_for(.3); gc.press('A'); gc.play_for(.8)
    gc.hold('A'); gc.frames_(50); gc.release('A')
    for i in range(20):
        gc.trigger('LR'[i % 2], 1); gc.frames_(9); gc.trigger('LR'[i % 2], 0); gc.frames_(16)
