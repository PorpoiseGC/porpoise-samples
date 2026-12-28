//! The menu, on two pages: what is on the table, and how the program behaves.
use crate::{SCHEMES, behaviour::controls::Controls, explorer::*, parts::*, sound::Effect};
use porpoise::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Colour,
    Power,
    Disc,
    Controller,
    WaveBird,
    Cards,
    PicoLoader,
    Adapters,
    PutBack,
    TurnsWhenIdle,
    Music,
    Effects,
    Rumble,
    Smooth,
    Wide,
    Help,
    Exit,
}

pub const PAGES: [(&str, &[Row]); 2] = [
    (
        "Console",
        &[
            Row::Colour,
            Row::Power,
            Row::Disc,
            Row::Controller,
            Row::WaveBird,
            Row::Cards,
            Row::PicoLoader,
            Row::Adapters,
            Row::PutBack,
        ],
    ),
    (
        "Settings",
        &[Row::TurnsWhenIdle, Row::Music, Row::Effects, Row::Rumble, Row::Smooth, Row::Wide, Row::Help, Row::Exit],
    ),
];

const LOUD: [&str; VOLUMES as usize + 1] = ["Off", "25%", "50%", "75%", "100%"];
const CARDS: [&str; 4] = ["None", "Slot A", "Slot B", "Both"];

impl Row {
    pub fn page(self) -> usize {
        PAGES[1].1.contains(&self) as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Row::Colour => "Colour",
            Row::Power => "Power",
            Row::Disc => "Game disc",
            Row::Controller => "Controller",
            Row::WaveBird => "WaveBird",
            Row::Cards => "Memory cards",
            Row::PicoLoader => "PicoLoader",
            Row::Adapters => "SD card and network",
            Row::PutBack => "Put everything back",
            Row::TurnsWhenIdle => "Turn when idle",
            Row::Music => "Music",
            Row::Effects => "Sound effects",
            Row::Rumble => "Rumble",
            Row::Smooth => "Smooth edges",
            Row::Wide => "Screen",
            Row::Help => "Controls",
            Row::Exit => "Exit",
        }
    }

    /// Only A works on these. The others have something to change.
    fn is_button(self) -> bool {
        matches!(self, Row::PutBack | Row::Help | Row::Exit)
    }
}

impl Explorer {
    /// What a row is set to, for those that can be changed.
    pub fn value(&self, row: Row) -> Option<&'static str> {
        let (machine, settings) = (&self.machine, &self.settings);
        let either = |on: bool, yes, no| Some(if on { yes } else { no });
        match row {
            Row::Colour => Some(SCHEMES[machine.scheme].name),
            Row::Power => either(machine.power, "On", "Off"),
            Row::Disc => either(machine.disc, "In", "Out"),
            Row::Controller => either(machine.is_wanted(0), "Plugged in", "None"),
            Row::WaveBird => either(machine.is_wanted(1), "Plugged in", "None"),
            Row::Cards => Some(CARDS[self.cards() as usize]),
            Row::PicoLoader => either(machine.config & PICOLOADER != 0, "Fitted", "None"),
            Row::Adapters => either(machine.config & ADAPTERS != 0, "Fitted", "None"),
            Row::TurnsWhenIdle => either(settings.turns_when_idle, "On", "Off"),
            Row::Music => Some(LOUD[settings.music as usize]),
            Row::Effects => Some(LOUD[settings.effects as usize]),
            Row::Rumble => either(settings.rumble, "On", "Off"),
            Row::Smooth => either(settings.smooth, "On", "Off"),
            Row::Wide => either(settings.wide, "16:9", "4:3"),
            Row::PutBack | Row::Help | Row::Exit => None,
        }
    }

    /// Slot A is 1 and slot B is 2.
    fn cards(&self) -> u32 {
        self.machine.wanted / (FIRST_PLUG << FIRST_CARD)
    }

    pub fn open_menu(&mut self) {
        self.before_menu = self.mode;
        self.mode = Mode::Menu;
        self.pointing = false;
        self.pulled = [true; 2]; // a trigger that is still down does not turn the page
        self.play(Effect::Open);
    }

    pub fn step_help(&mut self) {
        if pressed(A) || pressed(B) || pressed(START) {
            self.mode = Mode::Menu;
            self.play(Effect::Back);
        }
    }

    pub fn step_menu(&mut self, controls: &Controls, mut way: i32) {
        if self.turn_page(controls) {
            return;
        }
        self.move_cursor();
        if pressed(B) || pressed(START) {
            self.mode = self.before_menu;
            return self.play(Effect::Back);
        }
        if pressed(A) && way == 0 {
            way = 1;
        }
        if way != 0 && (pressed(A) || !self.row.is_button()) {
            self.change(way);
        }
    }

    /// L and R turn the page.
    fn turn_page(&mut self, controls: &Controls) -> bool {
        let pulled = [controls.left > 0.4, controls.right > 0.4];
        let now = [pulled[0] && !self.pulled[0], pulled[1] && !self.pulled[1]];
        self.pulled = pulled;
        let page = self.row.page();
        let turns = now == [page == 1, page == 0];
        if turns {
            self.row = PAGES[1 - page].1[0];
            self.play(Effect::Group);
        }
        turns
    }

    fn move_cursor(&mut self) {
        let way = pressed(DOWN) as i32 - pressed(UP) as i32;
        if way == 0 {
            return;
        }
        let rows = PAGES[self.row.page()].1;
        let at = rows.iter().position(|row| *row == self.row).unwrap_or(0) as i32;
        self.row = rows[(at + way).rem_euclid(rows.len() as i32) as usize];
        self.play(Effect::Move);
    }

    fn change(&mut self, way: i32) {
        let louder = |volume: i32| (volume + way).rem_euclid(VOLUMES + 1);
        if !matches!(self.row, Row::Power | Row::Help | Row::Controller | Row::WaveBird) {
            self.play(Effect::Change);
        }
        match self.row {
            Row::Colour => {
                self.machine.scheme = (self.machine.scheme as i32 + way).rem_euclid(SCHEMES.len() as i32) as usize
            }
            Row::Power => self.machine.switch_power(&mut self.signals),
            Row::Disc => self.flip_disc(),
            Row::Controller => self.machine.plug(0, &mut self.signals),
            Row::WaveBird => self.machine.plug(1, &mut self.signals),
            Row::Cards => {
                let first = FIRST_PLUG << FIRST_CARD;
                let cards = (self.cards() as i32 + way).rem_euclid(4) as u32;
                self.machine.wanted = self.machine.wanted % first + cards * first;
            }
            Row::PicoLoader => self.machine.configure(self.machine.config ^ PICOLOADER),
            Row::Adapters => self.machine.configure(self.machine.config ^ ADAPTERS),
            Row::PutBack => self.put_back(),
            Row::TurnsWhenIdle => self.settings.turns_when_idle = !self.settings.turns_when_idle,
            Row::Music => self.settings.music = louder(self.settings.music),
            Row::Effects => self.settings.effects = louder(self.settings.effects),
            Row::Rumble => {
                self.settings.rumble = !self.settings.rumble;
                self.signals.shake = 6;
            }
            Row::Smooth => self.settings.smooth = !self.settings.smooth,
            Row::Wide => self.settings.wide = !self.settings.wide,
            Row::Help => {
                self.mode = Mode::Help;
                self.play(Effect::Open);
            }
            Row::Exit => porpoise::scene::quit(),
        }
    }
}
