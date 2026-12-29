"""For the film on the sample's page: the cube by itself, and then turned and tilted."""


def flow(gc):
    gc.wait_seconds(2.5)
    gc.stick(1, 0); gc.wait_seconds(1.5); gc.stick(0, 0); gc.wait_seconds(.7)
    gc.stick(0, 1); gc.wait_seconds(1.5); gc.stick(0, 0); gc.wait_seconds(.7)
    gc.stick(-.7, -.7); gc.wait_seconds(2); gc.stick(0, 0); gc.wait_seconds(2)
