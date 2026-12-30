use super::*;
use crate::{
    physics::Physics,
    rules::{News, Rules, SHIPS, TASKS},
    screens::BEST,
    table::{BALL_RADIUS, DRAIN, Part},
};
use porpoise::testing::*;

const LONG_AFTER_LAUNCH: u32 = 60 * 20;

fn physics() -> Physics {
    Physics::new(own_table())
}

/// Lets the ball roll without the flippers, and says what it touched.
fn roll(physics: &mut Physics, updates: u32) -> Vec<Part> {
    let mut touched = vec![];
    for _ in 0..updates {
        physics.update([false; 2], |part, _| touched.push(part));
    }
    touched
}

/// A player who lifts a flipper when a ball is near it, a little early or late. `look` sees the table after every update. Says which parts were reached.
fn play_for(minutes: u32, mut look: impl FnMut(&Physics)) -> Vec<Part> {
    let mut physics = physics();
    let mut reached = vec![];
    let mut late = [0; 2];
    for _ in 0..minutes * 60 * 60 {
        if physics.waits() {
            physics.launch(random(7.6, 9.8));
        }
        let table = own_table();
        for (side, wait) in late.iter_mut().enumerate() {
            let pivot = table.flippers[side];
            let inner = if side == 0 { 1.0 } else { -1.0 };
            let is_near = physics.balls.iter().any(|ball| {
                let along = (ball.at.x - pivot.x) * inner;
                along > 8.0 && along < 52.0 && ball.at.y > 396.0 && ball.at.y < 446.0
            });
            *wait = if *wait > 0 {
                *wait - 1
            } else if is_near {
                random(10, 20)
            } else {
                0
            };
        }
        physics.update(late.map(|wait| wait > 0 && wait < 10), |part, _| reached.push(part));
        look(&physics);
        if physics.take_lost_balls() > 0 {
            physics.new_ball();
        }
    }
    reached
}

/// Touches the parts that the task of this ship asks for, until it is done.
fn do_task(rules: &mut Rules, ship: usize) -> Option<News> {
    let parts = [
        &[Part::Bumper(0)][..],
        &[Part::Buoy(0), Part::Buoy(1), Part::Buoy(2)],
        &[Part::Spinner],
        &[Part::Bridge],
        &[Part::Letter(0), Part::Letter(1), Part::Letter(2)],
        &[Part::Bridge, Part::Harbour],
    ];
    for _ in 0..20 {
        for part in parts[ship] {
            let news = rules.touch(*part);
            if matches!(news, Some(News::ShipHome | News::Storm)) {
                return news;
            }
        }
    }
    None
}

fn on_the_last_ball(score: i32) -> Play {
    let mut play = Play::default();
    play.balls = 1;
    play.since_launch = LONG_AFTER_LAUNCH;
    play.rules.score = score;
    play.physics.put_ball(vec2(309, 468));
    play
}

it!("starts on the title and plays when A is pressed", {
    start(Title::default());
    see("STORM HARBOUR");
    press(A);
    wait(40);
    expect(scene_name()).to_be("Play");
    see("Hold A,");
});

it!("keeps the ball still in the lane until it is launched", {
    let mut physics = physics();
    roll(&mut physics, 120);
    expect(physics.waits()).to_be(true);
});

it!("launches the ball onto the table, weak or strong", {
    for speed in [7.6, 8.5, 9.8] {
        let mut physics = physics();
        roll(&mut physics, 30);
        physics.launch(speed);
        roll(&mut physics, 150);
        assert!(physics.balls[0].at.x < own_table().lane(), "with {speed} the ball is still in the lane");
    }
});

it!("lifts a flipper with each shoulder button", {
    start(Play::default());
    pull_triggers(1, 0);
    wait(10);
    expect(current_scene::<Play>().physics.angle(0)).to_be_close_to(-28);
    expect(current_scene::<Play>().physics.angle(1)).to_be_close_to(152);
    hear(FLIP);
});

