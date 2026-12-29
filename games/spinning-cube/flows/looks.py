"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('cube')
    gc.tilt_stick(1, 0); gc.match_screenshot('turned')
    gc.tilt_stick(0, 1); gc.match_screenshot('tilted')
