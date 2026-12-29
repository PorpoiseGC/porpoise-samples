"""Starts without a network adapter."""


def flow(gc):
    gc.wait_seconds(3)
    gc.shot('no network')
