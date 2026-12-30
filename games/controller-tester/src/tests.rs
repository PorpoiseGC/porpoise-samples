use super::*;
use porpoise::testing::*;
use seen::{BUTTONS, PARTS};

fn count_of(number: usize) -> usize {
    current_scene::<Tester>().seen[number - 1].count()
}

fn start_tester() {
    start(Tester::default());
    wait(1);
}

it!("shows a controller in port 1 and three empty ports", {
    start_tester();
    see("0 of 22");
    see("Empty");
    see("Port 4");
    see("Try everything");
});

/// A program that leaves the message about controllers to Porpoise.
struct Ordinary;

impl Scene for Ordinary {
    fn draw(&self) {}
}

it!("goes on without any controller, and says what to do", {
    start(Ordinary);
    without_controller();
    wait(60);
    see("into port 1"); // what the tester must not say, because it takes any port

    start(Tester::default());
    without_controller();
    wait(60);
    see("Plug a controller into any port");
    dont_see("into port 1");

    controller(3).plug_in();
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
    controller(4).hold(Y);
    controller(4).hold(Z);
    wait(1);
    expect(count_of(4)).to_be(2);
    expect(count_of(1)).to_be(0);
});

it!("shakes only the controller whose A is held", {
    start_tester();
    controller(2).hold(A);
    wait(6);
    hear(CLICK);
    expect(controller(2).is_rumbling()).to_be(true);
    expect(controller(1).is_rumbling()).to_be(false);

    controller(2).release(A);
    wait(6);
    expect(controller(2).is_rumbling()).to_be(false);
});

it!("shows where the stick is", {
    start_tester();
    push_stick(1, 0);
    wait(1);
    see("100 0");
    see("raw 100 0");
    push_stick(0, -1);
    wait(1);
    see("0 100");
});

it!("is complete when every part worked, and says so once", {
    start_tester();
    for button in BUTTONS {
        hold(button);
        wait(1);
        release(button);
    }
    for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        push_stick(x, y);
        push_c_stick(x, y);
        wait(1);
    }
    expect(count_of(1)).to_be(PARTS - 2);
    pull_triggers(1, 1);
    wait(10);
    see("22 of 22");
    expect(times_heard(COMPLETE)).to_be(1);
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
