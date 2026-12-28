"""For the film on the sample's page: the intro, the lid, the parts, and what is behind the case."""
LIMIT = 90


def flow(gc):
    def turn(x, y, seconds):
        gc.stick(x, y, 'C')
        gc.play_for(seconds)
        gc.stick(0, 0, 'C')

    def squeeze(which, seconds):
        gc.trigger(which, 1)
        gc.play_for(seconds)
        gc.trigger(which, 0)

    gc.play_for(8)
    turn(.6, 0, 1.2)
    gc.press('A'); gc.play_for(2.5)
    gc.press('A'); gc.play_for(1.8)
    squeeze('R', 1.7)
    turn(.6, 0, 2.5)
    squeeze('L', 1.7)
    gc.press('X'); turn(-.6, .2, 2.5)
    gc.press('X'); gc.play_for(.5)
    gc.press('D_DOWN'); gc.play_for(.6)
    for _ in range(4):
        gc.press('D_DOWN'); gc.play_for(.5)
    gc.press('D_RIGHT'); gc.play_for(.6)
    gc.press('D_DOWN'); gc.play_for(.6)
    gc.press('Y'); turn(.6, 0, 2.5)
    gc.press('B'); gc.play_for(1)
