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
    for seed in 0..100 {
        for rock in &Game::from_seed(2, seed).rocks {
            let gap = rock.at.length();
            assert!(gap >= 6.0, "with seed {seed} a rock starts {gap} from the ship");
        }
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

it!("plays without an SD card", {
    start(Loading::default());

    wait(40);

    expect(scene_name()).to_be("Play");
    expect(current_scene::<Play>().sky.is_none()).to_be(true);
});

it!("draws the sky from the SD card behind the game", {
    with_file("backdrop.bin", &[0x55; 512 * 512 * 2]);
    start(Loading::default());

    wait(40);

    expect(scene_name()).to_be("Play");
    let sky = current_scene::<Play>().sky.as_ref().expect("the file on the card was not used");
    expect(count(sky.image())).to_be(1);
});
