"""Makes a world, walks, digs, builds and jumps."""
LIMIT = 280
ARGS = {'seed': 3}


def flow(gc):
    gc.wait_seconds(1); gc.step('The title'); gc.shot('title')
    gc.press('A'); gc.wait_frames(100); gc.step('Making the world'); gc.shot('making')
    gc.wait_log('world ready', 90); gc.wait_seconds(.5); gc.step('In the world'); gc.shot('start')

    gc.step('Looking around')
    gc.stick(1, 0, 'C'); gc.wait_frames(38); gc.stick(0, 0, 'C'); gc.shot('to-the-right')
    gc.stick(1, 0, 'C'); gc.wait_frames(76); gc.stick(0, 0, 'C'); gc.shot('behind')

    gc.step('Walking'); gc.push_stick(0, -1, 100); gc.shot('walked')

    gc.step('Digging')
    gc.stick(0, -1, 'C'); gc.wait_frames(14); gc.stick(0, 0, 'C'); gc.wait_frames(4); gc.shot('target')
    gc.trigger('R', 1); gc.wait_frames(50); gc.trigger('R', 0); gc.wait_frames(10); gc.shot('hole')

    gc.step('Building')
    gc.stick(1, 0, 'C'); gc.wait_frames(38); gc.stick(0, 0, 'C')
    for _ in range(7):
        gc.press('D_RIGHT')
    for _ in range(3):
        gc.trigger('L', 1); gc.wait_frames(6); gc.trigger('L', 0); gc.stick(.25, 0, 'C'); gc.wait_frames(40); gc.stick(0, 0, 'C')
    gc.shot('wall')

    gc.step('Jumping')
    gc.hold('A'); gc.push_stick(0, -1, 60); gc.release('A'); gc.shot('jumped')
    gc.press('START'); gc.wait_seconds(1); gc.step('Pause'); gc.shot('pause')
