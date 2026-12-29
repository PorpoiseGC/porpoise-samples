"""Starts without any controller."""
DOLPHIN = {'SIDevice0': '0', 'SIDevice1': '0', 'SIDevice2': '0'}


def flow(gc):
    gc.wait_seconds(2)
    gc.shot('no controller')
