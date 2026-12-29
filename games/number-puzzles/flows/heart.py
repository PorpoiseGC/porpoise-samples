"""Solves the first puzzle, and starts one of the largest."""
HEART = ('.#.#.', '#####', '#####', '.###.', '..#..')


def flow(gc):
    gc.wait_seconds(1)
    gc.step('The list')
    gc.shot('list')

    gc.step('The first puzzle')
    gc.press('A')
    gc.press('A')       # how to play comes first
    for number, line in enumerate(HEART):
        if number == 2:
            gc.shot('half way')
        for square in line:
            gc.press('A' if square == '#' else 'B')
            gc.press('D_RIGHT')
        gc.press('D_DOWN')
    gc.wait_log('solved Heart', 10)
    gc.wait_seconds(.3)
    gc.shot('solved')

    gc.step('A large one')
    gc.press('A')
    for _ in range(5):
        gc.press('D_DOWN')
    gc.shot('list with heart')
    gc.press('A')
    gc.hold('A')
    for _ in range(9):
        gc.press('D_RIGHT')
    gc.release('A')
    gc.press('D_DOWN')
    gc.hold('B')
    for _ in range(4):
        gc.press('D_DOWN')
    gc.release('B')
    gc.shot('large')

    gc.step('The menu')
    gc.press('START')
    gc.shot('menu')
    gc.press('A')
    gc.wait_seconds(.5)
