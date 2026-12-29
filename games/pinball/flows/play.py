"""Launches a ball, plays with the flippers, and goes on until the game is over."""
LIMIT = 280
ARGS = {'seed': 5}


def flow(gc):
    def flip(times):
        for i in range(times):
            side = 'LR'[i % 2]
            gc.trigger(side, 1); gc.wait_frames(9); gc.trigger(side, 0); gc.wait_frames(16)

    def launch(updates):
        gc.hold('A'); gc.wait_frames(updates); gc.shot('spring'); gc.release('A')

    gc.wait_seconds(1); gc.step('The title'); gc.shot('title')
    gc.press('A'); gc.wait_seconds(1.2); gc.step('The table'); gc.shot('ready')
    gc.step('A launch'); launch(40); gc.wait_frames(25); gc.shot('launched'); gc.wait_frames(35); gc.shot('on-the-table')
    gc.step('Flippers'); gc.trigger('L', 1); gc.trigger('R', 1); gc.wait_frames(6); gc.shot('both-up')
    gc.trigger('L', 0); gc.trigger('R', 0); flip(20); gc.shot('later')
    gc.press('START'); gc.wait_frames(10); gc.shot('pause'); gc.press('A')
    gc.step('Until the last ball')
    for _ in range(12):     # nobody flips now, so every ball is lost soon
        gc.hold('A'); gc.wait_frames(50); gc.release('A')
        gc.wait_frames(300)
        if 'game over' in gc.text:
            break
    gc.wait_log('game over', 60); gc.wait_seconds(1); gc.step('Over'); gc.shot('over')
