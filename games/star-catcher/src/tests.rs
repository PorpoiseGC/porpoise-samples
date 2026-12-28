use super::*;
use porpoise::testing::*;

fn a_game_with(change: impl Fn(&mut Play)) {
    let mut play = Play::default();
    change(&mut play);
    start(play);
}

it!("starts on the title and plays when A is pressed", {
    start(Title);
    see("STAR CATCHER");

    press(A);
    expect(scene()).to_be("Play");
});

it!("gives a point for a star", {
    a_game_with(|play| play.stars = vec![play.ship]);

    wait(1);
    see("Stars 1");
    hear(COIN);
});

it!("takes a life for a rock", {
    a_game_with(|play| play.rocks = vec![play.ship]);

    wait(1);
    expect(the::<Play>().lives).to_be(2);
    expect(count(HEART)).to_be(2);
    hear(CRASH);
});

it!("flies where the stick points, and never off the screen", {
    start(Play::default());

    push_stick(1, 0);
    wait(10);
    expect(the::<Play>().ship.x).to_be_above(320);

    wait(300);
    expect(the::<Play>().ship.x).to_be(620.0);
});

it!("ends without lives and keeps the best score", {
    a_game_with(|play| {
        play.score = 12;
        play.lives = 1;
        play.rocks = vec![play.ship];
    });

    wait(1);
    see("You caught 12 stars");

    press(A);
    see("Best score 12");

    restart(|| Title);
    see("Best score 12");
});

it!("tells the player when nothing can be kept", {
    a_game_with(|play| {
        play.score = 12;
        play.lives = 1;
        play.rocks = vec![play.ship];
    });
    with_card(Card::Missing);

    wait(5);
    see("No memory card");
});

it!("keeps the best score on a real memory card", in_dolphin, {
    a_game_with(|play| {
        play.score = 12;
        play.lives = 1;
    });
    looks_like("one life left");

    step("A rock hits the ship");
    the_mut::<Play>().rocks = vec![the::<Play>().ship];
    wait(1);
    see("You caught 12 stars");
    hear(CRASH);

    step("The console is switched off and on");
    restart(|| Title);
    see("Best score 12");
    looks_like("title with a best score");
});
