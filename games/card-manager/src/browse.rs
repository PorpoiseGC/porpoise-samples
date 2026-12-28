//! The list of what is on a card.
use crate::{
    ask::FileMenu,
    rules::{Answer, blocks, copy_trouble, explain, first_row, in_order, other, title_of},
    *,
};

const ROWS: usize = 8; // that fit on the screen
const ROW_HEIGHT: f32 = 32.0;
const LIST_TOP: f32 = 78.0;
const SHADE: Colour = rgb(24, 28, 48);

/// One slot, and what is known about its card.
#[derive(Default)]
struct Side {
    reading: Reading<CardList>,
    answer: Option<Answer>,
}

pub struct Browse {
    slot: Slot,
    chosen: usize,
    sides: [Side; 2],
    /// How the last work ended.
    notice: Notice,
}

#[derive(Clone, Copy)]
pub enum Notice {
    Nothing,
    Good(&'static str),
    Bad(&'static str),
}

impl Default for Browse {
    fn default() -> Browse {
        Browse::new(Slot::A, 0, Notice::Nothing)
    }
}

impl Browse {
    pub fn new(slot: Slot, chosen: usize, notice: Notice) -> Browse {
        Browse { slot, chosen, sides: Default::default(), notice }
    }

    pub fn answer(&self, slot: Slot) -> Option<&Answer> {
        self.sides[slot as usize].answer.as_ref()
    }

    /// The files on the card that is shown.
    fn files(&self) -> &[CardFile] {
        match self.answer(self.slot) {
            Some(Ok(card)) => &card.files,
            _ => &[],
        }
    }

    fn read_both_cards(&mut self) {
        for slot in [Slot::A, Slot::B] {
            self.sides[slot as usize] = Side { reading: read_card(slot), answer: None };
        }
    }

    fn take_answers(&mut self) {
        for (slot, side) in [Slot::A, Slot::B].into_iter().zip(&mut self.sides) {
            if let Some(answer) = side.reading.take() {
                log_answer(slot, &answer);
                side.answer = Some(answer.map(in_order));
            }
        }
        // The list may be shorter than before.
        if self.answer(self.slot).is_some() {
            self.chosen = self.chosen.min(self.files().len().saturating_sub(1));
        }
    }

    fn move_by(&mut self, step: i32) {
        let count = self.files().len() as i32;
        if step != 0 && count > 1 {
            self.chosen = (self.chosen as i32 + step).rem_euclid(count) as usize;
            self.notice = Notice::Nothing;
            play(STEP);
        }
    }

    fn change_slot(&mut self) {
        self.slot = other(self.slot);
        self.chosen = 0;
        self.notice = Notice::Nothing;
        play(STEP);
    }

    fn open_menu(&self) {
        if let Some(file) = self.files().get(self.chosen) {
            let trouble = copy_trouble(file, self.answer(other(self.slot)));
            play(CHOOSE);
            open(FileMenu::new(self.slot, self.chosen, file.clone(), trouble));
        }
    }
}

impl Scene for Browse {
    fn enter(&mut self) {
        self.read_both_cards();
        match self.notice {
            Notice::Nothing => {}
            Notice::Good(words) => {
                log!("{words}");
                play(GOOD);
            }
            Notice::Bad(words) => {
                log!("{words}");
                play(BAD);
            }
        }
    }

    fn update(&mut self) {
        self.take_answers();
        self.move_by(menu_y());
        if menu_x() != 0 || pressed(L) || pressed(R) {
            self.change_slot();
        }
        if pressed(X) {
            self.notice = Notice::Nothing;
            self.read_both_cards();
        }
        if pressed(A) {
            self.open_menu();
        }
    }

    fn draw(&self) {
        self.draw_tabs();
        match self.answer(self.slot) {
            None => center!(200, "Reading the card..."),
            Some(Err(problem)) => center!(200, "{}", explain(*problem)),
            Some(Ok(card)) if card.files.is_empty() => center!(200, "This card is empty"),
            Some(Ok(card)) => {
                self.draw_list(&card.files);
                draw_details(&card.files[self.chosen]);
            }
        }
        self.draw_last_line();
    }
}

impl Browse {
    fn draw_tabs(&self) {
        for (slot, x) in [(Slot::A, 40), (Slot::B, 140)] {
            let is_shown = slot == self.slot;
            ink(if is_shown { GOLD } else { GREY });
            text!(x, 30, "Slot {slot:?}");
            if is_shown {
                rectangle(x, 60, 60, 3, GOLD);
            }
        }
        if let Some(Ok(card)) = self.answer(self.slot) {
            ink(WHITE);
            right!(600, 30, "{} of {} blocks free", card.free, card.blocks);
        }
    }

    fn draw_list(&self, files: &[CardFile]) {
        let first = first_row(self.chosen, files.len(), ROWS);
        for (row, (number, file)) in files.iter().enumerate().skip(first).take(ROWS).enumerate() {
            let y = LIST_TOP + row as f32 * ROW_HEIGHT;
            if number == self.chosen {
                rectangle(30, y - 2.0, 580, ROW_HEIGHT - 2.0, SHADE);
            }
            ink(if number == self.chosen { GOLD } else { WHITE });
            text!(40, y, "{}", title_of(file));
            right!(584, y, "{}", file.blocks);
        }
        if files.len() > ROWS {
            draw_scroll_bar(first, files.len());
        }
    }

    fn draw_last_line(&self) {
        match self.notice {
            Notice::Nothing => {
                ink(GREY);
                center!(424, "A  choose    L R  other slot    X  read again");
            }
            Notice::Good(words) => {
                ink(GREEN);
                center!(424, "{words}");
            }
            Notice::Bad(words) => {
                ink(ORANGE);
                center!(424, "{words}");
            }
        }
    }
}

/// How much of the list is on the screen, and which part.
fn draw_scroll_bar(first: usize, count: usize) {
    let height = ROWS as f32 * ROW_HEIGHT;
    let part = height / count as f32;
    rectangle(600, LIST_TOP, 4, height, SHADE);
    rectangle(600, LIST_TOP + first as f32 * part, 4, ROWS as f32 * part, GREY);
}

/// What there is to know about the chosen file.
fn draw_details(file: &CardFile) {
    rectangle(30, 344, 580, 70, SHADE);
    ink(WHITE);
    text!(40, 350, "{}", file.about);
    ink(GREY);
    text!(40, 380, "{}  {}", file.game, file.name);
    right!(600, 380, "{}", blocks(file.blocks));
}

/// For the scripts in `flows`, which wait for these lines.
fn log_answer(slot: Slot, answer: &Answer) {
    match answer {
        Ok(card) => log!("card {slot:?} {}", card.files.len()),
        Err(NoFile::NoCard) => log!("card {slot:?} none"),
        Err(problem) => log!("card {slot:?} {problem:?}"),
    }
}
