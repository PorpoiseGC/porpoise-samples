"""Both slots are empty."""
DOLPHIN = {'SlotA': '255', 'SlotB': '255'}


def flow(gc):
    gc.wait_log('card A none', 30)
    gc.wait_log('card B none', 30)
    gc.wait_seconds(.3)
    gc.shot('no card')
    gc.press('A')
    gc.press('R')
    gc.shot('slot b')
