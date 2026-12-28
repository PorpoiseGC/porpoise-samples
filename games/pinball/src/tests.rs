use super::*;
use crate::{
    physics::Physics,
    table::{BALL_RADIUS, DRAIN, LANE, Part, TABLE_LEFT, TABLE_RIGHT},
};
use kit::testing::*;

/// The kit's tests can push the stick, but have no word for the shoulder buttons.
fn pull(left: u8, right: u8) {
    kit::sys::console(|console| {
        console.pads[0].l = left;
        console.pads[0].r = right;
    });
}

/// Lets the ball roll without the flippers, and says what it touched.
fn roll(physics: &mut Physics, updates: u32) -> Vec<Part> {
    let mut touched = vec![];
    for _ in 0..updates {
        physics.update([false; 2], |part| touched.push(part));
    }
    touched
}

it!("starts on the title and plays when A is pressed", {
    start(Title);
    see("PINBALL");
    press(A);
    wait(40);
    expect(scene()).to_be("Play");
    see("Hold A,");
});

it!("keeps the ball still in the lane until it is launched", {
    let mut physics = Physics::new();
    roll(&mut physics, 120);
    expect(physics.waits()).to_be(true);
});

it!("launches the ball onto the table, weak or strong", {
    for speed in [7.6, 8.5, 9.6] {
        let mut physics = Physics::new();
        roll(&mut physics, 30);
        physics.launch(speed);
        roll(&mut physics, 150);
        if physics.ball().x > LANE {
            panic!("launched with {speed}, the ball is still in the lane at {:?}", physics.ball());
        }
    }
});

it!("launches with A, held and let go", {
    start(Play::default());
    wait(20);
    hold(A);
    wait(40);
    release(A);
    wait(3);
    hear(LAUNCH);
    expect(the::<Play>().physics.ball().y).to_be_below(420);
});

it!("lifts a flipper with each shoulder button", {
    start(Play::default());
    pull(255, 0);
    wait(10);
    expect(the::<Play>().physics.angle(0)).to_be_near(-28);
    expect(the::<Play>().physics.angle(1)).to_be_near(152);
    hear(FLIP);

    pull(0, 255);
    wait(10);
    expect(the::<Play>().physics.angle(0)).to_be_near(28);
    expect(the::<Play>().physics.angle(1)).to_be_near(208);
});

it!("shoots the ball up with a flipper", {
    let mut physics = Physics::new();
    physics.put_ball(point(262, 395));
    roll(&mut physics, 10);
    let mut highest = physics.ball().y;
    for _ in 0..60 {
        physics.update([true, false], |_| {});
        highest = highest.min(physics.ball().y);
    }
    expect(highest).to_be_below(250);
});

it!("never lets the ball out of the table", {
    let mut physics = Physics::new();
    let mut lost = 0;
    for update in 0..60 * 60 {
        if physics.waits() {
            physics.launch(random(7.6, 9.6));
        }
        let flip = random(0, 9) < 4 && update % 20 < 8;
        physics.update([flip; 2], |_| {});
        let ball = physics.ball();
        let inside = ball.x > TABLE_LEFT && ball.x < TABLE_RIGHT && ball.y > 26.0;
        if !inside {
            panic!("the ball is at {ball:?} after {update} updates");
        }
        if ball.y > DRAIN {
            physics.new_ball();
            lost += 1;
        }
    }
    expect(lost).to_be_above(0);
});

it!("touches a bumper and is thrown back", {
    let mut physics = Physics::new();
    physics.put_ball(point(258, 60));
    let touched = roll(&mut physics, 40);
    expect(touched.contains(&Part::Bumper(0))).to_be(true);
    expect(physics.ball().y).to_be_below(132.0 - BALL_RADIUS);
});

it!("gives points once for one touch", {
    let mut play = Play::default();
    play.touch(Part::Bumper(1));
    play.touch(Part::Bumper(1));
    expect(play.score).to_be(100);
    play.touch(Part::Sling(0));
    expect(play.score).to_be(150);
    play.touch(Part::Wall);
    expect(play.score).to_be(150);
});

it!("gives more for everything when all targets are lit", {
    let mut play = Play::default();
    for number in 0..3 {
        play.touch(Part::Target(number));
    }
    expect(play.score).to_be(3 * 500 + 5000);
    expect(play.targets).to_be([false; 3]);
    play.touch(Part::Bumper(0));
    expect(play.score).to_be(6500 + 200);
});

it!("gives a ball back that is lost right after its launch, and only then", {
    let mut play = Play::default();
    play.physics.put_ball(point(305, 465));
    start(play);
    wait(30);
    see("Have it back");
    expect(the::<Play>().balls).to_be(3);

    let mut play = Play::default();
    play.physics.put_ball(point(305, 300));
    play.since_launch = 60 * 20;
    start(play);
    wait(90);
    expect(the::<Play>().balls).to_be(2);
    see("Ball lost");
});

it!("ends after the last ball and keeps the best score", {
    let mut play = Play::default();
    play.balls = 1;
    play.score = 1234;
    play.since_launch = 60 * 20;
    play.physics.put_ball(point(305, 465));
    start(play);
    wait(60);
    see("GAME OVER");
    see("1234 points");

    restart(Title);
    see("Best score 1234");
});

it!("says when nothing can be kept", {
    start(Over { score: 10 });
    with_card(Card::Missing);
    wait(5);
    see("No memory card");
});
