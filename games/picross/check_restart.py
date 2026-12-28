"""Checks in Dolphin that a started puzzle is still there after the console was off: python3 games/picross/check_restart.py

`kit flow` starts a program once, so this starts it twice with the same memory card. The card is a folder that is made for this check only."""
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tool'))
from builder import build  # noqa: E402
from game_session import GameDolphin  # noqa: E402

from gcdev.project import Project  # noqa: E402

CARD = HERE / '.gcdev/card'
SETTINGS = {'SlotA': '8', 'GCIFolderAPath': CARD, 'GCIFolderAPathOverride': CARD}     # 8 is a card kept as a folder


def start_a_puzzle(dolphin):
    dolphin.play_for(1)
    dolphin.press('A')
    dolphin.press('A')
    dolphin.press('START')      # the menu saves at once
    dolphin.until('the save', lambda: list(CARD.glob('*.gci')), 20)
    dolphin.play_for(2)
    dolphin.shot('before')


def look_again(dolphin):
    dolphin.play_for(1)
    dolphin.shot('list')
    dolphin.press('A')
    dolphin.shot('after')


def main():
    shutil.rmtree(CARD, ignore_errors=True)
    CARD.mkdir(parents=True)
    elf, _ = build('picross')
    for label, flow in (('restart-1', start_a_puzzle), ('restart-2', look_again)):
        report = GameDolphin(Project(HERE), elf, label=label, video=False, quiet=True, settings=SETTINGS).run(flow)
        print('PASS' if report['pass'] else 'FAIL', label, report['error'] or '', report['folder'])
        if not report['pass']:
            sys.exit(1)


if __name__ == '__main__':
    main()