it!("lets a player reach every part", {
    let reached = play_for(20, |_| ());
    let times = |wanted: fn(&Part) -> bool| reached.iter().filter(|part| wanted(part)).count();
    let all = [
        ("bridge", times(|part| *part == Part::Bridge)),
        ("harbour", times(|part| *part == Part::Harbour)),
        ("spinner", times(|part| *part == Part::Spinner)),
        ("letters", times(|part| matches!(part, Part::Letter(_)))),
        ("buoys", times(|part| matches!(part, Part::Buoy(_)))),
        ("bumpers", times(|part| matches!(part, Part::Bumper(_)))),
        ("left side", times(|part| *part == Part::Outside(0))),
        ("right side", times(|part| *part == Part::Outside(1))),
    ];
    for (name, times) in all {
        assert!(times >= 1, "the {name} was never reached in 20 minutes: {all:?}");
    }
});

it!("never lets a ball out of the table", {
    play_for(20, |physics| {
        for ball in &physics.balls {
            let inside = ball.at.x > 145.0 && ball.at.x < 505.0 && ball.at.y > 18.0;
            assert!(inside, "a ball left the table at {:?}", ball.at);
        }
    });
});

it!("never lets a ball lie still", {
    let mut still = 0;
    play_for(20, |physics| {
        still = if physics.waits() || physics.balls[0].speed.length() > 0.05 { 0 } else { still + 1 };
        assert!(still < 180, "a ball lies still at {:?}", physics.balls[0].at);
    });
});

it!("takes a fast ball over the bridge, and lets a slow one roll back", {
    for (speed, goes_across) in [(7.5, true), (3.0, false)] {
        let mut physics = physics();
        physics.put_ball(own_table().bridge[0] + vec2(0, 18));
        physics.give_speed(0, vec2(0, -speed));
        let touched = roll(&mut physics, 150);
        expect(touched.contains(&Part::Bridge)).to_be(goes_across);
        expect(physics.balls[0].is_on_bridge()).to_be(false);
    }
});

it!("keeps a ball in the harbour for a moment, and lets it go again", {
    let mut physics = physics();
    let harbour = own_table().harbour;
    physics.put_ball(harbour + vec2(0, -6));
    expect(roll(&mut physics, 5)).to_be(vec![Part::Harbour]);
    expect(physics.balls[0].at).to_be(harbour);
    roll(&mut physics, 100);
    expect(physics.balls[0].at.near(harbour, 20)).to_be(false);
});

it!("touches a bumper and is thrown back", {
    let mut physics = physics();
    let bumper = own_table().bumpers[0];
    physics.put_ball(bumper + vec2(3, -50));
    let touched = roll(&mut physics, 40);
    expect(touched.contains(&Part::Bumper(0))).to_be(true);
    expect(physics.balls[0].at.y).to_be_less_than(bumper.y - BALL_RADIUS);
});

it!("gives points once for one touch", {
    let mut play = Play::default();
    play.touch(Part::Bumper(1), vec2(0, 0));
    play.touch(Part::Bumper(1), vec2(0, 0));
    expect(play.rules.score).to_be(100);
    play.touch(Part::Wall, vec2(0, 0));
    expect(play.rules.score).to_be(100);
});

it!("counts for more after S E A", {
    let mut rules = Rules::default();
    rules.touch(Part::Letter(0));
    rules.touch(Part::Letter(0));
    rules.touch(Part::Letter(1));
    expect(rules.touch(Part::Letter(2))).to_be(Some(News::Letters));
    expect(rules.score).to_be(3 * 500 + 5000);
    rules.touch(Part::Bumper(0));
    expect(rules.score).to_be(6500 + 2 * 100);
});

it!("moves the lit letters with the flippers", {
    let mut rules = Rules { letters: [true, false, false], ..Rules::default() };
    rules.turn_letters(true);
    expect(rules.letters).to_be([false, true, false]);
    rules.turn_letters(false);
    rules.turn_letters(false);
    expect(rules.letters).to_be([false, false, true]);
});

it!("brings all ships home one after the other, and then the storm", {
    let mut rules = Rules::default();
    for (ship, task) in TASKS.iter().enumerate() {
        expect(rules.touch(Part::Harbour)).to_be(Some(News::TaskBegins));
        expect(rules.task().map(|task| task.words)).to_be(Some(task.words));
        let news = do_task(&mut rules, ship);
        expect(news).to_be(Some(if ship + 1 < SHIPS { News::ShipHome } else { News::Storm }));
    }
    expect(rules.storm).to_be(true);
    let before = rules.score;
    rules.touch(Part::Sling(0));
    expect(rules.score - before).to_be(50 * rules.times * 2);
});

