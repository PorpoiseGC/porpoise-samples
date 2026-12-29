"""For the film on the sample's page: all four pages, slowly enough to follow."""


def flow(gc):
    def press(*buttons):
        for button in buttons:
            gc.press(button)
            gc.wait_seconds(.45)

    gc.wait_seconds(1.2)
    press('D_LEFT', 'A', 'D_DOWN', 'A', 'D_UP', 'A'); gc.wait_seconds(.8)
    press('R', 'A', 'D_DOWN', *['D_RIGHT'] * 6, 'D_DOWN', 'A', 'A'); gc.wait_seconds(.8)
    press('R'); gc.wait_seconds(1.8)
    press('R', *['A'] * 9, *['D_UP'] * 5); gc.wait_seconds(1)
