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

    fn view(&mut self, ui: &mut Ui) {
        ui.sounds(STEP, CHOOSE);
        view_file!(ui, "file-menu");
    }
}

/// The last question. The first row is the safe one.
struct Question {
    work: Work,
}

impl Scene for Question {
    fn update(&mut self) {
        if pressed(B) {
            close();
        }
    }

    fn view(&mut self, ui: &mut Ui) {
        ui.sounds(STEP, CHOOSE);
        let Work { action, slot, file, .. } = &self.work;
        let (no, yes) = match action {
            Action::Copy => ("No, go back", "Yes, copy it"),
            Action::Delete => ("No, keep it", "Yes, delete it for good"),
        };
        view!(ui, <column class="items-center pt-24">
            match action {
                Action::Copy => "Copy this to slot {other(*slot):?}?",
                Action::Delete => "Delete this from slot {slot:?}?",
            }
            <text class="pt-2 text-gold">"{title_of(file)}"</text>
            <column class="w-[400] pt-8">
                <button @press={close()}>"{no}"</button>
                <button @press={self.work()}>"{yes}"</button>
            </column>
            if *action == Action::Delete {
                <text class="pt-6 text-orange">"It cannot be brought back."</text>
            }
        </column>);
    }
}

impl Question {
    fn work(&self) {
        go(Working { work: self.work.clone(), answer: Reading::default() });
    }
}

/// Waits for the card. No button does anything here.
struct Working {
    work: Work,
    answer: Reading<()>,
}

impl Working {
    fn notice(&self, answer: Result<(), NoFile>) -> Notice {
        let done = if self.work.action == Action::Copy { "copied" } else { "deleted" };
        match answer {
            Ok(()) if self.work.action == Action::Copy => Notice::Good("Copied"),
            Ok(()) => Notice::Good("Deleted"),
            Err(why) => Notice::Bad(format!("It could not be {done}. {}", why.words())),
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
            let notice = self.notice(answer);
            go(Browse::new(self.work.slot, self.work.row, notice));
        }
    }

    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="items-center justify-center gap-3">
            if self.work.action == Action::Copy { "Copying..." } else { "Deleting..." }
            <text class="text-orange">"Leave the cards in, and the console on"</text>
        </column>);
    }
}
