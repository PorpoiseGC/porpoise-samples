//! Chooses a program: our own ones, or files in the folder `chip8` of an SD card.
use crate::{runner::refuse, *};

const FOLDER: &str = "chip8/";
const ON_A_PAGE: usize = 5;

/// CATCH and BOUNCE are the files in `assets`. make_programs.py writes them.
const OUR_OWN: [(&str, &[u8]); 2] = [("Catch", CATCH), ("Bounce", BOUNCE)];

pub struct Picker {
    names: Reading<Vec<String>>,
    files: Vec<String>,
    page: usize,
    /// The file that is being read, and its name.
    file: Reading,
    wanted: String,
    /// What to tell about the card.
    note: String,
}

impl Default for Picker {
    fn default() -> Picker {
        Picker {
            names: read_folder(FOLDER),
            files: vec![],
            page: 0,
            file: Reading::default(),
            wanted: String::new(),
            note: "Looking at the SD card...".to_owned(),
        }
    }
}

impl Picker {
    fn receive_names(&mut self, answer: Result<Vec<String>, NoFile>) {
        self.files = programs_in(answer.as_deref().unwrap_or_default());
        self.note = match answer {
            Err(NoFile::NoCard) => "No SD card. More programs can come from one".to_owned(),
            Err(NoFile::Failed) => "The SD card cannot be read".to_owned(),
            _ if self.files.is_empty() => format!("Put files that end in .ch8 in the folder {FOLDER} of the card"),
            _ => format!("From the SD card: {} programs", self.files.len()),
        };
        log!("files {}", self.files.len());
    }

    fn receive_program(&mut self, answer: Result<Vec<u8>, NoFile>) {
        match answer {
            Ok(program) => match refuse(&program) {
                Some(why) => self.note = why,
                None => go(Runner::new(name_of(&self.wanted), &program)),
            },
            Err(_) => self.note = format!("{} cannot be read", self.wanted),
        }
        log!("read {}", self.wanted);
    }

    fn pages(&self) -> usize {
        self.files.len().div_ceil(ON_A_PAGE)
    }
}

impl Scene for Picker {
    fn enter(&mut self) {
        stop_music();
    }

    fn update(&mut self) {
        if let Some(answer) = self.names.take() {
            self.receive_names(answer);
        }
        if let Some(answer) = self.file.take() {
            self.receive_program(answer);
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(140);
        for (name, program) in OUR_OWN {
            if menu.button(name) {
                go(Runner::new(name, program));
            }
        }
        menu.note(&self.note);
        let first = self.page * ON_A_PAGE;
        for file in self.files.iter().skip(first).take(ON_A_PAGE) {
            if menu.button(name_of(file)) {
                self.file = read_file(&format!("{FOLDER}{file}"));
                self.wanted = file.clone();
            }
        }
        if self.pages() > 1 && menu.button(format_args!("More ({} of {})", self.page + 1, self.pages())) {
            self.page = (self.page + 1) % self.pages();
        }
    }

    fn draw(&self) {
        title!(30, "CHIP-8");
        ink(GREY);
        center!(98, "Choose a program with the stick, and press A");
    }
}

/// The names of programs, in order.
pub fn programs_in(names: &[String]) -> Vec<String> {
    let mut programs: Vec<String> =
        names.iter().filter(|name| name.to_ascii_lowercase().ends_with(".ch8")).cloned().collect();
    programs.sort_by_key(|name| name.to_ascii_lowercase());
    programs
}

fn name_of(file: &str) -> &str {
    file.rsplit_once('.').map_or(file, |(name, _)| name)
}
