"""Goes through a list of programs, and starts one. It is not on the card, so the list comes back."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'card'))
from programs import DESERT, LAST, SEA, card_with_programs  # noqa: E402

DOLPHIN = card_with_programs('choose')


def flow(gc):
    gc.step('The list')
    gc.see('1 of 12', 20)
    gc.see(SEA)
    gc.see('A small boat')

    gc.step('Down to the next one')
    gc.press('D_DOWN')
    gc.see('2 of 12')
    gc.see('Sand as far as you can see')
    gc.dont_see('A small boat')

    gc.step('From the first one up to the last')
    gc.dont_see(LAST)
    gc.press('D_UP')
    gc.press('D_UP')
    gc.see('12 of 12')
    gc.see(LAST)
    gc.dont_see(SEA)

    gc.step('A starts the second one')
    gc.press('D_DOWN')
    gc.press('D_DOWN')
    gc.see('2 of 12')
    gc.press('A')
    gc.wait_scene('Leaving')
    gc.see(DESERT)
    gc.dont_see('2 of 12')

    gc.step('It is not there, so the list is back')
    gc.wait_scene('Launcher')
    gc.see('1 of 12', 20)
