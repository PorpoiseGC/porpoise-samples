//! What to do with a file, the question before it is done, and the wait while it is done.
use crate::{
    browse::{Browse, Notice},
    rules::{blocks, other, title_of},
    *,
};

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Copy,
    Delete,
}

/// A piece of work, with where the list was so that it can come back there.
#[derive(Clone)]
struct Work {
    action: Action,
    slot: Slot,
    row: usize,
    file: CardFile,
}

/// Copy or delete?
pub struct FileMenu {
    slot: Slot,
    row: usize,
    file: CardFile,
    copy_trouble: Option<&'static str>,
}

impl FileMenu {
    pub fn new(slot: Slot, row: usize, file: CardFile, copy_trouble: Option<&'static str>) -> FileMenu {
        FileMenu { slot, row, file, copy_trouble }
    }

    fn ask(&self, action: Action) {
        let work = Work { action, slot: self.slot, row: self.row, file: self.file.clone() };
        open(Question { work });
    }
}

impl Scene for FileMenu {
    fn update(&mut self) {
        if pressed(B) {
            close();
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.sounds(STEP, CHOOSE);
        if menu.button_if(self.copy_trouble.is_none(), format!("Copy to slot {:?}", other(self.slot))) {
            self.ask(Action::Copy);
        }
        if menu.button("Delete") {
            self.ask(Action::Delete);
        }
        if menu.button("Back") {
            close();
        }
    }

    fn draw(&self) {
        ink(GOLD);
        center!(130, "{}", title_of(&self.file));
        ink(GREY);
        center!(162, "{} in slot {:?}", blocks(self.file.blocks), self.slot);
        if let Some(trouble) = self.copy_trouble {
            center!(350, "No copy: {trouble}");
        }
    }
}

/// The last question. The first row is the safe one.
struct Question {
    work: Work,
}

impl Scene for Question {
    /// For the scripts in `flows`, so that they never say yes to the wrong file.
    fn enter(&mut self) {
        let words = if self.work.action == Action::Copy { "copy" } else { "delete" };
        log!("may I {words} {}", self.work.file.name);
    }

    fn update(&mut self) {
        if pressed(B) {
            close();
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.sounds(STEP, CHOOSE);
        let (no, yes) = match self.work.action {
            Action::Copy => ("No, go back", "Yes, copy it"),
            Action::Delete => ("No, keep it", "Yes, delete it for good"),
        };
        if menu.button(no) {
            close();
        }
        if menu.button(yes) {
            go(Working { work: self.work.clone(), answer: Reading::default() });
        }
    }

    fn draw(&self) {
        let Work { action, slot, file, .. } = &self.work;
        match action {
            Action::Copy => center!(100, "Copy this to slot {:?}?", other(*slot)),
            Action::Delete => center!(100, "Delete this from slot {slot:?}?"),
        }
        ink(GOLD);
        center!(140, "{}", title_of(file));
        if *action == Action::Delete {
            ink(ORANGE);
            center!(320, "It cannot be brought back.");
        }
    }
}

/// Waits for the card. No button does anything here.
struct Working {
    work: Work,
    answer: Reading<()>,
}

impl Working {
    fn notice(&self, worked: bool) -> Notice {
        match (self.work.action, worked) {
            (Action::Copy, true) => Notice::Good("Copied"),
            (Action::Copy, false) => Notice::Bad("It could not be copied"),
            (Action::Delete, true) => Notice::Good("Deleted"),
            (Action::Delete, false) => Notice::Bad("It could not be deleted"),
        }
    }
}

impl Scene for Working {
    fn enter(&mut self) {
        let Work { action, slot, file, .. } = &self.work;
        self.answer = match action {
            Action::Copy => copy_to_other_slot(*slot, file),
            Action::Delete => delete(*slot, file),
        };
    }

    fn update(&mut self) {
        if let Some(answer) = self.answer.take() {
            let notice = self.notice(answer.is_ok());
            go(Browse::new(self.work.slot, self.work.row, notice));
        }
    }

    fn draw(&self) {
        let words = if self.work.action == Action::Copy { "Copying..." } else { "Deleting..." };
        center!(190, "{words}");
        ink(ORANGE);
        center!(230, "Leave the cards in, and the console on");
    }
}
