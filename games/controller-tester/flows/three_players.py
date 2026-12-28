"""Three controllers at once, plugged in by gcdev.toml: pushes, presses and pulls on each, and then everything on port 1."""
import os

from gcdev import session

PLAYERS = {2: 'pad2', 3: 'pad3'}
ROUND = ('A', 'B', 'X', 'Y', 'START', 'Z', 'L', 'R', 'D_UP', 'D_DOWN', 'D_LEFT', 'D_RIGHT')


class ManyPads(session.Dolphin):
    """gcdev writes settings for one controller, and starts Dolphin in the same function. In between it writes the arguments into the program, so the other controllers are added at that moment."""

    def start(self):
        write_arguments = self.elf.with_args

        def add_pads_first(arguments):
            self.add_pads()
            return write_arguments(arguments)

        self.elf.with_args = add_pads_first
        super().start()

    def add_pads(self):
        settings = self.tmp / 'Config/GCPadNew.ini'
        first = settings.read_text()
        self.others = {}
        for number, name in PLAYERS.items():
            os.mkfifo(self.tmp / 'Pipes' / name)
            self.others[number] = os.open(self.tmp / 'Pipes' / name, os.O_RDWR | os.O_NONBLOCK)
            with settings.open('a') as file:
                file.write(first.replace('[GCPad1]', f'[GCPad{number}]').replace('Pipe/0/pad', f'Pipe/0/{name}'))

    def tell(self, number, line):
        os.write(self.others[number], (line + '\n').encode())

    def stop(self):
        super().stop()
        for pipe in self.others.values():
            os.close(pipe)


session.Dolphin = ManyPads


def flow(gc):
    gc.play_for(1)
    gc.step('Three controllers, and nothing in port 4')
    gc.shot('start')

    gc.step('Each controller does something else')
    gc.hold('X')
    gc.stick(1, 0)
    gc.trigger('L', .5)
    gc.tell(2, 'PRESS A')
    gc.tell(2, 'SET MAIN 0.5 1.0')
    gc.tell(3, 'PRESS D_LEFT')
    gc.tell(3, 'SET C 0.15 0.15')
    gc.frames_(20)
    gc.shot('three at once')

    gc.step('Let go: what worked stays green')
    gc.release('X')
    gc.stick(0, 0)
    gc.trigger('L', 0)
    gc.tell(2, 'RELEASE A')
    gc.tell(2, 'SET MAIN 0.5 0.5')
    gc.frames_(20)
    gc.shot('let go')

    gc.step('Everything on port 1')
    for button in ROUND:
        gc.press(button)
    for which in ('MAIN', 'C'):
        for x, y in ((1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)):
            gc.stick(x, y, which)
            gc.frames_(8)
    for which in ('L', 'R'):
        gc.trigger(which, 1)
        gc.frames_(8)
        gc.trigger(which, 0)
        gc.frames_(8)
    gc.shot('complete')

    gc.step('B and START begin again')
    gc.hold('B')
    gc.press('START')
    gc.release('B')
    gc.frames_(10)
    gc.shot('again')