it!("sends the ship away when time is up", {
    let mut rules = Rules::default();
    rules.touch(Part::Harbour);
    let news = (0..60 * 80).find_map(|_| rules.update());
    expect(news).to_be(Some(News::TaskMissed));
    expect(rules.task().is_none()).to_be(true);
    expect(rules.ships).to_be(0);
});

it!("brings two more balls with the storm, and ends it with the last but one", {
    let mut play = Play::default();
    play.rules.ships = SHIPS - 1;
    play.rules.touch(Part::Harbour);
    play.rules.left = 1;
    play.physics.put_ball(vec2(309, 120));
    play.touch(Part::Bridge, vec2(0, 0));
    start(play);
    see("STORM!");
    wait(170);
    let play = current_scene::<Play>();
    expect(play.physics.balls.len()).to_be_greater_than(1);
    let updates = (0..60 * 60).find(|_| {
        wait(1);
        !current_scene::<Play>().rules.storm
    });
    expect(updates.is_some()).to_be(true);
});

it!("throws the ball back once on the left side", {
    let mut play = Play::default();
    play.physics.put_ball(vec2(164, 400));
    play.since_launch = LONG_AFTER_LAUNCH;
    start(play);
    wait(25);
    see("Saved!");
    expect(current_scene::<Play>().physics.balls[0].at.y).to_be_less_than(420);
    expect(current_scene::<Play>().rules.left_is_safe).to_be(false);
});

it!("tilts when the table is pushed too often", {
    let mut play = Play::default();
    play.physics.put_ball(vec2(309, 90));
    start(play);
    press(B);
    see("Counts");
    dont_see("TILT");
    press(B);
    press(B);
    see("TILT");
    pull_triggers(1, 1);
    wait(5);
    expect(current_scene::<Play>().physics.angle(0)).to_be_close_to(28);
});

it!("gives a ball back once when it is lost right after its launch", {
    let mut play = Play::default();
    play.physics.put_ball(vec2(309, 468));
    start(play);
    wait(30);
    see("Have it back");
    expect(current_scene::<Play>().balls).to_be(3);
    wait(30);
    hold(A);
    wait(40);
    release(A);
    for _ in 0..60 * 30 {
        wait(1);
        if current_scene::<Play>().balls < 3 {
            break;
        }
    }
    expect(current_scene::<Play>().balls).to_be(2); // nobody flipped, and it came back only once
});

it!("gives no ball back that is lost long after its launch", {
    let mut play = Play::default();
    play.since_launch = LONG_AFTER_LAUNCH;
    play.physics.put_ball(vec2(309, 468));
    start(play);
    wait(60);
    expect(current_scene::<Play>().balls).to_be(2);
    see("Ball lost");
});

it!("ends after the last ball and keeps the best score", {
    start(on_the_last_ball(1234));
    wait(60);
    see("GAME OVER");
    see("1234 points");
    restart(Title::default);
    see("Best score 1234");
    expect(BEST.load()).to_be(1234);
});

it!("says when nothing can be kept", {
    start(Over { score: 10 });
    with_card(CardStatus::Missing);
    wait(5);
    see("No memory card");
});

it!("uses a table from the card", {
    with_file("storm-harbour/layout.txt", LAYOUT.replace("bumper 309,200", "bumper 309,210").as_bytes());
    start(Title::default());
    wait(5);
    press(A);
    wait(40);
    expect(current_scene::<Play>().table.bumpers[2].y).to_be(210.0);
});

it!("says what is wrong with a table from the card", {
    with_file("storm-harbour/layout.txt", b"wall 1,2 3,4\nwhale 5,6\n");
    start(Title::default());
    wait(5);
    see("Line 2 makes no sense");
});

it!("loses a ball below the flippers", {
    let mut physics = physics();
    physics.put_ball(vec2(309, DRAIN - 4.0));
    roll(&mut physics, 30);
    expect(physics.take_lost_balls()).to_be(1);
    expect(physics.balls.is_empty()).to_be(true);
});
