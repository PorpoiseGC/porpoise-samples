use super::*;
use porpoise::testing::*;

const LIST: &str = "cube\tSpinning Cube\tTurn it\npinball\tPinball\tOne table\n";

fn a_disc_with(list: &str) {
    with_file("programs/list.txt", list.as_bytes());
    start(Launcher::default());
    wait(5);
}

it!("shows the programs and tells about the first one", {
    a_disc_with(LIST);
    see("Spinning Cube");
    see("Pinball");
    see("Turn it");
    see("1 of 2");
});

it!("starts the program that was chosen", {
    a_disc_with(LIST);
    press(DOWN);
    see("One table");
    press(A);
    wait(60);
    expect(started_program()).to_be(Some("programs/pinball/program.dol".to_owned()));
});

it!("shows the name of the program while it loads", {
    a_disc_with(LIST);
    see("Spinning Cube");
    press(DOWN);
    press(A);
    wait(25);
    see("Pinball");
    dont_see("Spinning Cube");
    expect(started_program()).to_be(None);
});

it!("chooses the program that ran last", {
    with_last_program("programs/pinball/program.dol");
    a_disc_with(LIST);
    see("One table");
});

it!("scrolls through a long list", {
    let list: String = (1..=20).map(|n| format!("p{n}\tNumber {n}\tWords\n")).collect();
    a_disc_with(&list);
    see("Number 9");
    dont_see("Number 12");
    press(UP);
    see("Number 12");
    see("Number 20");
    see("20 of 20");
    dont_see("Number 9");
    dont_see("Number 11");
});

it!("says so when the disc has no programs", {
    start(Launcher::default());
    wait(5);
    see("There are no programs");
});

it!("skips lines that make no sense", {
    a_disc_with("nonsense\npinball\tPinball\tOne table\n");
    see("1 of 1");
});
