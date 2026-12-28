"""Puts the layout of the table on the card as well, so that it can be changed there."""
from pathlib import Path


def files():
    return {'storm-harbour': {'layout.txt': (Path(__file__).parent / 'assets/layout.txt').read_bytes()}}
