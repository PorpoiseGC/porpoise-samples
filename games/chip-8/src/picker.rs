//! Chooses a program: our own ones, or files in the folder `chip8`, which is in the disc image or in the game's own folder on an SD card.
use crate::{runner::refuse, *};

const FOLDER: &str = "chip8/";
const ROWS: usize = 8; // on the screen at once

/// CATCH and BOUNCE are the files in `assets`. make_programs.py writes them.
const OUR_OWN: [(&str, &[u8]); 2] = [("Catch", CATCH), ("Bounce", BOUNCE)];

pub struct Picker {
    names: Pending<Vec<String>>,
    files: Vec<String>,
    /// The file that is being read, and its name.
    file: Pending,
    wanted: String,
    /// What to tell about the card.
    note: String,
}

impl Default for Picker {
    fn default() -> Picker {
        Picker {
            names: read_folder(FOLDER),
            files: vec![],
            file: Pending::default(),
            wanted: String::new(),
            note: "Looking at the SD card...".to_owned(),
        }
    }
}

impl Picker {
    fn receive_names(&mut self, answer: Result<Vec<String>, FileError>) {
        self.files = programs_in(answer.as_deref().unwrap_or_default());
        self.note = match answer {
            Err(FileError::NoCard) => "No SD card. More programs can come from one".to_owned(),
            Err(FileError::Failed) => "The SD card cannot be read".to_owned(),
            _ if self.files.is_empty() => "Put .ch8 files in chip-8/chip8, beside this program".to_owned(),
            _ => format!("From the SD card: {} programs", self.files.len()),
        };
        log!("files {}", self.files.len());
    }

    fn receive_program(&mut self, answer: Result<Vec<u8>, FileError>) {
        match answer {
            Ok(program) => match refuse(&program) {
                Some(why) => self.note = why,
                None => go(Runner::new(name_of(&self.wanted), &program)),
            },
            Err(_) => self.note = format!("{} cannot be read", self.wanted),
        }
        log!("read {}", self.wanted);
    }
}

impl Scene for Picker {
    fn enter(&mut self) {
        accent(GREEN);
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
        menu.visible_rows(ROWS);
        for (name, program) in OUR_OWN {
            if menu.button(name) {
                go(Runner::new(name, program));
            }
        }
        menu.text(&self.note);
        for file in &self.files {
            if menu.button(name_of(file)) {
                self.file = read_file(&format!("{FOLDER}{file}"));
                self.wanted = file.clone();
            }
        }
    }

    fn draw(&self) {
        title!(30, "CHIP-8");
        text_color(GRAY);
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
