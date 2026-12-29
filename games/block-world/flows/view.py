"""For `porpoise perf block-world --flow view`: walks over the hills, looks around, digs and builds."""
ARGS = {'seed': 3}


def flow(gc):
    gc.wait_seconds(.3); gc.press('A'); gc.wait_log('world ready', 90)
    gc.stick(.5, 0, 'C'); gc.push_stick(0, -1, 300)
    gc.stick(0, -1, 'C'); gc.wait_frames(14); gc.stick(0, 0, 'C')
    gc.trigger('R', 1); gc.wait_frames(60); gc.trigger('R', 0)
