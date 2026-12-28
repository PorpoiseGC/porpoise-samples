use super::*;
use kit::{sys::console, testing::*};
use seen::{BUTTONS, PARTS};

/// `press` and `hold` only know controller 1, so these reach into the pretend console.
fn plug_in(number: usize) {
    console(|c| c.pads[number - 1].connected = 1);
}

fn hold_on(number: usize, button: Button) {
    console(|c| c.pads[number - 1].held |= button as i32);
}

fn let_go_on(number: usize) {
    console(|c| c.pads[number - 1].held = 0);
}

fn push_sticks(number: usize, x: i8, y: i8) {
    console(|c| {
        let pad = &mut c.pads[number - 1];
        (pad.x, pad.y, pad.cx, pad.cy) = (x, y, x, y);
    });
}

fn pull_triggers(number: usize, amount: u8) {
    console(|c| (c.pads[number - 1].l, c.pads[number - 1].r) = (amount, amount));
}

fn motor_runs(number: usize) -> bool {
    console(|c| c.motor[number - 1])
}

fn count_of(number: usize) -> usize {
    the::<Tester>().seen[number - 1].count()
}

fn start_tester() {
    start(Tester::default());
    wait(FIRST_LOOK + 1);
}

it!("shows a controller in port 1 and three empty ports", {
    start_tester();
    see("0 of 22");
    see("Empty");
    see("Port 4");
    see("Try everything");
});

it!("goes on without any controller, and says what to do", {
    start(Tester::default());
    without_controller();
    wait(60);
    see("Plug a controller into any port");
    dont_see("into port 1");

    plug_in(3);
    wait(1);
    see("Try everything");
    see("0 of 22");
});

it!("remembers a button after it is let go", {
    start_tester();
    press(X);
    see("1 of 22");
    press(X);
    see("1 of 22");
});

it!("keeps the controllers apart", {
    start_tester();
    plug_in(4);
    hold_on(4, Y);
    hold_on(4, Z);
    wait(1);
    expect(count_of(4)).to_be(2);
    expect(count_of(1)).to_be(0);
});

it!("shakes only the controller whose A is held", {
    start_tester();
    plug_in(2);
    hold_on(2, A);
    wait(2);
    hear(CLICK);
    expect(motor_runs(2)).to_be(true);
    expect(motor_runs(1)).to_be(false);

    let_go_on(2);
    wait(4);
    expect(motor_runs(2)).to_be(false);
});

it!("shows where the stick is", {
    start_tester();
    push_stick(1, 0);
    wait(1);
    see("100 0");
    push_stick(0, -1);
    wait(1);
    see("0 100");
});

it!("is complete when every part worked, and says so once", {
    start_tester();
    for button in BUTTONS {
        hold_on(1, button);
        wait(1);
        let_go_on(1);
    }
    for (x, y) in [(100, 0), (-100, 0), (0, 100), (0, -100)] {
        push_sticks(1, x, y);
        wait(1);
    }
    expect(count_of(1)).to_be(PARTS - 2);
    pull_triggers(1, 255);
    wait(10);
    see("22 of 22");
    hear(COMPLETE);
    let times = console(|c| c.sounds.iter().filter(|(name, _)| *name == COMPLETE.name).count());
    expect(times).to_be(1);
});

it!("begins again with B and START, and when the controller is pulled out", {
    start_tester();
    press(X);
    hold(B);
    press(START);
    release(B);
    wait(1);
    see("0 of 22");

    press(X);
    see("1 of 22");
    without_controller();
    wait(60);
    expect(count_of(1)).to_be(0);
});
