"""Looks through the card and plays some songs."""
LIMIT = 150


def flow(gc):
    gc.step('The card'); gc.wait_log(r'folder / has 6 rows', 30); gc.wait_seconds(.3); gc.shot('card')

    gc.step('A long list')
    for _ in range(2): gc.press('D_DOWN')
    gc.press('A'); gc.wait_log(r'folder /Many/ has 18 rows'); gc.wait_seconds(.2)
    for _ in range(2): gc.press('D_RIGHT')
    gc.shot('long list'); gc.press('B'); gc.wait_seconds(.2)

    gc.step('A song'); gc.press('D_DOWN'); gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'folder /Tunes/ has 3 rows'); gc.wait_seconds(.2); gc.shot('long name')
    gc.press('A'); gc.wait_log(r'song Morning Walk'); gc.wait_seconds(4); gc.shot('morning walk')

    gc.step('Pause'); gc.press('A'); gc.wait_seconds(.3); gc.shot('paused'); gc.press('A')
    gc.step('Next, with a picture before the samples'); gc.press('R'); gc.wait_log(r'song Rainy Window'); gc.wait_seconds(3); gc.shot('rainy window')
    gc.step('Next, with a very long name'); gc.press('R'); gc.wait_log(r'song The song'); gc.wait_seconds(.7); gc.shot('long title')
    gc.step('After the last song the folder is back'); gc.wait_log(r'over', 20); gc.wait_seconds(.3); gc.press('B'); gc.wait_seconds(.2)

    gc.step('A song larger than the memory'); gc.press('D_UP'); gc.press('D_UP'); gc.press('D_UP'); gc.press('A'); gc.wait_log(r'folder /Long/'); gc.wait_seconds(.2)
    gc.press('A'); gc.wait_log(r'song Slow Climb'); gc.wait_seconds(2)
    for _ in range(12): gc.press('D_RIGHT')
    gc.wait_seconds(2); gc.shot('slow climb')
    gc.press('B'); gc.wait_seconds(.3); gc.press('B'); gc.wait_seconds(.3)

    gc.step('A file that is no song'); gc.press('D_DOWN'); gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'folder /Trouble/'); gc.wait_seconds(.2)
    gc.press('D_DOWN'); gc.press('A'); gc.wait_log(r'song Not a song'); gc.wait_seconds(.5); gc.shot('not a song')
