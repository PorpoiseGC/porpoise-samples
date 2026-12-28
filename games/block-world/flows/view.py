"""For `kit perf block-world --flow view --frames 1100`: walks over the hills, looks around, digs and builds."""
ARGS = {'seed': 3}


def flow(gc):
    gc.play_for(.3); gc.press('A'); gc.wait_log('world ready', 90)
    gc.stick(.5, 0, 'C'); gc.push(0, -1, 300)
    gc.stick(0, -1, 'C'); gc.frames_(14); gc.stick(0, 0, 'C')
    gc.trigger('R', 1); gc.frames_(60); gc.trigger('R', 0)
