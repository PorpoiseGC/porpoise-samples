"""The screens must look like the approved pictures."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from cards import make_cards  # noqa: E402

CARD_A, CARD_B = make_cards('looks')
DOLPHIN = {
    'GCIFolderAPath': CARD_A, 'GCIFolderAPathOverride': CARD_A,
    'GCIFolderBPath': CARD_B, 'GCIFolderBPathOverride': CARD_B,
}
ARGS = {'still': '30', 'seed': '1'}


def flow(gc):
    gc.look('slot a')
    gc.tap('D_UP'); gc.look('further down')
    gc.tap('A'); gc.look('one save')
    gc.tap('A'); gc.look('a question')
