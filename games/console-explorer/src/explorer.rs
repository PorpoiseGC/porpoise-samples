//! The program: what is going on, and what the player has chosen. What the controller does is in `behaviour`, and how it looks in `picture`.
use crate::{
    PARTS,
    behaviour::{
        controls::{Controls, Repeat},
        intro::Intro,
        menu::Row,
        orbit::Orbit,
        tree::{Node, Tree},
    },
    machine::Machine,
    parts::{SEEN_OPEN, SEEN_SHUT, is_on},
    picture,
    picture::scenery::Scenery,
    scenes,
    sound::{Background, Effect, Signals},
};
use porpoise::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The cube that rolls over the tiles.
    Intro,
    #[default]
    View,
    /// One part held up on its own.
    InHand,
    /// The list of parts, beside the console.
    Tree,
    Menu,
    Help,
}

pub struct Settings {
    pub turns_when_idle: bool,
    /// Of `VOLUMES`.
    pub music: i32,
    pub effects: i32,
    pub rumble: bool,
    pub smooth: bool,
    pub wide: bool,
}

pub const VOLUMES: i32 = 4;

pub struct Explorer {
    pub mode: Mode,
    /// Where the menu goes back to.
    pub before_menu: Mode,
    pub row: Row,
    pub settings: Settings,
    pub machine: Machine,
    pub chosen: Option<usize>,
    /// The part that was chosen before nothing was.
    pub last: Option<usize>,
    pub see_through: bool,
    pub tree: Tree,
    pub intro: Intro,
    pub signals: Signals,
    pub background: Option<Background>,

    /// Where the camera is, and where it is going: the player turns `goal`.
    pub eye: Orbit,
    pub goal: Orbit,
    /// Where to look from once the part is put down again.
    pub goal_before: Orbit,
    pub zoom: f32,
    /// How far the view has been moved, in millimetres.
    pub pan: Place,

    /// The pointer is there while Z is held. -1 to 1, and up is positive.
    pub pointing: bool,
    pub pointer: Point,
    pub pointer_moved: bool,

    /// How far away everything but the part in the hand is, 0 to 1.
    pub alone: f32,
    /// How far the panel with words is up, and the list of parts in.
    pub panel: f32,
    pub side: f32,
    /// A chosen part lights up for a moment.
    pub glow: f32,
    /// Seconds since the player did something.
    pub idle: f32,
    pub notch: i32,
    pub repeat: Repeat,
    /// Which triggers were pulled the last time that the menu looked.
    pub pulled: [bool; 2],
    /// Nothing moves by itself, for pictures that must be the same every time.
    pub still: bool,
    pub scenery: Scenery,
}

impl Default for Explorer {
    fn default() -> Explorer {
        let goal = Orbit::START;
        Explorer {
            mode: Mode::View,
            before_menu: Mode::View,
            row: Row::Colour,
            settings: Settings { turns_when_idle: true, music: 3, effects: 3, rumble: true, smooth: true, wide: false },
            machine: Machine::default(),
            chosen: None,
            last: None,
            see_through: false,
            tree: Tree::default(),
            intro: Intro::default(),
            signals: Signals::default(),
            background: None,
            // It swings in from the side.
            eye: Orbit { yaw: goal.yaw - 51.566, distance: 900.0, at: place(0, 52, 0), ..goal },
            goal,
            goal_before: goal,
            zoom: 1.0,
            pan: place(0, 0, 0),
            pointing: false,
            pointer: point(0, 0),
            pointer_moved: false,
            alone: 0.0,
            panel: 0.0,
            side: 0.0,
            glow: 0.0,
            idle: 27.0,
            notch: 0,
            repeat: Repeat::default(),
            pulled: [false; 2],
            still: false,
            scenery: Scenery::new(),
        }
    }
}

impl Scene for Explorer {
    fn enter(&mut self) {
        porpoise::input::controller_trouble_is_mine();
        match porpoise::sys::argument("scene").as_str() {
            "" => self.start_intro(),
            name => scenes::set(self, name),
        }
    }

    fn update(&mut self) {
        self.step(&Controls::read());
        self.send_signals();
    }

    fn draw(&self) {
        picture::draw(self);
    }
}

impl Explorer {
    pub fn is_free(&self) -> bool {
        matches!(self.mode, Mode::View | Mode::InHand)
    }

    /// The mode that shows, also behind the menu.
    pub fn mode_below(&self) -> Mode {
        if matches!(self.mode, Mode::Menu | Mode::Help) { self.before_menu } else { self.mode }
    }

    pub fn choose(&mut self, part: Option<usize>) {
        if part != self.chosen {
            self.chosen = part;
            self.glow = 1.0;
            self.last = part.or(self.last);
        }
    }

    pub fn play(&mut self, effect: Effect) {
        self.signals.play(effect);
    }

    /// Is it lit up? The chosen part and what is on it, or everything in the group under the cursor of the list.
    pub fn is_lit(&self, part: usize) -> bool {
        match (self.chosen, self.tree.node) {
            (Some(chosen), _) => is_on(part, chosen),
            (None, Some(node @ (Node::Group(_) | Node::Set(_)))) if self.mode == Mode::Tree => {
                self.tree.is_under(Node::Part(part), node)
            }
            _ => false,
        }
    }

    /// Is it drawn at all? Leaves out what cannot be seen.
    pub fn shows(&self, part: usize) -> bool {
        if !self.machine.has(part) {
            return false;
        }
        let (lit, lid) = (self.is_lit(part), self.machine.lid.at);
        if self.alone >= 1.0 {
            return lit;
        }
        if lit || self.machine.apart > 0.0 || self.see_through || self.alone > 0.0 {
            return true;
        }
        if self.machine.known.disc == Some(part) {
            return lid > 0.0 || self.machine.disc_in < 1.0;
        }
        PARTS[part].seen & if lid > 0.0 { SEEN_OPEN | SEEN_SHUT } else { SEEN_SHUT } != 0
    }

    /// Everything as it was at first, but for the colour, what is fitted, and the settings.
    pub fn put_back(&mut self) {
        self.tree.fold();
        self.mode = Mode::View;
        self.chosen = None;
        self.last = None;
        self.see_through = false;
        self.pan = place(0, 0, 0);
        self.goal = Orbit::START;
        self.zoom = 1.0;
        self.machine.apart = 0.0;
        self.machine.disc = false;
        self.machine.power = false;
        if self.machine.lid.open {
            self.machine.swing_lid(&mut self.signals);
        }
    }
}
