//! What the first explorer promises, checked on this one.
use crate::{
    PARTS,
    behaviour::{
        controls::Controls,
        menu::Row,
        tree::{Node, ROWS},
    },
    explorer::*,
    parts::*,
    sound::Effect,
};
use porpoise::{camera::Ray, prelude::*, testing::*};

fn explorer() -> &'static Explorer {
    the::<Explorer>()
}

/// The program after its intro, with something changed.
fn start_with(change: impl Fn(&mut Explorer)) {
    let mut explorer = Explorer::default();
    explorer.settings.turns_when_idle = false;
    change(&mut explorer);
    start(explorer);
    press(B);
    wait(110);
}

fn chosen() -> &'static str {
    explorer().chosen.map_or("", |part| PARTS[part].id)
}

fn choose(explorer: &mut Explorer, id: &str) {
    explorer.choose(find(id, 0));
}

fn squeeze(left: f32, right: f32, updates: u32) {
    pull_triggers(left, right);
    wait(updates);
    pull_triggers(0, 0);
}

it!("begins with eight knocks and a chord", {
    start(Explorer::default());
    let mut heard = Vec::new();
    while explorer().mode == Mode::Intro {
        wait(1);
        heard.extend((0..9).filter(|effect| explorer().signals.effects >> effect & 1 == 1));
    }
    expect(heard).to_be(vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
    expect(explorer().intro.veil).to_be_above(0.9);
    wait(30);
    expect(explorer().intro.veil).to_be(0.0);
});

it!("skips the intro with any button, which does nothing else", {
    start(Explorer::default());
    wait(24);
    press(A);
    wait(42);
    expect(explorer().mode).to_be(Mode::View);
    expect(explorer().machine.lid.open).to_be(false);
});

it!("opens and shuts the lid", {
    start_with(|_| {});
    see("Open the lid");

    press(A);
    see("Close the lid");
    wait(130);
    expect(explorer().machine.lid.at).to_be(1.0);

    press(A);
    wait(90);
    expect(explorer().machine.lid.at).to_be(0.0);
});

it!("turns with the C-stick, and zooms with the stick", {
    start_with(|_| {});
    let yaw = explorer().goal.yaw;
    push_c_stick(1, 0);
    wait(60);
    expect(explorer().goal.yaw).to_be_above(yaw + 100.0);

    push_c_stick(0, 0);
    let yaw = explorer().goal.yaw;
    push_stick(0, 1);
    wait(60);
    expect(explorer().zoom).to_be_below(0.5);
    expect(explorer().goal.yaw).to_be(yaw);
});

it!("comes apart faster when R is squeezed harder", {
    start_with(|_| {});
    squeeze(0.0, 0.45, 30);
    let slow = explorer().machine.apart;
    expect(slow).to_be_above(0);

    start_with(|_| {});
    squeeze(0.0, 1.0, 30);
    expect(explorer().machine.apart).to_be_above(slow * 3.0);
    squeeze(0.0, 1.0, 90);
    expect(explorer().machine.apart).to_be(1.0);
    squeeze(1.0, 0.0, 120);
    expect(explorer().machine.apart).to_be(0.0);
});

it!("goes to a part in the list", {
    start_with(|_| {});
    press(RIGHT);
    expect(explorer().mode).to_be(Mode::Tree);
    expect(explorer().tree.lines.len()).to_be(7);

    press(RIGHT);
    press(DOWN);
    expect(chosen()).to_be("shell-top");
    press(A);
    expect(explorer().mode).to_be(Mode::View);
    expect(chosen()).to_be("shell-top");
});

it!("visits every part in the hand", {
    start_with(|explorer| choose(explorer, "shell-top"));
    press(Y);
    wait(60);
    expect(explorer().alone).to_be(1.0);
    press(RIGHT);
    expect(chosen()).to_be("disc-lid");
    press(LEFT);
    let mut visited = 0;
    loop {
        press(RIGHT);
        visited += 1;
        expect(chosen()).not().to_be("disc");
        if chosen() == "shell-top" {
            break;
        }
    }
    expect(visited).to_be(explorer().machine.order.len() - 1); // all but the disc
    press(B);
    wait(60);
    expect(explorer().alone).to_be(0.0);
    press(B);
    expect(chosen()).to_be("");
});

it!("chooses nothing with the pointer until it moves", {
    start_with(|_| {});
    hold(Z);
    wait(6);
    expect(explorer().pointing).to_be(true);
    expect(chosen()).to_be("");
    push_stick(0.4, 0);
    wait(2);
    expect(chosen()).not().to_be("");
});

it!("finds the lid from above, and what is under it when the case is glass", {
    start_with(|_| {});
    let down = Ray { from: place(0, 400, 20), way: place(0, -1, 0) };
    let on_top = |part: Option<usize>| part.is_some_and(|part| ["jewel", "disc-lid"].contains(&PARTS[part].id));
    expect(on_top(explorer().part_under(down))).to_be(true);
    expect(explorer().part_under(Ray { way: place(0, 1, 0), ..down })).to_be(None);

    start_with(|explorer| explorer.see_through = true);
    expect(explorer().part_under(down).is_some()).to_be(true);
    expect(on_top(explorer().part_under(down))).to_be(false);
});

it!("lights the console up with its own button", {
    start_with(|explorer| choose(explorer, "button-power"));
    press(A);
    expect(explorer().machine.power).to_be(true);
    see("Turn off");
});

it!("goes back to the console with everything plugged in", {
    start_with(|_| {});
    let before = explorer().machine.order.len();
    press(START);
    see("Memory cards");
    for _ in 0..3 {
        press(DOWN);
    }
    press(A);
    press(DOWN);
    press(A);
    press(DOWN);
    press(LEFT);
    see("Both");
    wait(60);
    press(B);
    expect(explorer().mode).to_be(Mode::View);
    let machine = &explorer().machine;
    expect(machine.plugged).to_be([1.0; PLUGS]);
    expect(machine.order.len()).to_be_above((before + 30) as f32);
});

it!("takes a card out by its door", {
    start_with(|explorer| {
        explorer.machine.wanted = FIRST_PLUG << FIRST_CARD;
        choose(explorer, "door-slot-a");
    });
    see("Take the card out");
    press(A);
    wait(120);
    expect(explorer().machine.config).to_be(0u32);
    see("Put a card in");
});

it!("puts down a part that is unplugged while it is in the hand", {
    let mut program = Explorer { mode: Mode::InHand, ..Explorer::default() };
    program.machine.configure(FIRST_PLUG);
    program.machine.plugged[0] = 1.0;
    program.choose(program.machine.known.controllers[0]);
    start(program);
    press(B);
    wait(180);
    expect(explorer().machine.config).to_be(0u32);
    expect(chosen()).to_be("");
});

it!("turns the pages of the menu with L and R, and nothing comes apart", {
    start_with(|_| {});
    press(START);
    wait(5);
    squeeze(0.0, 1.0, 5);
    wait(2);
    expect(explorer().row).to_be(Row::TurnsWhenIdle);
    press(UP);
    expect(explorer().row).to_be(Row::Exit);
    squeeze(1.0, 0.0, 5);
    expect(explorer().row).to_be(Row::Colour);
    expect(explorer().machine.apart).to_be(0.0);
});

it!("lists every part once, under the right line", {
    for config in 0..4 {
        start_with(|explorer| {
            explorer.machine.configure(config);
            for part in 0..PARTS.len() {
                explorer.tree.set_open(Node::Part(part), true);
            }
            (0..10).for_each(|group| explorer.tree.set_open(Node::Group(group), true));
            (0..5).for_each(|set| explorer.tree.set_open(Node::Set(set), true));
        });
        press(DOWN);
        let lines = &explorer().tree.lines;
        let parts = lines.iter().filter(|line| matches!(line.node, Node::Part(_))).count();
        expect(parts).to_be(explorer().machine.order.len() - 1);
        for (i, line) in lines.iter().enumerate() {
            expect(lines.iter().filter(|other| other.node == line.node).count()).to_be(1);
            if let Some(under) = line.under {
                expect(under).to_be_below(i as f32);
                expect(lines[under].depth + 1).to_be(line.depth);
            }
        }
    }
});

it!("scrolls the list with the cursor, and stops at its end", {
    start_with(|_| {});
    press(DOWN);
    press(DOWN);
    press(RIGHT);
    expect(explorer().tree.lines.len()).to_be(12);
    for _ in 0..15 {
        press(DOWN);
        let tree = &explorer().tree;
        expect(tree.top <= tree.at && tree.at < tree.top + ROWS).to_be(true);
    }
    expect(explorer().tree.at).to_be(11);
});

it!("opens the list at the chosen part, and B gives it back", {
    start_with(|explorer| choose(explorer, "laser"));
    press(LEFT);
    expect(explorer().tree.line().depth).to_be(3);
    press(DOWN);
    expect(chosen()).not().to_be("laser");
    press(B);
    expect(chosen()).to_be("laser");
});

it!("slides the view as far as it may, and B brings it back", {
    start_with(|_| {});
    hold(Z);
    push_c_stick(0, -1);
    wait(1200);
    expect(explorer().pan.length()).to_be_near(120);
    expect(chosen()).to_be("");
    release(Z);
    push_c_stick(0, 0);
    wait(2);
    press(B);
    expect(explorer().pan).to_be(place(0, 0, 0));
});

it!("keeps the eye out of the console", {
    for turn in 0..40 {
        start_with(|explorer| {
            explorer.zoom = 0.3;
            explorer.goal.yaw = turn as f32 * 137.0;
            explorer.goal.pitch = 80.0 * (turn as f32 * 21.0).sine();
            explorer.pan = place(60, -50, 40);
        });
        expect((explorer().eye.eye() - place(0, 46, 0)).length()).to_be_above(130);
    }
});

it!("keeps every chosen part clear of the panel", {
    for (number, part) in PARTS.iter().enumerate() {
        start(Explorer::default());
        let mut program = Explorer { still: true, ..Explorer::default() };
        program.machine.configure(PICOLOADER | ADAPTERS);
        if !part.belongs_in(program.machine.config) {
            continue;
        }
        program.choose(Some(number));
        (0..3).for_each(|_| program.step(&Controls::default()));
        let at = program.camera().on_screen(program.machine.middle(number)).expect("it is behind the eye");
        expect(at.x).to_be_above(16);
        expect(at.x).to_be_below(624);
        expect(at.y).to_be_above(7);
        expect(at.y).to_be_below(312);
    }
});

it!("makes a sound for what happens, once", {
    start_with(|_| {});
    hold(X);
    wait(1);
    expect(explorer().signals.has(Effect::XRay)).to_be(true);
    wait(1);
    expect(explorer().signals.has(Effect::XRay)).to_be(false);
});

it!("has room for all words", {
    start_with(|_| {});
    for part in PARTS {
        expect(crate::NAMES.width(format_args!("{}", part.name))).to_be_below(540);
        expect(crate::WORDS.lines(part.about, 544.0).count()).to_be_below(4);
        expect(part.about.chars().all(|c| c == ' ' || crate::WORDS.letter(c).size.0 > 0)).to_be(true);
    }
});
