"""For the film on the sample's page: visitors switch the lamp and send words, slowly enough to follow. The film can be cut to start when the address is there."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phone  # noqa: E402

DOLPHIN = phone.DOLPHIN


def flow(gc):
    try:
        play(gc)
    finally:
        phone.network.close()
        phone.CABLE.unlink(missing_ok=True)


def play(gc):
    gc.until('an address', lambda: phone.network.address, 30)
    phone.ask('/')
    gc.step('Visitors'); gc.wait_seconds(1.5)
    for color in ('red', 'gold', 'green'):
        phone.ask('/lamp', f'color={color}'); gc.wait_seconds(1.2)
    phone.ask('/message', 'words=Dinner+is+ready%21'); gc.wait_seconds(2)
    for _ in range(3):
        gc.press('D_RIGHT'); gc.wait_seconds(.5)
    gc.press('A'); gc.wait_seconds(2)
    phone.ask('/message', 'words=OK%2C+but+then+it+is+cold.'); phone.ask('/lamp', 'color=blue'); gc.wait_seconds(2.5)
