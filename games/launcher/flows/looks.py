"""The screens must look like the approved pictures."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'card'))
from programs import card_with_programs  # noqa: E402

DOLPHIN = card_with_programs('looks')
ARGS = {'pause_after': '90', 'seed': '1'}


def flow(gc):
    gc.match_screenshot('first program')
    gc.tap('D_DOWN'); gc.match_screenshot('second program')
    gc.tap('D_UP', 'D_UP'); gc.match_screenshot('end of the list')
