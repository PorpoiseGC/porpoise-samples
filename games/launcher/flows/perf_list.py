"""A full list with a picture, for `porpoise perf launcher --flow perf_list`."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'card'))
from programs import card_with_programs  # noqa: E402

DOLPHIN = card_with_programs('perf_list')


def flow(gc):
    gc.see('1 of 12', 20)
    gc.press('D_DOWN')
