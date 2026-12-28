use super::*;
use kit::testing::*;
use rules::{copy_trouble, first_row, in_order};

const FERRY: (&str, &str, u32, &str) = ("DFERHB", "ferry", 3, "Night Ferry");
const KITES: (&str, &str, u32, &str) = ("DKITHB", "kites", 1, "Paper Kites");
const LONG_WAIT: u32 = 10; // updates: more than a pretend card needs

fn file(game: &str, name: &str, blocks: u32) -> CardFile {
    CardFile { name: name.into(), game: game.into(), blocks, title: String::new(), about: String::new() }
}

/// Two cards: Ferry and Kites in slot A, Ferry in slot B.
fn start_with_two_cards() {
    with_card_files(Slot::A, 59, 55, &[FERRY, KITES]);
    with_card_files(Slot::B, 59, 56, &[FERRY]);
    start(Browse::default());
    wait(LONG_WAIT);
}

fn choose_kites() {
    press(DOWN);
    press(A);
    see("1 block in slot A");
}

it!("shows the files, the room, and more about the chosen one", {
    start_with_two_cards();
    see("55 of 59 blocks free");
    see("Night Ferry");
    see("Paper Kites");
    see("DFERHB  ferry");
    press(DOWN);
    see("DKITHB  kites");
});

it!("shows the other slot", {
    start_with_two_cards();
    press(R);
    see("56 of 59 blocks free");
    dont_see("Paper Kites");
});

it!("says that it is reading, and when there is no card", {
    start(Browse::default());
    see("Reading the card");
    wait(LONG_WAIT);
    see("There is no memory card in this slot");
    press(A);
    expect(scene()).to_be("Browse");
});

it!("says when a card is empty", {
    with_card_files(Slot::A, 59, 59, &[]);
    start(Browse::default());
    wait(LONG_WAIT);
    see("This card is empty");
});

it!("finds a card that was put in later", {
    start(Browse::default());
    wait(LONG_WAIT);
    with_card_files(Slot::A, 59, 56, &[FERRY]);
    press(X);
    wait(LONG_WAIT);
    see("Night Ferry");
});

it!("deletes only after a yes", {
    start_with_two_cards();
    choose_kites();
    press(DOWN);
    press(A);
    see("Delete this from slot A?");
    expect(card_work().len()).to_be(0);

    press(DOWN);
    press(A);
    wait(LONG_WAIT);
    expect(card_work()).to_be(vec!["Delete ADKITHBkites"]);
    see("Deleted");
    dont_see("Paper Kites");
    see("56 of 59 blocks free");
    hear(GOOD);
});

it!("keeps the file when the first answer is taken, or B is pressed", {
    start_with_two_cards();
    choose_kites();
    press(DOWN);
    press(A);
    see("Delete this");
    press(A);
    see("1 block in slot A");

    press(A);
    see("Delete this");
    press(B);
    press(B);
    expect(scene()).to_be("Browse");
    expect(card_work().len()).to_be(0);
});

it!("copies after a yes", {
    start_with_two_cards();
    choose_kites();
    press(A);
    see("Copy this to slot B?");
    expect(card_work().len()).to_be(0);
    press(DOWN);
    press(A);
    wait(LONG_WAIT);
    expect(card_work()).to_be(vec!["Copy ADKITHBkites"]);
    see("Copied");
    press(R);
    see("Paper Kites");
});

it!("says why a copy failed", {
    start_with_two_cards();
    with_card_work_failing(NoFile::Full);
    choose_kites();
    press(A);
    press(DOWN);
    press(A);
    wait(LONG_WAIT);
    see("It could not be copied. The card is full");
    hear(BAD);
});

it!("does not offer a copy of what is there already", {
    start_with_two_cards();
    press(A);
    see("it is on the other card already");
    press(A);
    see("Delete this");
});

it!("knows when a copy is not possible", {
    let kites = file("DKITHB", "kites", 1);
    let card = |free, files| Ok(CardList { blocks: 59, free, files });

    expect(copy_trouble(&kites, Some(&card(1, vec![])))).to_be(None);
    expect(copy_trouble(&kites, Some(&card(0, vec![])))).to_be(Some("not enough room on the other card"));
    expect(copy_trouble(&kites, Some(&Err(NoFile::NoCard)))).to_be(Some("no card in the other slot"));
    expect(copy_trouble(&kites, None)).to_be(Some("the other card is still being read"));

    let of_another_game = file("DFERHB", "kites", 3);
    expect(copy_trouble(&kites, Some(&card(50, vec![of_another_game])))).to_be(None);
});

it!("sorts the files by title, or by name when there is none", {
    let mut card = CardList { blocks: 59, free: 40, files: vec![file("DEMOHB", "b", 1), file("DEMOHB", "c", 1)] };
    card.files[0].title = "Zebra".to_string();
    let names: Vec<_> = in_order(card).files.into_iter().map(|file| file.name).collect();
    expect(names).to_be(vec!["c", "b"]);
});

it!("scrolls a long list, and stops at both ends", {
    expect(first_row(0, 20, 8)).to_be(0);
    expect(first_row(10, 20, 8)).to_be(6);
    expect(first_row(19, 20, 8)).to_be(12);
    expect(first_row(2, 3, 8)).to_be(0);
});

it!("goes from the first file to the last one", {
    let names: Vec<String> = (1..=20).map(|number| format!("file{number:02}")).collect();
    let files: Vec<_> = names.iter().map(|name| ("DEMOHB", name.as_str(), 1, name.as_str())).collect();
    with_card_files(Slot::A, 59, 39, &files);
    start(Browse::default());
    wait(LONG_WAIT);
    dont_see("file20");
    press(UP);
    see("DEMOHB  file20");
});
