"""Opens the page from this Mac, as a phone would, and sends both forms.

gcdev has a private network of two, the Mac and the emulated console. It is an ordinary program with a socket, so it needs no admin rights, and nothing leaves this Mac. `kit flow` cannot switch it on, so this script does."""
import urllib.error
import urllib.request
from pathlib import Path

from gcdev.lan import Lan

WEB = 80
CABLE = Path(__file__).resolve().parent.parent / '.gcdev/cable'      # a socket, in the folder of the runs

CABLE.parent.mkdir(exist_ok=True)
CABLE.unlink(missing_ok=True)
network = Lan(CABLE, console_port=WEB)

# In Dolphin, 11 is a network adapter whose cable ends in a socket.
DOLPHIN = {'SerialPort1': '11', 'BBA_TAPSERVER_DESTINATION': CABLE}


def ask(path, form=None):
    """What the console answers. The network carries this address to port 80 of the console."""
    address = f'http://127.0.0.1:{network.port}{path}'
    with urllib.request.urlopen(address, form.encode() if form else None, timeout=10) as answer:
        return answer.read().decode()


def flow(gc):
    try:
        play(gc)
    finally:
        network.close()
        CABLE.unlink(missing_ok=True)


def play(gc):
    gc.step('The console joins the network')
    gc.play_for(.5)
    gc.shot('looking')
    gc.until('an address', lambda: network.address, 30)

    gc.step('A browser opens the page')
    page = ask('/')
    gc.frames_(5)
    gc.shot('ready')
    gc.expect('GameCube panel' in page and page.rstrip().endswith('</html>'), 'the whole page came')
    (gc.dir / 'page.html').write_text(page)

    gc.step('It switches the lamp and sends words')
    ask('/lamp', 'colour=green')
    gc.wait_log('lamp green', 5)
    ask('/message', 'words=Dinner+is+ready%21+Bring+the+%3Cbig%3E+spoon%2C+please.')
    gc.wait_log('message Dinner is ready! Bring the <big> spoon, please.', 5)
    gc.frames_(5)
    gc.shot('lamp and words')

    gc.step('The player answers')
    gc.press('D_RIGHT')
    gc.press('D_RIGHT')
    gc.press('D_RIGHT')
    gc.press('A')
    gc.expect(ask('/state').startswith('green\nFive more minutes\nDinner'), 'the page hears the answer')
    gc.shot('answered')

    gc.step('A page that is not there')
    try:
        ask('/secret')
        gc.expect(False, 'the console should say 404')
    except urllib.error.HTTPError as answer:
        gc.expect(answer.code == 404, f'it said {answer.code}')

    gc.step('Many in a row')
    for _ in range(20):
        gc.expect('green' in ask('/state'), 'every question gets an answer')
