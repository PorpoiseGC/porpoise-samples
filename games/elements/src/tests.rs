use super::*;
use porpoise::testing::*;

it!("shows what was pressed, and moves in every direction", {
    start(Elements::default());
    press(A);
    see("Right was pressed"); // it has the autofocus
    press(LEFT);
    press(A);
    see("Left was pressed");
});

it!("opens the door only with the key", {
    start(Elements::default());
    press(DOWN); // passes the door
    press(A);
    press(UP);
    press(A);
    see("The door was pressed");
});

it!("changes values, and keeps the music", {
    start(Elements::default());
    press(R);
    press(A);
    see("Off");
    expect(MUSIC_ON.load()).to_be(false);
    press(DOWN);
    press(RIGHT);
    see("1");
    press(DOWN);
    press(RIGHT);
    see("<  Normal  >");
});

it!("shows a list that grows", {
    start(Elements::default());
    press(L);
    see("There is nothing here yet.");
    press(A);
    see("Row 1");
    dont_see("There is nothing here yet.");
    press(A); // the button stays chosen when a row comes in above it
    see("Row 2");
});
