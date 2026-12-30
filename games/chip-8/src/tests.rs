use super::*;
use crate::{
    chip::{Chip, FIRST, HEIGHT, LARGEST, Trouble},
    picker::programs_in,
    runner::refuse,
    screen::next_light,
};
use porpoise::testing::*;

const CHANCE: u8 = 0b1010_1010;

fn bytes(program: &[u16]) -> Vec<u8> {
    program.iter().flat_map(|word| word.to_be_bytes()).collect()
}

/// A chip after it did every instruction once.
fn after(program: &[u16]) -> Chip {
    let mut chip = Chip::with(&bytes(program));
    for _ in program {
        chip.step(CHANCE).unwrap();
    }
    chip
}

/// What stops a program.
fn trouble(program: &[u16]) -> Trouble {
    let mut chip = Chip::with(&bytes(program));
    (0..100).find_map(|_| chip.step(CHANCE).err()).expect("nothing stopped it")
}

/// V0 and VF after an instruction on V0 = one and V1 = other.
fn calculate(word: u16, one: u16, other: u16) -> (u8, u8) {
    let chip = after(&[0x6000 | one, 0x6100 | other, 0x6F07, word]);
    (chip.v[0], chip.v[0xF])
}

/// Whether an instruction skips the next one, when V0 is 5, V1 is 5, V2 is 6 and key 5 is down.
fn skips(word: u16) -> bool {
    let mut chip = Chip::with(&bytes(&[0x6005, 0x6105, 0x6206, word]));
    chip.keys = 1 << 5;
    for _ in 0..4 {
        chip.step(CHANCE).unwrap();
    }
    chip.at == FIRST + 10
}

it!("00E0 clears the screen", {
    let mut chip = Chip::with(&bytes(&[0x00E0]));
    chip.rows = [!0; HEIGHT];
    chip.step(0).unwrap();
    expect(chip.rows).to_be([0; HEIGHT]);
});

it!("1nnn jumps", {
    expect(after(&[0x1ABC]).at).to_be(0xABC);
});

it!("2nnn calls and 00EE comes back", {
    let mut chip = Chip::with(&bytes(&[0x2204, 0x0000, 0x00EE]));
    chip.step(0).unwrap();
    expect(chip.at).to_be(0x204);
    chip.step(0).unwrap();
    expect(chip.at).to_be(0x202);
});

it!("3xnn skips when equal", {
    expect(skips(0x3005)).to_be(true);
    expect(skips(0x3006)).to_be(false);
});

it!("4xnn skips when different", {
    expect(skips(0x4005)).to_be(false);
    expect(skips(0x4006)).to_be(true);
});

it!("5xy0 skips when two numbers are equal", {
    expect(skips(0x5010)).to_be(true);
    expect(skips(0x5020)).to_be(false);
});

it!("9xy0 skips when two numbers are different", {
    expect(skips(0x9010)).to_be(false);
    expect(skips(0x9020)).to_be(true);
});

it!("6xnn sets a number", {
    expect(after(&[0x6A42]).v[0xA]).to_be(0x42);
});

it!("7xnn adds, goes round after 255, and leaves the flag alone", {
    let chip = after(&[0x6F07, 0x60FF, 0x7003]);
    expect((chip.v[0], chip.v[0xF])).to_be((2, 7));
});

it!("8xy0 copies", {
    expect(calculate(0x8010, 1, 9)).to_be((9, 7));
});

it!("8xy1, 8xy2 and 8xy3 work on bits", {
    expect(calculate(0x8011, 0b1100, 0b1010).0).to_be(0b1110);
    expect(calculate(0x8012, 0b1100, 0b1010).0).to_be(0b1000);
    expect(calculate(0x8013, 0b1100, 0b1010).0).to_be(0b0110);
});

it!("8xy4 adds, and the flag says that it went past 255", {
    expect(calculate(0x8014, 10, 20)).to_be((30, 0));
    expect(calculate(0x8014, 200, 100)).to_be((44, 1));
});

it!("8xy5 takes away, and the flag says that it stayed above zero", {
    expect(calculate(0x8015, 30, 10)).to_be((20, 1));
    expect(calculate(0x8015, 10, 10)).to_be((0, 1));
    expect(calculate(0x8015, 10, 30)).to_be((236, 0));
});

it!("8xy6 halves, and the flag is the bit that fell out", {
    expect(calculate(0x8016, 5, 0)).to_be((2, 1));
    expect(calculate(0x8016, 4, 0)).to_be((2, 0));
});

it!("8xy7 takes away the other way round", {
    expect(calculate(0x8017, 10, 30)).to_be((20, 1));
    expect(calculate(0x8017, 30, 10)).to_be((236, 0));
});

it!("8xyE doubles, and the flag is the bit that fell out", {
    expect(calculate(0x801E, 0x81, 0)).to_be((2, 1));
    expect(calculate(0x801E, 0x01, 0)).to_be((2, 0));
});

