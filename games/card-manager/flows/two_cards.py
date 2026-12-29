"""Copies and deletes on the two memory cards from cards.py, and compares the blocks."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from cards import blocks_of, make_cards  # noqa: E402

CARD_A, CARD_B = make_cards('two_cards')

DOLPHIN = {
    'GCIFolderAPath': CARD_A, 'GCIFolderAPathOverride': CARD_A,
    'GCIFolderBPath': CARD_B, 'GCIFolderBPathOverride': CARD_B,
}


def flow(gc):
    gc.step('Both cards are read')
    gc.wait_log('card A 13', 30)
    gc.wait_log('card B 1', 30)
    gc.wait_seconds(.3)
    gc.shot('slot a')

    gc.step('A long list')
    for _ in range(6):
        gc.press('D_DOWN')
    gc.shot('further down')
    for _ in range(6):
        gc.press('D_UP')

    gc.step('A save of 8 blocks is copied whole')
    gc.press('D_UP')
    gc.press('A')
    gc.press('A')
    gc.see('Copy this')
    gc.see('Paper Kites')
    gc.press('D_DOWN')
    gc.press('A')
    gc.wait_log('Copied', 30)
    gc.wait_log('card B 2', 30)
    gc.until('the same blocks on card B', lambda: blocks_of(CARD_A, 'kites') == blocks_of(CARD_B, 'kites'), 20)
    gc.shot('large save copied')
    gc.step('Back to the first one')
    for _ in range(12):
        gc.press('D_UP')

    gc.step('A copy to slot B')
    gc.press('A')
    gc.press('A')
    gc.see('Copy this')
    gc.see('Garden plot 01')
    gc.shot('copy question')
    gc.press('D_DOWN')
    gc.press('A')
    gc.wait_log('Copied', 30)
    gc.wait_log('card B 3', 30)
    gc.until('the same blocks on card B', lambda: blocks_of(CARD_A, 'garden01') == blocks_of(CARD_B, 'garden01'), 20)
    gc.shot('copied')

    gc.step('It is not copied twice')
    gc.press('A')
    gc.shot('there already')

    gc.step('No is the first answer')
    gc.press('A')
    gc.see('Delete this')
    gc.see('Garden plot 01')
    gc.shot('delete question')
    gc.press('A')
    gc.press('B')
    gc.wait_seconds(1)
    gc.expect(blocks_of(CARD_A, 'garden01'), 'the file is still there')

    gc.step('Deleted after a yes')
    gc.press('A')
    gc.press('A')
    gc.see('Delete this')
    gc.see('Garden plot 01')
    gc.press('D_DOWN')
    gc.press('A')
    gc.wait_log('Deleted', 30)
    gc.wait_log('card A 12', 30)
    gc.until('the file to be gone', lambda: not blocks_of(CARD_A, 'garden01'), 20)
    gc.expect(blocks_of(CARD_B, 'garden01'), 'the copy is still there')
    gc.shot('deleted')

    gc.step('The other slot')
    gc.press('R')
    gc.shot('slot b')
