"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '60', 'seed': '1'}


def flow(gc):
    def walk(stretches):
        for _ in range(stretches):
            gc.tilt_stick(0, -1)

    gc.match_screenshot('title')
    gc.tap('A'); gc.match_screenshot('start')
    gc.tilt_stick(0, -1); gc.match_screenshot('walked')
    gc.tap('D_RIGHT', 'A'); gc.match_screenshot('turned, with a shot')
    gc.tap('START'); gc.match_screenshot('pause')
    gc.tap('A', 'D_LEFT'); walk(3)
    gc.tap('D_RIGHT'); walk(3); gc.match_screenshot('the map of two halls')
