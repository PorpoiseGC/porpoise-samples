"""Checks in Dolphin that a started puzzle is still there after the console was off: porpoise run check_restart.py

`porpoise flow` starts a program once, so this starts it twice with the same memory card. The card is a folder that is made for this check only."""
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
from builder import build
from game_session import GameDolphin

from gcdev.project import Project

CARD = HERE / '.gcdev/card'
SETTINGS = {'SlotA': '8', 'GCIFolderAPath': CARD, 'GCIFolderAPathOverride': CARD}     # 8 is a card kept as a folder


def start_a_puzzle(dolphin):
    dolphin.wait_seconds(1)
    dolphin.press('A')
    dolphin.press('A')
    dolphin.press('START')      # the menu saves at once
    dolphin.until('the save', lambda: list(CARD.glob('*.gci')), 20)
    dolphin.wait_seconds(2)
    dolphin.shot('before')


def look_again(dolphin):
    dolphin.wait_seconds(1)
    dolphin.shot('list')
    dolphin.press('A')
    dolphin.shot('after')


def main():
    shutil.rmtree(CARD, ignore_errors=True)
    CARD.mkdir(parents=True)
    elf, _ = build('number-puzzles')
    for label, flow in (('restart-1', start_a_puzzle), ('restart-2', look_again)):
        report = GameDolphin(Project(HERE), elf, label=label, video=False, quiet=True, settings=SETTINGS).run(flow)
        print('PASS' if report['pass'] else 'FAIL', label, report['error'] or '', report['folder'])
        if not report['pass']:
            sys.exit(1)


if __name__ == '__main__':
    main()
