"""Every kind of row in the menu, both pages, and the list of controls."""
ARGS = {'scene': 'shut'}


def flow(gc):
    def down(times=1):
        for _ in range(times):
            gc.press('D_DOWN')

    gc.wait_mark('settled')
    gc.press('START')
    gc.match('menu')

    gc.step('Another colour, power and a disc')
    gc.press('D_RIGHT')
    down()
    gc.press('A')
    down()
    gc.press('A')

    gc.step('Both controllers, both cards, a PicoLoader and the adapters')
    down()
    gc.press('A')
    down()
    gc.press('A')
    down()
    gc.press('D_LEFT')
    down()
    gc.press('A')
    down()
    gc.press('A')

    gc.step('The second page: louder music, softer effects, no rumble, a wide screen')
    gc.trigger('R', 1)
    gc.play_for(.2)
    gc.trigger('R', 0)
    gc.play_for(.2)
    down()
    for _ in range(5):
        gc.press('A')
    gc.press('D_RIGHT')
    down()
    gc.press('D_LEFT')
    down()
    gc.press('A')
    down(2)
    gc.press('A')
    gc.play_for(2)
    gc.match('everything on, wide screen')

    gc.step('The controls')
    down()
    gc.press('A')
    gc.play_for(1)
    gc.match('controls')
