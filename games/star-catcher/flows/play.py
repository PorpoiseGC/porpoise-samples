def flow(gc):
    gc.see('Press A to start'); gc.step('Title'); gc.shot('title')
    gc.press('A'); gc.step('Play'); gc.see('Stars 0'); gc.wait_seconds(3); gc.shot('play')
    for i in range(7):
        gc.stick(-1 if i % 2 else 1, 0); gc.wait_seconds(1)
    gc.stick(0, 0); gc.shot("later")
