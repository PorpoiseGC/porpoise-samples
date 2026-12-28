"""The intro runs by itself, the music starts after it, and the sound is never late, even in the heaviest view."""


WATCH = ['late']


def flow(gc):
    late = lambda: gc.value('late', "u32")
    gc.play_for(6)
    gc.shot('after the intro')
    gc.step('The ratchet clicks while it comes apart')
    gc.trigger('R', 1)
    gc.play_for(2)
    gc.trigger('R', 0)
    gc.shot('apart')
    gc.step('See-through, which draws the most')
    gc.press('X')
    gc.play_for(2)
    gc.shot('see-through')
    gc.expect(late() == 0, f'{late()} blocks of sound came too late')
