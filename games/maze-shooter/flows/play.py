"""Plays the whole cellar, from the title to the fresh air. The D-pad turns by exact quarters, and one square takes 32 updates."""
LIMIT = 300
SQUARE = 32


def flow(gc):
    def walk(squares):
        gc.push_stick(0, -1, round(squares * SQUARE))

    def turn(button):
        gc.press(button)
        gc.wait_frames(14)

    def left():
        turn('D_LEFT')

    def right():
        turn('D_RIGHT')

    def shoot(times):
        for _ in range(times):
            gc.press('A', hold=2)
            gc.wait_frames(14)

    gc.wait_seconds(1); gc.step('The title'); gc.shot('title')
    gc.press('A'); gc.wait_seconds(1.2); gc.step('The start'); gc.shot('start')

    gc.step('A slime')
    walk(6.3); right(); walk(1); left(); walk(3); right(); gc.shot('slime')
    gc.hold('A'); gc.wait_frames(4); gc.shot('zap'); gc.release('A'); gc.wait_frames(16)
    shoot(1); gc.press('A', hold=2); gc.shot('splat'); gc.wait_frames(14)

    gc.step('Along the hall')
    walk(5); gc.shot('hall'); shoot(3); walk(10); gc.shot('end-of-hall')
    right(); walk(2.4); right(); walk(1); left(); walk(2.4); left(); walk(3)

    gc.step('The bat and the key')
    gc.shot('bat'); shoot(1); walk(3); right(); gc.shot('to-the-key'); shoot(1); walk(5.5); right(); walk(1); gc.shot('key')
    gc.press('START'); gc.wait_frames(10); gc.shot('pause'); gc.press('A')

    gc.step('Back to the gate')
    right(); right(); walk(1.3); left(); walk(5.5); left(); walk(4.5); right(); walk(2.4); left(); walk(2.4)
    right(); walk(2); left(); walk(3); left(); walk(2.4); right(); walk(1); left(); walk(2.4); left(); walk(1.3)
    right(); gc.shot('to-the-gate'); walk(5.5); shoot(2); left(); walk(2); right(); gc.shot('gate')
    walk(.3); gc.wait_frames(60); gc.shot('daylight'); gc.stick(0, 1)
    gc.wait_scene('Won', 20); gc.stick(0, 0); gc.wait_seconds(1)

    gc.step('Out'); gc.shot('won')
