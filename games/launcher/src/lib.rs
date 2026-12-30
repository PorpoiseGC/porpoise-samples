//! The launcher: shows the programs on the disc, starts one, and is there again when that one ends.
use porpoise::{
    prelude::*,
    programs::{last_program, start_program_with_back_buttons},
};

mod sample;
#[cfg(test)]
mod tests;

use sample::{Sample, read_list};

assets!();
scenes!(Launcher, Leaving);

const VIOLET: Color = rgb(179, 169, 255); // Porpoise's own color
const TOP: i32 = 104;
const RIGHT: i32 = 318;
const ROWS: usize = 9;
const UNTIL_BRIGHT: u32 = 20; // updates that the new screen needs to fade in
const NO_PROGRAMS: &str = "There are no programs on this disc. porpoise samples makes one that has them.";

struct Launcher {
    list: Pending,
    samples: Vec<Sample>,
    chosen: usize,
    /// What to say while there is no list.
    note: &'static str,
}

impl Default for Launcher {
    fn default() -> Launcher {
        Launcher { list: read_file("programs/list.txt"), samples: vec![], chosen: 0, note: "Looking at the disc..." }
    }
}

impl Launcher {
    /// The program that ran last is chosen again.
    fn receive_list(&mut self, list: &[u8]) {
        let last = last_program();
        self.samples = read_list(list);
        self.chosen = self.samples.iter().position(|sample| sample.program() == last).unwrap_or(0);
        log!("{} samples, back from: {last}", self.samples.len());
    }
}

impl Scene for Launcher {
    fn enter(&mut self) {
        accent(VIOLET);
    }

    fn update(&mut self) {
        match self.list.take() {
            Some(Ok(list)) => self.receive_list(&list),
            Some(Err(_)) => self.note = NO_PROGRAMS,
            None => {}
        }
        for sample in &mut self.samples {
            sample.receive_picture();
        }
    }

    fn menu(&mut self, menu: &mut Menu) {
        menu.top(TOP);
        menu.column(28, 270);
        menu.visible_rows(ROWS);
        menu.sounds(STEP, STEP);
        menu.start_at(self.chosen);
        for sample in &self.samples {
            if menu.button(&sample.title) {
                fade_to(Leaving { program: sample.program(), title: sample.title.clone(), updates: 0 });
            }
        }
        self.chosen = menu.chosen();
    }

    fn draw(&self) {
        draw(PORPOISE, vec2(70, 60));
        font(&BIG);
        text_color(ACCENT);
        center_at!(348, 24, "Made with Porpoise");
        font(&SMALL);
        let Some(sample) = self.samples.get(self.chosen) else {
            paragraph(140, 200, 360, self.note);
            return;
        };
        sample.draw(RIGHT, TOP);
        text_color(GRAY);
        text!(48, 424, "{} of {}", self.chosen + 1, self.samples.len());
        right!(612, 424, "Hold START and Z to come back");
    }
}

/// The name of the program, which stays on the TV while it loads. The engine draws a block below it that hops along as the program comes in.
#[derive(Default)]
struct Leaving {
    program: String,
    title: String,
    updates: u32,
}

impl Scene for Leaving {
    fn update(&mut self) {
        self.updates += 1;
        if self.updates > UNTIL_BRIGHT {
            start_program_with_back_buttons(&self.program);
            go(Launcher::default()); // it was not there
        }
    }

    fn draw(&self) {
        background(BLACK);
        title!(190, "{}", self.title);
    }
}