it!("keeps the flag when VF is also the result", {
    let chip = after(&[0x6FFF, 0x6002, 0x8F04]);
    expect(chip.v[0xF]).to_be(1);
});

it!("Annn sets the address and Fx1E moves it", {
    expect(after(&[0xA123]).i).to_be(0x123);
    expect(after(&[0xA123, 0x6010, 0xF01E]).i).to_be(0x133);
});

it!("Bnnn jumps V0 further", {
    expect(after(&[0x6004, 0xB300]).at).to_be(0x304);
});

it!("Cxnn gives chance through a mask", {
    expect(after(&[0xC00F]).v[0]).to_be(0b1010);
});

it!("Dxyn draws, and the flag says that dots went off", {
    let mut chip = Chip::with(&bytes(&[0x6002, 0x6101, 0xA000, 0xD015, 0xD015]));
    for _ in 0..4 {
        chip.step(0).unwrap();
    }
    expect(chip.rows[1] >> 56).to_be(0b0001_1000); // the top of the digit 0, two dots to the right
    expect(chip.v[0xF]).to_be(0);
    chip.step(0).unwrap();
    expect(chip.rows).to_be([0; HEIGHT]);
    expect(chip.v[0xF]).to_be(1);
});

it!("Dxyn cuts off at the edges, but starts on the other side", {
    let chip = after(&[0x603E, 0x611E, 0xA000, 0xD015]);
    expect(chip.rows[30]).to_be(0b01);
    expect(chip.rows[31]).to_be(0b10);
    expect(chip.rows[0]).to_be(0);
    let chip = after(&[0x6040, 0x6120, 0xA000, 0xD015]);
    expect(chip.rows[0] >> 56).to_be(0b0110_0000);
});

it!("Ex9E and ExA1 look at a key", {
    expect(skips(0xE09E)).to_be(true);
    expect(skips(0xE29E)).to_be(false);
    expect(skips(0xE0A1)).to_be(false);
    expect(skips(0xE2A1)).to_be(true);
});

it!("Fx15, Fx07 and Fx18 use the timers, which count down to zero", {
    let mut chip = after(&[0x6002, 0xF015, 0xF018, 0xF107]);
    expect((chip.v[1], chip.beep)).to_be((2, 2));
    for _ in 0..5 {
        chip.tick();
    }
    expect((chip.delay, chip.beep)).to_be((0, 0));
});

it!("Fx0A waits until a key went down and up", {
    let mut chip = Chip::with(&bytes(&[0xF30A]));
    let mut step = |keys: u16| {
        chip.keys = keys;
        chip.step(0).unwrap();
        (chip.at, chip.v[3], chip.is_waiting_for_key())
    };
    expect(step(0)).to_be((FIRST, 0, true));
    expect(step(1 << 7)).to_be((FIRST, 0, true));
    expect(step(1 << 7)).to_be((FIRST, 0, true));
    expect(step(0)).to_be((FIRST + 2, 7, false));
});

it!("Fx29 finds the picture of a digit", {
    let chip = after(&[0x600A, 0xF029]);
    expect(chip.memory[chip.i..chip.i + 5].to_vec()).to_be(vec![0x60, 0x90, 0xF0, 0x90, 0x90]);
});

it!("Fx33 writes three decimal digits", {
    let chip = after(&[0x60FE, 0xA300, 0xF033]);
    expect(chip.memory[0x300..0x303].to_vec()).to_be(vec![2, 5, 4]);
});

it!("Fx55 stores numbers and Fx65 loads them", {
    let chip = after(&[0x6001, 0x6102, 0x6203, 0xA300, 0xF155, 0x6000, 0x6100, 0xF265]);
    expect(chip.memory[0x300..0x303].to_vec()).to_be(vec![1, 2, 0]);
    expect(chip.v[..3].to_vec()).to_be(vec![1, 2, 0]);
    expect(chip.i).to_be(0x300);
});

it!("stops at mistakes instead of breaking", {
    expect(trouble(&[0x0123])).to_be(Trouble::Unknown(0x0123));
    expect(trouble(&[0x5011])).to_be(Trouble::Unknown(0x5011));
    expect(trouble(&[0x8018])).to_be(Trouble::Unknown(0x8018));
    expect(trouble(&[0xE000])).to_be(Trouble::Unknown(0xE000));
    expect(trouble(&[0xF0FF])).to_be(Trouble::Unknown(0xF0FF));
    expect(trouble(&[0x1FFF])).to_be(Trouble::OutsideMemory);
    expect(trouble(&[0xAFFF, 0xD005])).to_be(Trouble::OutsideMemory);
    expect(trouble(&[0xAFFF, 0xF155])).to_be(Trouble::OutsideMemory);
    expect(trouble(&[0x2200])).to_be(Trouble::TooManyCalls);
    expect(trouble(&[0x00EE])).to_be(Trouble::NoCall);
});

