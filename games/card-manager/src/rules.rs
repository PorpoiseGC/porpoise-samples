//! What is possible and what is not, and how to say it.
use crate::*;

/// What came back from a card: its files, or why there are none.
pub type Answer = Result<CardList, NoFile>;

pub fn other(slot: Slot) -> Slot {
    match slot {
        Slot::A => Slot::B,
        Slot::B => Slot::A,
    }
}

/// The kit loses all but the first block of a file while it copies, and calls that a success (engine/cards.c, `copy_data`). Until that is repaired, larger files are not copied at all. Then this can go.
pub const MOST_BLOCKS_TO_COPY: u32 = 1;

/// Why this file cannot go to the other card, or nothing when it can. The kit only says that a copy failed, so the reasons are looked for before.
pub fn copy_trouble(file: &CardFile, target: Option<&Answer>) -> Option<&'static str> {
    let card = match target {
        None => return Some("the other card is still being read"),
        Some(Err(_)) => return Some("no card in the other slot"),
        Some(Ok(card)) => card,
    };
    if card.files.iter().any(|there| is_same_file(there, file)) {
        Some("it is on the other card already")
    } else if card.free < file.blocks {
        Some("not enough room on the other card")
    } else if file.blocks > MOST_BLOCKS_TO_COPY {
        Some("only saves of 1 block, for now")
    } else {
        None
    }
}

/// Two games may use the same file name, so the game counts too.
fn is_same_file(a: &CardFile, b: &CardFile) -> bool {
    a.name == b.name && a.game == b.game
}

/// Why a card shows no files.
pub fn explain(problem: NoFile) -> &'static str {
    match problem {
        NoFile::NoCard => "There is no memory card in this slot",
        NoFile::Missing | NoFile::Failed => "This card cannot be read",
    }
}

/// The row at the top of a list of which `rows` fit on the screen. The chosen one stays in the middle where that is possible.
pub fn first_row(chosen: usize, count: usize, rows: usize) -> usize {
    chosen.saturating_sub(rows / 2).min(count.saturating_sub(rows))
}

/// What to call a file. Some have no title.
pub fn title_of(file: &CardFile) -> &str {
    if file.title.is_empty() { &file.name } else { &file.title }
}

pub fn blocks(count: u32) -> String {
    if count == 1 { "1 block".to_string() } else { format!("{count} blocks") }
}

/// The files by title, because a card keeps them in the order in which they happened to find a place.
pub fn in_order(mut card: CardList) -> CardList {
    card.files.sort_by_key(|file| title_of(file).to_lowercase());
    card
}
