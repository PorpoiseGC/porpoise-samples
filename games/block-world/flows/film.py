"""For the film on the sample's page: a look around, a walk, a hole and a small wall."""
LIMIT = 120
ARGS = {'seed': 3}


def flow(gc):
    def look(x, y, updates):
        gc.stick(x, y, 'C'); gc.frames_(updates); gc.stick(0, 0, 'C'); gc.frames_(10)

    gc.play_for(1); gc.press('A'); gc.wait_log('world ready', 90)
    gc.step('In the world'); gc.play_for(.8)
    look(.5, 0, 248)
    gc.step('Walking'); gc.hold('A'); gc.push(0, -1, 170); gc.release('A'); gc.frames_(30)
    gc.step('Building'); look(0, -.5, 24)
    for _ in range(7):
        gc.press('D_RIGHT')
    for _ in range(4):
        gc.trigger('L', 1); gc.frames_(6); gc.trigger('L', 0); look(.25, 0, 40)
    gc.step('Digging'); gc.trigger('R', 1); gc.frames_(25); gc.trigger('R', 0); gc.frames_(20)
    gc.step('A look at it'); gc.push(0, 1, 50); look(-.5, .1, 60); gc.play_for(1.5)
