"""The screens must look like the approved pictures."""
ARGS = {'pause_after': '30'}


def flow(gc):
    gc.match_screenshot('buttons')
    gc.tap('D_LEFT', 'A', 'D_DOWN', 'A', 'D_UP', 'A'); gc.match_screenshot('the door is open')
    gc.tap('R', 'A', 'D_DOWN', 'D_RIGHT', 'D_RIGHT', 'D_RIGHT', 'D_DOWN', 'A'); gc.match_screenshot('values')
    gc.tap('R'); gc.match_screenshot('layout')
    gc.tap('R'); gc.match_screenshot('an empty list')
    gc.tap(*['A'] * 9); gc.tap(*['D_UP'] * 3); gc.match_screenshot('a long list')
