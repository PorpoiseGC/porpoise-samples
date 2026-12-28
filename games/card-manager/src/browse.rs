//! The list of what is on a card.
use crate::{
    ask::FileMenu,
    rules::{Answer, blocks, copy_trouble, explain, in_order, other, title_of},
    *,
};

const SHADE: Colour = rgb(24, 28, 48);

/// One slot, and what is known about its card.
#[derive(Default)]
struct Side {
    reading: Reading<CardList>,
    answer: Option<Answer>,
}

pub struct Browse {
    slot: Slot,
    /// The row that is chosen when the list opens.
    first: usize,
    sides: [Side; 2],
    /// How the last work ended.
    notice: Notice,
}

pub enum Notice {
    Nothing,
    Good(&'static str),
    Bad(String),
}

impl Default for Browse {
    fn default() -> Browse {
        Browse::new(Slot::A, 0, Notice::Nothing)
    }
}

impl Browse {
    pub fn new(slot: Slot, first: usize, notice: Notice) -> Browse {
        Browse { slot, first, sides: Default::default(), notice }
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
    }

    fn change_slot(&mut self) {
        self.slot = other(self.slot);
        self.first = 0;
        self.notice = Notice::Nothing;
        play(STEP);
    }

    fn open_menu(&self, row: usize) {
        if let Some(file) = self.files().get(row) {
            let trouble = copy_trouble(file, self.answer(other(self.slot)));
            open(FileMenu::new(self.slot, row, file.clone(), trouble));
        }
    }
}

impl Scene for Browse {
    fn enter(&mut self) {
        self.read_both_cards();
        match &self.notice {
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
        if menu_x() != 0 || pressed(L) || pressed(R) {
            self.change_slot();
        }
        if menu_y() != 0 {
            self.notice = Notice::Nothing;
        }
        if pressed(X) {
            self.notice = Notice::Nothing;
            self.read_both_cards();
        }
    }

    fn view(&mut self, ui: &mut Ui) {
        ui.sounds(STEP, CHOOSE);
        ui.key(self.slot as usize);
        let chosen = ui.focused();
        view!(ui, <column class="px-[30] pt-[28] pb-6 gap-2">
            <row class="px-[10] gap-10 h-10">
                <Tab slot={Slot::A} shown={self.slot} />
                <Tab slot={Slot::B} shown={self.slot} />
                <space class="flex-1" />
                if let Some(Ok(card)) = self.answer(self.slot) {
                    "{card.free} of {card.blocks} blocks free"
                }
            </row>
            match self.answer(self.slot) {
                None => <Message words="Reading the card..." />,
                Some(Err(problem)) => <Message words={explain(*problem)} />,
                Some(Ok(card)) if card.files.is_empty() => <Message words="This card is empty" />,
                Some(Ok(card)) => {
                    <column class="flex-1 overflow-y-auto">
                        for (number, file) in card.files.iter().enumerate() {
                            <button class="h-8 pl-[10] pr-[26] focus:bg-(SHADE)"
                                autofocus={number == self.first} @press={self.open_menu(number)}>
                                <text class="flex-1 text-left truncate">"{title_of(file)}"</text>
                                "{file.blocks}"
                            </button>
                        }
                    </column>
                    <Details file={&card.files[chosen.min(card.files.len() - 1)]} />
                }
            }
            match &self.notice {
                Notice::Nothing => <text class="text-center text-grey">"A  choose    L R  other slot    X  read again"</text>,
                Notice::Good(words) => <text class="text-center text-green">"{words}"</text>,
                Notice::Bad(words) => <text class="text-center text-orange">"{words}"</text>,
            }
        </column>);
    }
}

struct Tab {
    slot: Slot,
    shown: Slot,
}
impl Tab {
    fn view(&self, ui: &mut Ui) {
        view!(ui, <column class="pb-1 text-grey border-gold" @class(["text-gold border-b-3" => self.slot == self.shown])>
            "Slot {self.slot:?}"
        </column>);
    }
}

/// In place of the list.
struct Message<'a> {
    words: &'a str,
}
impl Message<'_> {
    fn view(&self, ui: &mut Ui) {
        view!(ui, <column class="flex-1 justify-center text-center">"{self.words}"</column>);
    }
}

/// What there is to know about the chosen file.
struct Details<'a> {
    file: &'a CardFile,
}
impl Details<'_> {
    fn view(&self, ui: &mut Ui) {
        let CardFile { about, game, name, .. } = self.file;
        view!(ui, <column class="px-[10] py-[6] bg-(SHADE)">
            <text class="truncate">"{about}"</text>
            <row class="text-grey justify-between">
                "{game}  {name}"
                "{blocks(self.file.blocks)}"
            </row>
        </column>);
    }
}

/// For the scripts in `flows`, which wait for these lines.
fn log_answer(slot: Slot, answer: &Answer) {
    match answer {
        Ok(card) => log!("card {slot:?} {}", card.files.len()),
        Err(NoFile::NoCard) => log!("card {slot:?} none"),
        Err(problem) => log!("card {slot:?} {problem:?}"),
    }
}
