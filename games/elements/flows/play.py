"""Goes through all four pages, and uses everything on them."""


def flow(gc):
    gc.step('Buttons')
    gc.see('Nothing was pressed yet')
    gc.press('A')
    gc.see('Right was pressed')     # it is chosen from the start
    gc.press('D_LEFT'); gc.press('A')
    gc.see('Left was pressed')

    gc.step('The door opens with the key')
    gc.press('D_DOWN'); gc.press('A')       # past the door, which cannot be chosen yet
    gc.see('Left was pressed')
    gc.press('D_UP'); gc.press('A')
    gc.see('The door was pressed')
    gc.shot('the door is open')

    gc.step('Values')
    gc.press('R')
    gc.see('Values that the controller changes')
    gc.see('On')
    gc.press('A')
    gc.see('Off')
    gc.press('D_DOWN')
    for _ in range(3):
        gc.press('D_RIGHT')
    gc.see('3')
    gc.see('Easy')
    gc.press('D_DOWN'); gc.press('D_RIGHT')
    gc.see('Normal')
    gc.shot('values')

    gc.step('Layout')
    gc.press('R')
    gc.see('Rows, stacks and pictures')
    gc.see('On top')
    gc.shot('layout')

    gc.step('A list that grows and scrolls')
    gc.press('R')
    gc.see('There is nothing here yet.')
    for _ in range(9):
        gc.press('A')
    gc.see('Row 6')
    gc.dont_see('There is nothing here yet.')
    gc.dont_see('Row 9')            # below the edge of the list
    gc.press('D_UP')                # to the lowest row that shows
    for _ in range(3):
        gc.press('D_DOWN')
    gc.see('Row 9')
    gc.dont_see('Row 1')
    for _ in range(8):
        gc.press('D_UP')
    gc.see('Row 1')
    gc.dont_see('Row 9')
    gc.shot('back at the first row')

    gc.step('Round to the first page, and values stay')
    gc.press('R')
    gc.see('The door was pressed')
    gc.press('R')
    gc.see('Off')
    gc.see('Normal')
