"""A full list, for `porpoise perf`."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from cards import make_cards  # noqa: E402

make_cards('perf_list')     # gcdev.toml names this folder


def flow(gc):
    gc.wait_log('card A 13', 30)