it!("runs any bytes without breaking", {
    set_random_seed(7);
    for _ in 0..200 {
        let noise: Vec<u8> = (0..400).map(|_| random(0, 255) as u8).collect();
        let mut chip = Chip::with(&noise);
        for _ in 0..2000 {
            if chip.step(random(0, 255) as u8).is_err() {
                break;
            }
        }
    }
});

it!("lights up at once and fades slowly", {
    expect(next_light(0, true)).to_be(255);
    expect(next_light(255, false)).to_be_greater_than(150);
    expect(next_light(10, false)).to_be(0);
});

it!("refuses files that cannot be programs", {
    expect(refuse(&[])).to_be(Some("The file is empty".to_string()));
    expect(refuse(&vec![0; LARGEST])).to_be(None);
    expect(refuse(&vec![0; LARGEST + 1]).is_some()).to_be(true);
});

it!("lists only programs, in order", {
    let names = ["b.ch8", "readme.txt", "A.CH8", "more/"].map(String::from);
    expect(programs_in(&names)).to_be(vec!["A.CH8", "b.ch8"]);
});

it!("plays Bounce: the ball moves and beeps", {
    start(Runner::new("Bounce", BOUNCE));
    see("Bounce");
    let place = |runner: &Runner| (runner.chip.v[0], runner.chip.v[1]);
    let before = place(current_scene::<Runner>());
    wait(30);
    expect(place(current_scene::<Runner>()) == before).to_be(false);
    let beeped = (0..200).any(|_| {
        wait(1);
        current_scene::<Runner>().chip.beep > 0
    });
    expect(beeped).to_be(true);
    expect(current_scene::<Runner>().trouble).to_be(None);
});

it!("plays Catch: the paddle goes left, and it ends after three misses", {
    start(Runner::new("Catch", CATCH));
    wait(30);
    let place = |runner: &Runner| runner.chip.v[6];
    expect(place(current_scene::<Runner>())).to_be(28);
    push_stick(-1, 0);
    wait(20);
    expect(place(current_scene::<Runner>())).to_be_less_than(28);
    wait(60);
    expect(place(current_scene::<Runner>())).to_be(0);
    for _ in 0..60 {
        wait(60);
        if current_scene::<Runner>().chip.is_waiting_for_key() {
            break;
        }
    }
    push_stick(0, 0);
    wait(2);
    see("The program waits for a button");
    press(A);
    wait(10);
    dont_see("waits for a button");
    expect(current_scene::<Runner>().trouble).to_be(None);
});

it!("counts a caught drop", {
    start(Runner::new("Catch", CATCH));
    for _ in 0..60 * 60 {
        let chip = &current_scene::<Runner>().chip;
        let (paddle, drop) = (chip.v[6] as i32 + 3, chip.v[7] as i32);
        push_stick((drop - paddle).signum(), 0);
        wait(1);
        if current_scene::<Runner>().chip.v[9] == 3 {
            return;
        }
    }
    panic!("no drop was caught in a minute");
});

it!("maps buttons to keys, and Z gives the others", {
    start(Runner::new("Loop", &bytes(&[0x1200])));
    hold(A);
    hold(LEFT);
    wait(1);
    expect(current_scene::<Runner>().chip.keys).to_be(1 << 5 | 1 << 4);
    release(LEFT);
    hold(Z);
    wait(1);
    expect(current_scene::<Runner>().chip.keys).to_be(1 << 0xA);
});

it!("says why a program stopped", {
    start(Runner::new("Bad", &bytes(&[0x8018])));
    wait(1);
    see("8018 is not an instruction");
});

it!("pauses, and starts again", {
    start(Runner::new("Bounce", BOUNCE));
    wait(100);
    press(START);
    see("Paused");
    press(DOWN);
    press(DOWN);
    press(A);
    expect(scene_name()).to_be("Runner");
    see("Bounce");
});

it!("reads a program from the SD card", {
    start(Picker::default());
    wait(5);
    see("No SD card");
    with_file("chip8/loop.ch8", &bytes(&[0x1200]));
    with_file("chip8/large.ch8", &[0; 4000]);
    go(Picker::default());
    wait(6);
    see("From the SD card: 2 programs");
    press(DOWN);
    press(DOWN);
    press(A);
    wait(5);
    see("4000 bytes are too many");
    press(DOWN);
    press(A);
    wait(5);
    see("loop");
    expect(scene_name()).to_be("Runner");
});

it!("scrolls through many files", {
    for number in 1..=7 {
        with_file(&format!("chip8/game {number}.ch8"), &bytes(&[0x1200]));
    }
    start(Picker::default());
    wait(6);
    see("Catch");
    see("game 5");
    dont_see("game 6");
    press(UP); // from the first row to the last one
    see("game 6");
    see("game 7");
    dont_see("Catch");
});
