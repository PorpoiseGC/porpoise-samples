"""Three controllers at once: pushes, presses and pulls on each, and then everything on port 1."""
DOLPHIN = {'SIDevice1': '6', 'SIDevice2': '6'}     # a second and a third normal controller
ROUND = ('A', 'B', 'X', 'Y', 'START', 'Z', 'L', 'R', 'D_UP', 'D_DOWN', 'D_LEFT', 'D_RIGHT')


def flow(gc):
    gc.wait_seconds(1)
    gc.step('Three controllers, and nothing in port 4')
    gc.shot('start')

    gc.step('Each controller does something else')
    gc.hold('X')
    gc.stick(1, 0)
    gc.trigger('L', .5)
    gc.player(2).hold('A')
    gc.player(2).stick(0, 1)
    gc.player(3).hold('D_LEFT')
    gc.player(3).stick(-.7, -.7, 'C')
    gc.wait_frames(20)
    gc.shot('three at once')

    gc.step('Let go: what worked stays green')
    gc.release('X')
    gc.stick(0, 0)
    gc.trigger('L', 0)
    gc.player(2).release('A')
    gc.player(2).stick(0, 0)
    gc.wait_frames(20)
    gc.shot('let go')

    gc.step('Everything on port 1')
    for button in ROUND:
        gc.press(button)
    for which in ('MAIN', 'C'):
        for x, y in ((1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)):
            gc.stick(x, y, which)
            gc.wait_frames(8)
    for which in ('L', 'R'):
        gc.trigger(which, 1)
        gc.wait_frames(8)
        gc.trigger(which, 0)
        gc.wait_frames(8)
    gc.see('22 of 22')
    gc.shot('complete')

    gc.step('B and START begin again')
    gc.hold('B')
    gc.press('START')
    gc.release('B')
    gc.wait_frames(10)
    gc.shot('again')
