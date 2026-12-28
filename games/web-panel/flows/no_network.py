"""Starts without a network adapter."""


def flow(gc):
    gc.play_for(3)
    gc.shot('no network')
