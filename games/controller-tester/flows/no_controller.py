"""Starts without any controller."""
DOLPHIN = {'SIDevice0': '0', 'SIDevice1': '0', 'SIDevice2': '0'}


def flow(gc):
    gc.see('Plug a controller into any port')
    gc.shot('no controller')
