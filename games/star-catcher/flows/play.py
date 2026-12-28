def flow(gc):
    gc.play_for(1); gc.step('Title'); gc.shot('title')
    gc.press('A'); gc.step('Play'); gc.play_for(3); gc.shot('play')
    for i in range(24):
        gc.stick(-1 if i % 2 else 1, 0); gc.play_for(1)
    gc.stick(0, 0); gc.shot('later')
