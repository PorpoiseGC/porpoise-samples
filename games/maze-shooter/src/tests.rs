use super::*;
use crate::{
    creature::{Creature, Kind, in_front},
    level::{Level, middle},
    play::Thing,
};
use porpoise::testing::*;

/// A long hall: a start at the left end, and whatever a test puts in it.
fn hall(middle: &str) -> Play {
    let mut play = Play::in_level(&format!("###########\n#@{middle:<8}#\n###########"));
    play.player.look = 90.0;
    play
}

it!("starts on the title and plays when A is pressed", {
    start(Title);
    see("MAZE SHOOTER");

    press(A);
    wait(40);
    expect(scene_name()).to_be("Play");
    see("Find the key");
});

it!("has a way to the key, and from there to the gate", {
    let level = Level::from_text(CELLAR);
    let start = level.find('@')[0];
    let mut reached = Grid::new(level.squares.width(), level.squares.height(), false);
    let mut open = vec![level::square_of(start)];
    while let Some((x, y)) = open.pop() {
        if level.squares.get(x, y).is_none_or(|square| level.stops(*square)) || reached.get(x, y) == Some(&true) {
            continue;
        }
        reached.set(x, y, true);
        open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    for (x, y, square) in level.squares.iter().filter(|(_, _, square)| "kchsb".contains(**square)) {
        if reached.get(x, y) != Some(&true) {
            panic!("nobody gets to the {square} at {x}, {y}");
        }
    }
    let (x, y) = level::square_of(level.find('G')[0]);
    expect(reached.get(x, y - 1)).to_be(Some(&true));
});

it!("walks where it looks, and not through walls", {
    start(hall(""));

    push_stick(0, -1);
    wait(60);
    expect(current_scene::<Play>().player.at.x).to_be_close_to(middle(1, 1).x + 60.0 * 0.125);

    wait(600);
    expect(current_scene::<Play>().player.at.x).to_be_less_than(40);
    expect(current_scene::<Play>().player.at.x).to_be_greater_than(38);
});

it!("turns a quarter with the D-pad", {
    start(hall(""));

    press(LEFT);
    wait(20);
    expect(current_scene::<Play>().player.look).to_be_close_to(0);
});

it!("shoots what is in front, three times for a slime", {
    start(hall("     s"));
    for shots in 1..=3 {
        expect(current_scene::<Play>().creatures.len()).to_be(1);
        press(A);
        wait(20);
        expect(current_scene::<Play>().player.crystals).to_be(12 - shots);
    }
    expect(current_scene::<Play>().creatures.len()).to_be(0);
    hear(SPLAT);
});

it!("hits the nearest one, and nothing behind a wall", {
    let level = Level::from_text("#######\n#@ s s#\n#######");
    let from = level.find('@')[0];
    let slimes = Creature::all_in(&level);
    expect(in_front(&slimes, &level, from, vec2(1, 0))).to_be(Some(0));
    expect(in_front(&slimes, &level, from, vec2(-1, 0))).to_be(None);

    let level = Level::from_text("#######\n#@# s #\n#######");
    expect(in_front(&Creature::all_in(&level), &level, from, vec2(1, 0))).to_be(None);
});

it!("cannot shoot without crystals", {
    let mut play = hall("     b");
    play.player.crystals = 0;
    start(play);

    press(A);
    see("The wand is empty");
    hear(EMPTY);
    expect(current_scene::<Play>().creatures.len()).to_be(1);
});

it!("picks up crystals and hearts, but no more hearts than fit", {
    start(hall("ch"));
    push_stick(0, -1);
    wait(70);
    expect(current_scene::<Play>().player.crystals).to_be(18);
    expect(current_scene::<Play>().player.lives).to_be(4);

    let mut full = hall("h");
    full.player.lives = 5;
    start(full);
    push_stick(0, -1);
    wait(70);
    expect(current_scene::<Play>().things.len()).to_be(1);
});

it!("wakes creatures that see the player, and only those", {
    let mut slime = Creature::new(Kind::Slime, middle(4, 1));
    let level = Level::from_text("#######\n#@#   #\n#######");
    slime.update(&level, middle(1, 1));
    expect(slime.awake).to_be(false);
    slime.update(&level, middle(3, 1));
    expect(slime.awake).to_be(true);
});

it!("loses a life for a bite, with time to get away", {
    let mut play = hall("s");
    play.player.at = play.creatures[0].at;
    start(play);
    wait(10);
    expect(current_scene::<Play>().player.lives).to_be(2);
    hear(OUCH);
    wait(70);
    expect(current_scene::<Play>().player.lives).to_be(1);
    wait(120);
    expect(scene_name()).to_be("Lost");
    see("SLIMED!");
});

it!("keeps the gate shut without the key", {
    start(hall("GE"));
    push_stick(0, -1);
    wait(120);
    see("The gate is locked");
    expect(scene_name()).to_be("Play");
});

it!("opens the gate with the key, and keeps the fastest time", {
    start(hall("  kGE"));
    push_stick(0, -1);
    wait(80);
    expect(current_scene::<Play>().things.iter().filter(|(thing, _)| *thing == Thing::Key).count()).to_be(0);
    see("The key!");
    wait(200);
    expect(scene_name()).to_be("Won");
    hear(FANFARE);
    see("Fastest way out: 0:0");

    restart(|| Title);
    see("Fastest way out: 0:0");
});

it!("shows only what was seen on the map", {
    start(hall(""));
    wait(1);
    expect(current_scene::<Play>().map.has(1, 1)).to_be(true);
    expect(current_scene::<Play>().map.has(8, 1)).to_be(false);
});

it!("waits in the pause menu", {
    start(hall("     s"));
    wait(30);
    let before = current_scene::<Play>().updates;

    press(START);
    see("Paused");
    wait(60);
    press(A);

    dont_see("Paused");
    let after = current_scene::<Play>().updates;
    expect(after).to_be_greater_than(before).to_be_less_than(before + 10); // the two presses take 8 updates, and the 60 between them do not count
    wait(30);
    expect(current_scene::<Play>().updates).to_be(after + 30);
});

it!("says when there is no controller", {
    start(Title);
    without_controller();
    wait(40);
    see("Plug a controller into port 1");
});
