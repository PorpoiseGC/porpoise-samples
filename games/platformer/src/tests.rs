use super::*;
use crate::{
    hero::{HALF, Hero, Wish},
    level::{Level, SIDE},
    screens::clock,
};
use porpoise::testing::*;

const RUN: Wish = Wish { run: 1.0, jump_now: false, jump_held: false };
const JUMP_NOW: Wish = Wish { run: 0.0, jump_now: true, jump_held: true };
const HOLD: Wish = Wish { run: 0.0, jump_now: false, jump_held: true };
const REST: Wish = Wish { run: 0.0, jump_now: false, jump_held: false };

/// A small room with a hero who stands on the ground.
fn room(text: &str) -> (Level, Hero) {
    let level = Level::from_text(text);
    let mut hero = Hero::new(level.start);
    hero.step(REST, &level);
    (level, hero)
}

const TALL: &str = "\n\n\n\n\n\n\n@\n####";

/// How many pixels a jump goes up when A is held for so many updates.
fn height_of_jump(held: usize) -> f32 {
    let (level, mut hero) = room(TALL);
    let floor = hero.at.y;
    let mut highest = floor;
    hero.step(JUMP_NOW, &level);
    for update in 1..60 {
        hero.step(if update < held { HOLD } else { REST }, &level);
        highest = highest.min(hero.at.y);
    }
    floor - highest
}

/// Walks off a ledge and presses A so many updates after the ground was gone.
fn jumps_after_leaving(updates: u32) -> bool {
    let (level, mut hero) = room("\n\n\n@\n##\n\n\n\n\n");
    while hero.on_ground {
        hero.step(RUN, &level);
    }
    for _ in 1..updates {
        hero.step(RUN, &level);
    }
    hero.step(JUMP_NOW, &level)
}

/// Presses A so many pixels above the ground, holds it, and falls. Says whether a jump began after that.
fn jumps_after_falling(pixels: i32) -> bool {
    let (level, mut hero) = room(TALL);
    hero.at.y -= pixels as f32;
    hero.on_ground = false;
    hero.step(JUMP_NOW, &level);
    while !hero.on_ground {
        hero.step(HOLD, &level);
    }
    (0..10).any(|_| hero.step(HOLD, &level))
}

it!("stands on the ground", {
    let (_, hero) = room(TALL);
    expect(hero.on_ground).to_be(true);
    expect(hero.at.y + HALF.y).to_be_close_to(8 * SIDE);
});

it!("runs, and stops at a wall", {
    let (level, mut hero) = room("\n\n@   #\n#####");
    for _ in 0..120 {
        hero.step(RUN, &level);
    }
    expect(hero.at.x + HALF.x).to_be_close_to(4 * SIDE);
});

it!("jumps higher when A is held", {
    expect(height_of_jump(2)).to_be_less_than(40);
    expect(height_of_jump(30)).to_be_greater_than(3 * SIDE); // three squares, which the level needs
});

it!("does not jump again in the air", {
    let (level, mut hero) = room(TALL);
    expect(hero.step(JUMP_NOW, &level)).to_be(true);
    for _ in 0..10 {
        hero.step(HOLD, &level);
    }
    expect(hero.step(JUMP_NOW, &level)).to_be(false);
});

it!("still jumps just after a ledge, but not later", {
    expect(jumps_after_leaving(1)).to_be(true);
    expect(jumps_after_leaving(5)).to_be(true);
    expect(jumps_after_leaving(8)).to_be(false);
});

it!("remembers a press just before the ground", {
    expect(jumps_after_falling(5)).to_be(true);
});

it!("forgets a press long before the ground", {
    expect(jumps_after_falling(20)).to_be(false);
});

it!("walks with two pictures", {
    let (level, mut hero) = room("\n\n@          \n###########");
    expect(hero.frame()).to_be(0);
    let mut seen = [false; 2];
    for _ in 0..40 {
        hero.step(RUN, &level);
        seen[hero.frame() as usize] = true;
    }
    expect(seen).to_be([true, true]);
});

it!("takes a coin once", {
    start(Play::in_level("\n\n@o\n####"));
    see("0 of 1");
    push_stick(1, 0);
    wait(30);
    see("1 of 1");
    hear(DING);
    expect(current_scene::<Play>().coins).to_be(1);
});

