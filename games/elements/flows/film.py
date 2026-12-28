"""For the film on the sample's page: all four pages, slowly enough to follow."""


def flow(gc):
    def press(*buttons):
        for button in buttons:
            gc.press(button)
            gc.play_for(.45)

    gc.play_for(1.2)
    press('D_LEFT', 'A', 'D_DOWN', 'A', 'D_UP', 'A'); gc.play_for(.8)
    press('R', 'A', 'D_DOWN', *['D_RIGHT'] * 6, 'D_DOWN', 'A', 'A'); gc.play_for(.8)
    press('R'); gc.play_for(1.8)
    press('R', *['A'] * 9, *['D_UP'] * 5); gc.play_for(1)
