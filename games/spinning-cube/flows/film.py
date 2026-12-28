"""For the film on the sample's page: the cube by itself, and then turned and tilted."""


def flow(gc):
    gc.play_for(2.5)
    gc.stick(1, 0); gc.play_for(1.5); gc.stick(0, 0); gc.play_for(.7)
    gc.stick(0, 1); gc.play_for(1.5); gc.stick(0, 0); gc.play_for(.7)
    gc.stick(-.7, -.7); gc.play_for(2); gc.stick(0, 0); gc.play_for(2)
