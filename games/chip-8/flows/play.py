"""Plays the two programs that are built in, and three from the card. Run make_card.py first."""
LIMIT = 150


def flow(gc):
    gc.step('Choose'); gc.wait_log(r'files 7', 30); gc.play_for(.3); gc.shot('choose')

    gc.step('Catch'); gc.press('A'); gc.play_for(1)
    gc.stick(-1, 0); gc.play_for(.7); gc.stick(0, 0); gc.shot('catch')
    gc.play_for(14); gc.shot('catch is over')
    gc.press('A'); gc.play_for(.5); gc.shot('catch again')

    gc.step('Pause'); gc.press('START'); gc.play_for(.3); gc.shot('pause')
    gc.press('D_DOWN'); gc.press('D_RIGHT'); gc.press('D_DOWN'); gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'files 7'); gc.play_for(.3)

    gc.step('Bounce'); gc.press('D_DOWN'); gc.press('A'); gc.play_for(2); gc.shot('bounce')
    back(gc)

    gc.step('A broken program from the card')
    for _ in range(5): gc.press('D_DOWN')
    gc.press('A'); gc.wait_log(r'read Broken.ch8'); gc.wait_log(r'trouble'); gc.play_for(.3); gc.shot('broken')
    back(gc)

    gc.step('One that is too large')
    gc.press('D_UP'); gc.press('A'); gc.play_for(.3); gc.shot('second page')       # after this the first row is chosen again
    gc.press('D_DOWN'); gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'read Too large.ch8'); gc.play_for(.3); gc.shot('too large')

    gc.step('Weave from the card'); gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'read Weave.ch8'); gc.play_for(2); gc.shot('weave')


def back(gc):
    """Through the pause menu to the list of programs."""
    gc.press('START'); gc.play_for(.2)
    for _ in range(3): gc.press('D_DOWN')
    gc.press('A'); gc.wait_log(r'files 7'); gc.play_for(.3)
