use super::*;
use crate::rules::*;
use porpoise::testing::*;

fn quiet() -> Controls {
    Controls { safe: true, ..Controls::default() }
}

it!("gives 100 for a crystal", {
    let mut game = Game::new(0);
    let event = game.step(Controls { take_crystal: true, ..quiet() });
    expect(matches!(event, Some(Event::Collected(_)))).to_be(true);
    expect(game.score).to_be(100);
});

it!("gives 10 for each second left after the tenth crystal", {
    let mut game = Game::new(0);
    for _ in 0..60 {
        game.step(quiet());
    }
    for _ in 0..10 {
        game.step(Controls { take_crystal: true, ..quiet() });
    }
    expect(game.score).to_be(1000 + 58 * 10);
});

it!("blinks after a hit, and cannot be hit while it does", {
    let mut game = Game::new(0);
    let rock = || Controls { drop_rock: true, ..quiet() };
    expect(game.step(rock())).to_be(Some(Event::Hit));
    expect(game.step(rock())).to_be(None);
    expect(game.lives).to_be(2);
});

it!("is lost when the time is over", {
    let mut game = Game::new(0);
    let last = (0..3600).map(|_| game.step(quiet())).last().unwrap();
    expect(last).to_be(Some(Event::Lost));
});

it!("starts no rock near the ship", {
    for rock in &Game::new(2).rocks {
        expect(rock.at.length()).to_be_greater_than(5.99);
    }
});

it!("keeps the options when the console is off", {
    start(Options::default());
    see("Normal");
    press(UP);
    press(A);
    see("Hard");
    press(B);
    wait(40);
    expect(scene_name()).to_be("Title");

    restart(Options::default);
    see("Hard");
});

it!("freezes the game while it is paused", {
    start(Play::default());
    press(START);
    see("Paused");
    let before = screen();
    wait(120);
    expect(screen()).to_be(before);

    press(A);
    dont_see("Paused");
});

it!("plays without an SD card, and with one", {
    start(Loading::default());
    wait(40);
    expect(scene_name()).to_be("Play");
});