it!("loses a heart on spikes and comes back to the start", {
    start(Play::in_level("\n\n@ ^\n####"));
    let home = current_scene::<Play>().home;
    push_stick(1, 0);
    wait(40);
    push_stick(0, 0);
    expect(count(HEART)).to_be(2);
    hear(OUCH);
    wait(60);
    expect(current_scene::<Play>().hero.at.x).to_be(home.x);
});

it!("loses a heart in a pit", {
    start(Play::in_level("\n\n@\n#"));
    push_stick(1, 0);
    wait(60);
    expect(count(HEART)).to_be(2);
});

it!("comes back at the last flag", {
    start(Play::in_level("\n\n@ F  ^\n#######"));
    push_stick(1, 0);
    wait(70);
    push_stick(0, 0);
    wait(60);
    expect(current_scene::<Play>().hearts).to_be(2);
    expect(current_scene::<Play>().hero.at.x).to_be((2 * SIDE + SIDE / 2) as f32);
});

it!("ends without hearts", {
    let mut play = Play::in_level("\n\n@^\n###");
    play.hearts = 1;
    start(play);
    push_stick(1, 0);
    wait(90);
    see("NO HEARTS LEFT");
    push_stick(0, 0);
    press(A);
    expect(scene_name()).to_be("Play");
});

it!("wins at the golden flag and keeps the best time", {
    let mut play = Play::in_level("\n\n@ G\n####");
    play.updates = 65 * 60; // the run to the flag takes 15 more
    start(play);
    push_stick(1, 0);
    wait(30);
    see("YOU MADE IT");
    see("Your best time so far");
    see("Time 1:05.2");
    push_stick(0, 0);
    press(A);
    see("Best time 1:05.2");

    restart(|| Title);
    see("Best time 1:05.2");
});

it!("keeps the old best time when it was better", {
    start(Won::new(65 * 60, 1, 2));
    see("Time 1:05.0");
    see("Your best time so far");

    go(Won::new(70 * 60, 1, 2));
    wait(2);
    see("Time 1:10.0");
    dont_see("Your best time so far");

    press(A);
    see("Best time 1:05.0");
});

it!("pauses and goes on", {
    start(Play::default());
    wait(30);
    let before = current_scene::<Play>().updates;

    press(START);
    see("Paused");
    wait(100);
    press(A);

    dont_see("Paused");
    let after = current_scene::<Play>().updates;
    expect(after).to_be_greater_than(before).to_be_less_than(before + 10); // the two presses take 8 updates, and the 100 between them do not count
    wait(30);
    expect(current_scene::<Play>().updates).to_be(after + 30);
});

it!("moves the view, but not past the ends", {
    let mut play = Play::default();
    expect(play.view().x).to_be(0.0);
    play.hero.at.x = 1000.0;
    expect(play.view().x).to_be(680.0);
    play.hero.at.x = play.level.width() as f32;
    expect(play.view().x).to_be((play.level.width() - 640) as f32);
});

it!("shows time in minutes, seconds and tenths", {
    expect(clock(0)).to_be("0:00.0");
    expect(clock(65 * 60 + 18)).to_be("1:05.3");
});

// Runs to the right, and jumps when the ground ends or something is in the way. The script in flows/ does the same.
it!("has a level that can be finished", {
    start(Play::default());
    push_stick(1, 0);
    let level = Grid::from_text(LEVEL);
    let is_one_of = |x: i32, y: i32, what: &str| level.get(x, y).is_some_and(|square| what.contains(*square));
    for _ in 0..60 * 60 {
        if scene_name() != "Play" {
            break;
        }
        let hero = &current_scene::<Play>().hero;
        let (x, y) = ((hero.at.x as i32 + 28) / SIDE, (hero.at.y + HALF.y - 1.0) as i32 / SIDE);
        let must_jump = !is_one_of(x, y + 1, "#=") || is_one_of(x, y, "#=^");
        if hero.on_ground && must_jump {
            hold(A);
        } else if hero.speed.y > 0.0 {
            release(A);
        }
        wait(1);
    }
    see("YOU MADE IT");
});
