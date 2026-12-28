"""Launches a ball, plays with the flippers, and goes on until the game is over."""
LIMIT = 280
ARGS = {'seed': 5}


def flow(gc):
    def flip(times):
        for i in range(times):
            side = 'LR'[i % 2]
            gc.trigger(side, 1); gc.frames_(9); gc.trigger(side, 0); gc.frames_(16)

    def launch(updates):
        gc.hold('A'); gc.frames_(updates); gc.shot('spring'); gc.release('A')

    gc.play_for(1); gc.step('The title'); gc.shot('title')
    gc.press('A'); gc.play_for(1.2); gc.step('The table'); gc.shot('ready')
    gc.step('A launch'); launch(40); gc.frames_(25); gc.shot('launched'); gc.frames_(35); gc.shot('on-the-table')
    gc.step('Flippers'); gc.trigger('L', 1); gc.trigger('R', 1); gc.frames_(6); gc.shot('both-up')
    gc.trigger('L', 0); gc.trigger('R', 0); flip(20); gc.shot('later')
    gc.press('START'); gc.frames_(10); gc.shot('pause'); gc.press('A')
    gc.step('Until the last ball')
    for _ in range(12):     # nobody flips now, so every ball is lost soon
        gc.hold('A'); gc.frames_(50); gc.release('A')
        gc.frames_(300)
        if 'game over' in gc.text:
            break
    gc.wait_log('game over', 60); gc.play_for(1); gc.step('Over'); gc.shot('over')
